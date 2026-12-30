//! Amai-owned, deterministic Graph Core MVP (G1/G3/G4 in-memory slice).
//!
//! Scope of this first implementation:
//! - durable logical identity is represented by typed 128-bit keys;
//! - scalar ordered graph is the reference oracle;
//! - immutable segmented CSR stores traversal columns in structure-of-arrays form;
//! - bounded, sequence-ordered additions/tombstones are layered over the base;
//! - each published generation is immutable and reader pins retain prior generations;
//! - compaction builds a new base and never mutates arrays visible to pinned readers.
//!
//! Explicit non-claims:
//! - no PostgreSQL source-cut adapter, ACL/currentness evaluator, or WMA admission;
//! - no durable disk journal, multi-process writer fence, distributed CAS, or OS reclaim
//!   receipt; replay is tested against an externally retained in-memory journal fixture;
//! - no connection to the Amai CLI or production retrieval route yet.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::ops::ControlFlow;
use std::sync::{Arc, RwLock};

macro_rules! opaque_identity {
    ($name:ident) => {
        #[derive(Clone)]
        struct $name(Arc<()>);

        impl $name {
            fn fresh() -> Self {
                Self(Arc::new(()))
            }

            fn same(&self, other: &Self) -> bool {
                Arc::ptr_eq(&self.0, &other.0)
            }
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.same(other)
            }
        }

        impl Eq for $name {}

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "([opaque])"))
            }
        }
    };
}

opaque_identity!(GraphNamespaceId);
opaque_identity!(BaseId);
opaque_identity!(HeadId);
opaque_identity!(StoreId);

/// Stable logical vertex identity within a `GraphNamespaceId`. This is never a CSR ordinal.
/// A raw key value is meaningful only when interpreted with its owning graph generation.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VertexKey(u128);

impl VertexKey {
    /// Construct a key from its canonical 128-bit value.
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    /// Return the canonical 128-bit value.
    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

impl fmt::Debug for VertexKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VertexKey([redacted])")
    }
}

/// Stable logical edge identity within a `GraphNamespaceId`. Parallel edges keep distinct keys.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdgeKey(u128);

impl EdgeKey {
    /// Construct a key from its canonical 128-bit value.
    pub const fn from_u128(value: u128) -> Self {
        Self(value)
    }

    /// Return the canonical 128-bit value.
    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

impl fmt::Debug for EdgeKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EdgeKey([redacted])")
    }
}

/// One logical relationship. The edge key is independent of every physical slot.
#[derive(Clone, PartialEq, Eq)]
pub struct EdgeRecord {
    /// Stable logical identity.
    pub key: EdgeKey,
    /// Stable logical source vertex.
    pub source: VertexKey,
    /// Stable logical target vertex.
    pub target: VertexKey,
    /// Compact relation discriminator in the hot traversal columns.
    pub relation_code: u16,
    /// Opaque cold provenance reference digest; it is not itself proof of validity.
    pub provenance_digest: [u8; 32],
}

impl fmt::Debug for EdgeRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EdgeRecord")
            .field("key", &self.key)
            .field("source", &self.source)
            .field("target", &self.target)
            .field("relation_code", &self.relation_code)
            .field("provenance_digest", &"[redacted]")
            .finish()
    }
}

/// A compact borrowed-row projection used by streaming graph operators.
/// It deliberately omits cold provenance payloads from traversal work items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EdgeView {
    key: EdgeKey,
    target: VertexKey,
}

/// Independent limits for a single bounded graph traversal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraversalBudget {
    /// Maximum number of distinct vertices, including roots.
    pub max_vertices: usize,
    /// Maximum number of logical outgoing edges inspected across all expanded rows.
    pub max_edges_examined: usize,
    /// Maximum number of vertices held in the BFS frontier at once.
    pub max_frontier_entries: usize,
}

impl TraversalBudget {
    pub const fn new(
        max_vertices: usize,
        max_edges_examined: usize,
        max_frontier_entries: usize,
    ) -> Self {
        Self {
            max_vertices,
            max_edges_examined,
            max_frontier_entries,
        }
    }
}

/// Deterministic work counters returned by the bounded traversal API.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TraversalStats {
    pub rows_opened: usize,
    pub edges_examined: usize,
    pub vertices_visited: usize,
    pub frontier_peak_entries: usize,
    /// Streaming traversal never constructs a full outgoing Vec.
    pub outgoing_row_materializations: usize,
}

/// Delta-tail operation and logical-payload byte limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeltaBudget {
    /// Maximum number of ordered delta operations retained in one generation.
    pub max_operations: usize,
    /// Maximum estimated logical bytes held by records, indexes and tombstones.
    /// Allocator metadata and spare capacity are excluded and must be measured separately.
    pub max_overlay_bytes: usize,
}

impl DeltaBudget {
    pub const fn new(max_operations: usize, max_overlay_bytes: usize) -> Self {
        Self {
            max_operations,
            max_overlay_bytes,
        }
    }
}

impl EdgeRecord {
    /// Create a logical edge record.
    pub const fn new(
        key: EdgeKey,
        source: VertexKey,
        target: VertexKey,
        relation_code: u16,
        provenance_digest: [u8; 32],
    ) -> Self {
        Self {
            key,
            source,
            target,
            relation_code,
            provenance_digest,
        }
    }
}

/// Errors are explicit: invalid or incomplete graph state is never silently skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// A logical vertex key occurs more than once.
    DuplicateVertex(VertexKey),
    /// A logical edge key occurs more than once.
    DuplicateEdge(EdgeKey),
    /// An edge endpoint is absent from the vertex set.
    MissingEndpoint { edge: EdgeKey, vertex: VertexKey },
    /// A caller queried a vertex that is not in this graph generation.
    UnknownVertex(VertexKey),
    /// Segment size must be positive and fit the physical ordinal width.
    InvalidSegmentVertexLimit,
    /// Delta capacity must be positive.
    InvalidDeltaCapacity,
    /// Delta operation and byte budgets must both be positive.
    InvalidDeltaBudget,
    /// Estimated logical delta payload/index bytes exceed the configured budget.
    DeltaOverlayBytesExceeded { max_bytes: usize },
    /// A bounded Vec reservation failed before publication.
    AllocationFailed,
    /// A vertex or edge count cannot be represented by the MVP's u32 ordinals.
    OrdinalSpaceExceeded,
    /// A per-segment offset cannot be represented by u32.
    SegmentOffsetOverflow,
    /// Delta sequence must be exactly the next sequence; gaps and reordering fail closed.
    InvalidDeltaSequence { expected: u64, actual: u64 },
    /// The bounded delta has no capacity for another operation; compact first.
    DeltaOverlayFull { capacity: usize },
    /// A logical edge key cannot be reused, even after its tombstone.
    EdgeKeyReused(EdgeKey),
    /// A tombstone must name a currently effective edge.
    EdgeNotPresent(EdgeKey),
    /// A query exceeded its explicit vertex budget.
    TraversalBudgetExceeded { limit: usize },
    /// A query exceeded its outgoing-edge inspection budget.
    TraversalEdgeBudgetExceeded { limit: usize, examined: usize },
    /// A query exceeded its BFS frontier-entry budget.
    TraversalFrontierBudgetExceeded { limit: usize },
    /// The generation counter cannot advance.
    GenerationOverflow,
    /// A writer based on a stale generation lost the publication CAS.
    PublishConflict { expected: u64, actual: u64 },
    /// Candidate must be the immediate successor of the expected generation.
    InvalidCandidateGeneration { expected: u64, actual: u64 },
    /// An unpublished candidate must descend from the exact pinned store head.
    CandidateNotBasedOnHead,
    /// Candidate was built for a different GraphStore publication authority.
    CandidateWrongStore,
    /// Replay journal belongs to a different graph namespace.
    ReplayGraphNamespaceMismatch,
    /// Replay journal is bound to another exact CSR base object/generation.
    ReplayBaseMismatch,
    /// The delta index does not point to the expected journal Add record.
    CorruptDeltaIndex,
    /// A store lock was poisoned by a panicking writer.
    LockPoisoned,
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateVertex(key) => write!(f, "duplicate vertex key: {key:?}"),
            Self::DuplicateEdge(key) => write!(f, "duplicate edge key: {key:?}"),
            Self::MissingEndpoint { edge, vertex } => {
                write!(f, "edge {edge:?} references missing endpoint {vertex:?}")
            }
            Self::UnknownVertex(key) => write!(f, "unknown vertex key: {key:?}"),
            Self::InvalidSegmentVertexLimit => {
                f.write_str("segment vertex limit must be positive and fit u32")
            }
            Self::InvalidDeltaCapacity => f.write_str("delta capacity must be positive"),
            Self::InvalidDeltaBudget => {
                f.write_str("delta operation and estimated-byte budgets must be positive")
            }
            Self::DeltaOverlayBytesExceeded { max_bytes } => {
                write!(
                    f,
                    "delta overlay exceeded the estimated byte budget {max_bytes}"
                )
            }
            Self::AllocationFailed => f.write_str("bounded graph allocation failed"),
            Self::OrdinalSpaceExceeded => {
                f.write_str("graph exceeds the u32 physical ordinal space")
            }
            Self::SegmentOffsetOverflow => f.write_str("segment adjacency offset exceeds u32"),
            Self::InvalidDeltaSequence { expected, actual } => write!(
                f,
                "delta sequence is not contiguous: expected {expected}, got {actual}"
            ),
            Self::DeltaOverlayFull { capacity } => {
                write!(
                    f,
                    "delta overlay capacity {capacity} reached; compact first"
                )
            }
            Self::EdgeKeyReused(key) => {
                write!(f, "logical edge key cannot be reused: {key:?}")
            }
            Self::EdgeNotPresent(key) => {
                write!(f, "cannot tombstone absent/already removed edge: {key:?}")
            }
            Self::TraversalBudgetExceeded { limit } => {
                write!(f, "traversal exceeded the vertex budget {limit}")
            }
            Self::TraversalEdgeBudgetExceeded { limit, examined } => {
                write!(
                    f,
                    "traversal reached the edge-inspection budget {limit} after {examined} edges"
                )
            }
            Self::TraversalFrontierBudgetExceeded { limit } => {
                write!(f, "traversal exceeded the frontier-entry budget {limit}")
            }
            Self::GenerationOverflow => f.write_str("graph generation counter overflow"),
            Self::PublishConflict { expected, actual } => write!(
                f,
                "publication CAS lost: expected generation {expected}, current is {actual}"
            ),
            Self::InvalidCandidateGeneration { expected, actual } => {
                write!(f, "candidate generation must be {expected}, got {actual}")
            }
            Self::CandidateNotBasedOnHead => {
                f.write_str("candidate was not derived from the exact current graph head")
            }
            Self::CandidateWrongStore => {
                f.write_str("candidate belongs to another GraphStore authority")
            }
            Self::ReplayGraphNamespaceMismatch => {
                f.write_str("delta journal belongs to another graph namespace")
            }
            Self::ReplayBaseMismatch => {
                f.write_str("delta journal is not bound to this exact CSR base")
            }
            Self::CorruptDeltaIndex => f.write_str("delta index does not match its journal record"),
            Self::LockPoisoned => f.write_str("graph generation store lock is poisoned"),
        }
    }
}

impl std::error::Error for GraphError {}

/// Deterministic ordered reference graph. It favors clarity over traversal speed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScalarGraph {
    vertices: BTreeSet<VertexKey>,
    edges: BTreeMap<EdgeKey, EdgeRecord>,
}

impl ScalarGraph {
    /// Build and validate an immutable scalar graph.
    pub fn new(
        vertices: impl IntoIterator<Item = VertexKey>,
        edges: impl IntoIterator<Item = EdgeRecord>,
    ) -> Result<Self, GraphError> {
        let mut vertex_set = BTreeSet::new();
        for vertex in vertices {
            if !vertex_set.insert(vertex) {
                return Err(GraphError::DuplicateVertex(vertex));
            }
        }

        let mut edge_map = BTreeMap::new();
        for edge in edges {
            if edge_map.contains_key(&edge.key) {
                return Err(GraphError::DuplicateEdge(edge.key));
            }
            validate_endpoints(&vertex_set, &edge)?;
            edge_map.insert(edge.key, edge);
        }

        Ok(Self {
            vertices: vertex_set,
            edges: edge_map,
        })
    }

    /// Number of logical vertices.
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    /// Number of logical edges (parallel edges count separately).
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Return whether a stable vertex key exists.
    pub fn contains_vertex(&self, key: VertexKey) -> bool {
        self.vertices.contains(&key)
    }

    /// Return whether a stable edge key exists.
    pub fn contains_edge(&self, key: EdgeKey) -> bool {
        self.edges.contains_key(&key)
    }

    /// Iterate stable vertex keys in canonical order.
    pub fn vertices(&self) -> impl Iterator<Item = VertexKey> + '_ {
        self.vertices.iter().copied()
    }

    /// Iterate logical edges in canonical EdgeKey order.
    pub fn edges(&self) -> impl Iterator<Item = &EdgeRecord> + '_ {
        self.edges.values()
    }

    /// Return outgoing logical edges in canonical EdgeKey order.
    pub fn outgoing(&self, source: VertexKey) -> Result<Vec<EdgeRecord>, GraphError> {
        if !self.vertices.contains(&source) {
            return Err(GraphError::UnknownVertex(source));
        }
        Ok(self
            .edges
            .values()
            .filter(|edge| edge.source == source)
            .cloned()
            .collect())
    }

    fn for_each_outgoing(
        &self,
        source: VertexKey,
        visitor: &mut dyn FnMut(EdgeView) -> ControlFlow<GraphError>,
    ) -> Result<ControlFlow<GraphError>, GraphError> {
        if !self.vertices.contains(&source) {
            return Err(GraphError::UnknownVertex(source));
        }
        for edge in self.edges.values().filter(|edge| edge.source == source) {
            let flow = visitor(EdgeView {
                key: edge.key,
                target: edge.target,
            });
            if let ControlFlow::Break(error) = flow {
                return Ok(ControlFlow::Break(error));
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// At-most-H reachability, including roots at depth zero.
    ///
    /// The budget includes roots. Exceeding it returns an error rather than a
    /// misleading partial set; exact-H semantics are deliberately not provided
    /// by this API.
    pub fn reachable_at_most_hops(
        &self,
        roots: &[VertexKey],
        max_hops: usize,
        budget: TraversalBudget,
    ) -> Result<BTreeSet<VertexKey>, GraphError> {
        self.reachable_at_most_hops_with_stats(roots, max_hops, budget)
            .map(|(visited, _stats)| visited)
    }

    /// At-most-H reachability plus deterministic bounded-work counters.
    pub fn reachable_at_most_hops_with_stats(
        &self,
        roots: &[VertexKey],
        max_hops: usize,
        budget: TraversalBudget,
    ) -> Result<(BTreeSet<VertexKey>, TraversalStats), GraphError> {
        bounded_bfs(
            roots,
            max_hops,
            budget,
            |vertex, visitor| self.for_each_outgoing(vertex, visitor),
            |vertex| self.vertices.contains(&vertex),
        )
    }
}

fn validate_endpoints(vertices: &BTreeSet<VertexKey>, edge: &EdgeRecord) -> Result<(), GraphError> {
    if !vertices.contains(&edge.source) {
        return Err(GraphError::MissingEndpoint {
            edge: edge.key,
            vertex: edge.source,
        });
    }
    if !vertices.contains(&edge.target) {
        return Err(GraphError::MissingEndpoint {
            edge: edge.key,
            vertex: edge.target,
        });
    }
    Ok(())
}

fn bounded_bfs(
    roots: &[VertexKey],
    max_hops: usize,
    budget: TraversalBudget,
    mut for_each_outgoing: impl FnMut(
        VertexKey,
        &mut dyn FnMut(EdgeView) -> ControlFlow<GraphError>,
    ) -> Result<ControlFlow<GraphError>, GraphError>,
    contains_vertex: impl Fn(VertexKey) -> bool,
) -> Result<(BTreeSet<VertexKey>, TraversalStats), GraphError> {
    if roots.is_empty() {
        return Ok((BTreeSet::new(), TraversalStats::default()));
    }
    if budget.max_vertices == 0 {
        return Err(GraphError::TraversalBudgetExceeded { limit: 0 });
    }
    if budget.max_frontier_entries == 0 {
        return Err(GraphError::TraversalFrontierBudgetExceeded { limit: 0 });
    }

    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    let mut edges_examined = 0_usize;
    let mut stats = TraversalStats::default();

    for root in roots.iter().copied() {
        if !contains_vertex(root) {
            return Err(GraphError::UnknownVertex(root));
        }
        if visited.insert(root) {
            if visited.len() > budget.max_vertices {
                return Err(GraphError::TraversalBudgetExceeded {
                    limit: budget.max_vertices,
                });
            }
            if queue.len() >= budget.max_frontier_entries {
                return Err(GraphError::TraversalFrontierBudgetExceeded {
                    limit: budget.max_frontier_entries,
                });
            }
            queue.push_back((root, 0_usize));
            stats.frontier_peak_entries = stats.frontier_peak_entries.max(queue.len());
        }
    }

    while let Some((vertex, depth)) = queue.pop_front() {
        if depth >= max_hops {
            continue;
        }
        stats.rows_opened = stats
            .rows_opened
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let flow = {
            let mut visit_edge = |edge: EdgeView| {
                if edges_examined >= budget.max_edges_examined {
                    return ControlFlow::Break(GraphError::TraversalEdgeBudgetExceeded {
                        limit: budget.max_edges_examined,
                        examined: edges_examined,
                    });
                }
                edges_examined += 1;
                stats.edges_examined = edges_examined;

                if !visited.contains(&edge.target) {
                    if visited.len() >= budget.max_vertices {
                        return ControlFlow::Break(GraphError::TraversalBudgetExceeded {
                            limit: budget.max_vertices,
                        });
                    }
                    if queue.len() >= budget.max_frontier_entries {
                        return ControlFlow::Break(GraphError::TraversalFrontierBudgetExceeded {
                            limit: budget.max_frontier_entries,
                        });
                    }
                    visited.insert(edge.target);
                    queue.push_back((edge.target, depth + 1));
                    stats.frontier_peak_entries = stats.frontier_peak_entries.max(queue.len());
                }
                ControlFlow::Continue(())
            };
            for_each_outgoing(vertex, &mut visit_edge)?
        };
        if let ControlFlow::Break(error) = flow {
            return Err(error);
        }
    }

    stats.vertices_visited = visited.len();
    Ok((visited, stats))
}

/// Immutable physical CSR segment with separate hot and cold edge columns.
#[derive(Clone, PartialEq, Eq)]
struct CsrSegment {
    first_vertex: u32,
    vertex_count: u32,
    offsets: Vec<u32>,
    target_ordinals: Vec<u32>,
    edge_keys: Vec<EdgeKey>,
    relation_codes: Vec<u16>,
    provenance_digests: Vec<[u8; 32]>,
}

impl fmt::Debug for CsrSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CsrSegment")
            .field("first_vertex", &self.first_vertex)
            .field("vertex_count", &self.vertex_count)
            .field("edge_count", &self.target_ordinals.len())
            .finish()
    }
}

/// Immutable segmented CSR base. Dense ordinals are local to this base generation.
#[derive(Clone, PartialEq, Eq)]
pub struct SegmentedCsr {
    base_generation: u64,
    segment_vertex_limit: u32,
    /// Opaque identity for one logical graph/key namespace (process-local MVP).
    graph_namespace_id: GraphNamespaceId,
    /// Opaque identity for this exact immutable CSR base object.
    base_identity: BaseId,
    vertex_keys: Vec<VertexKey>,
    vertex_ordinals: BTreeMap<VertexKey, u32>,
    base_edge_keys: BTreeSet<EdgeKey>,
    /// Every edge key observed before or within this base's lifetime, including tombstones.
    ever_edge_keys: BTreeSet<EdgeKey>,
    segments: Vec<CsrSegment>,
}

impl fmt::Debug for SegmentedCsr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SegmentedCsr")
            .field("base_generation", &self.base_generation)
            .field("segment_vertex_limit", &self.segment_vertex_limit)
            .field("vertex_count", &self.vertex_keys.len())
            .field("edge_count", &self.base_edge_keys.len())
            .field("retired_key_count", &self.ever_edge_keys.len())
            .field("segment_count", &self.segments.len())
            .finish()
    }
}

/// Allocation-free cursor over one immutable CSR row.
struct CsrRowCursor<'a> {
    base: &'a SegmentedCsr,
    segment: &'a CsrSegment,
    next_slot: usize,
    end_slot: usize,
}

impl CsrRowCursor<'_> {
    fn next(&mut self) -> Result<Option<EdgeView>, GraphError> {
        if self.next_slot >= self.end_slot {
            return Ok(None);
        }
        let slot = self.next_slot;
        self.next_slot += 1;

        let target_ordinal = *self
            .segment
            .target_ordinals
            .get(slot)
            .ok_or(GraphError::SegmentOffsetOverflow)?;
        let target = self
            .base
            .key_at_ordinal(target_ordinal)
            .ok_or(GraphError::OrdinalSpaceExceeded)?;
        let key = *self
            .segment
            .edge_keys
            .get(slot)
            .ok_or(GraphError::SegmentOffsetOverflow)?;
        Ok(Some(EdgeView { key, target }))
    }
}

impl SegmentedCsr {
    /// Build a deterministic segmented CSR base from the scalar oracle.
    pub fn from_scalar_graph(
        base_generation: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
    ) -> Result<Self, GraphError> {
        // This constructor starts a fresh graph/key namespace. A continuity-preserving
        // rebuild is only available to internal compaction, which carries full history.
        Self::from_scalar_graph_with_history(
            base_generation,
            graph,
            segment_vertex_limit,
            graph.edges.keys().copied().collect(),
            GraphNamespaceId::fresh(),
        )
    }

    fn from_scalar_graph_with_history(
        base_generation: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
        mut ever_edge_keys: BTreeSet<EdgeKey>,
        graph_namespace_id: GraphNamespaceId,
    ) -> Result<Self, GraphError> {
        if segment_vertex_limit == 0 {
            return Err(GraphError::InvalidSegmentVertexLimit);
        }
        ever_edge_keys.extend(graph.edges.keys().copied());
        let segment_vertex_limit = u32::try_from(segment_vertex_limit)
            .map_err(|_| GraphError::InvalidSegmentVertexLimit)?;
        let vertex_count =
            u32::try_from(graph.vertices.len()).map_err(|_| GraphError::OrdinalSpaceExceeded)?;

        let vertex_keys = graph.vertices.iter().copied().collect::<Vec<_>>();
        let mut vertex_ordinals = BTreeMap::new();
        for (ordinal, key) in vertex_keys.iter().copied().enumerate() {
            let ordinal = u32::try_from(ordinal).map_err(|_| GraphError::OrdinalSpaceExceeded)?;
            vertex_ordinals.insert(key, ordinal);
        }

        let mut ordered_edges = graph
            .edges
            .values()
            .cloned()
            .map(|edge| {
                let source = edge.source;
                vertex_ordinals
                    .get(&source)
                    .copied()
                    .map(|source_ordinal| (source_ordinal, edge))
                    .ok_or(GraphError::UnknownVertex(source))
            })
            .collect::<Result<Vec<_>, _>>()?;
        ordered_edges.sort_by_key(|(source_ordinal, edge)| (*source_ordinal, edge.key));

        let mut segments = Vec::new();
        let mut edge_cursor = 0_usize;
        let mut first_vertex = 0_u32;

        while first_vertex < vertex_count {
            let remaining = vertex_count - first_vertex;
            let current_vertex_count = remaining.min(segment_vertex_limit);
            let end_vertex = first_vertex + current_vertex_count;

            let mut offsets = Vec::with_capacity(current_vertex_count as usize + 1);
            let mut target_ordinals = Vec::new();
            let mut edge_keys = Vec::new();
            let mut relation_codes = Vec::new();
            let mut provenance_digests = Vec::new();
            offsets.push(0);

            for source_ordinal in first_vertex..end_vertex {
                while let Some((edge_source, edge)) = ordered_edges.get(edge_cursor) {
                    if *edge_source != source_ordinal {
                        break;
                    }
                    let target_ordinal = vertex_ordinals
                        .get(&edge.target)
                        .copied()
                        .ok_or(GraphError::UnknownVertex(edge.target))?;
                    target_ordinals.push(target_ordinal);
                    edge_keys.push(edge.key);
                    relation_codes.push(edge.relation_code);
                    provenance_digests.push(edge.provenance_digest);
                    edge_cursor += 1;
                }
                let offset = u32::try_from(target_ordinals.len())
                    .map_err(|_| GraphError::SegmentOffsetOverflow)?;
                offsets.push(offset);
            }

            segments.push(CsrSegment {
                first_vertex,
                vertex_count: current_vertex_count,
                offsets,
                target_ordinals,
                edge_keys,
                relation_codes,
                provenance_digests,
            });
            first_vertex = end_vertex;
        }

        if edge_cursor != ordered_edges.len() {
            return Err(GraphError::OrdinalSpaceExceeded);
        }

        Ok(Self {
            base_generation,
            segment_vertex_limit,
            graph_namespace_id,
            base_identity: BaseId::fresh(),
            vertex_keys,
            vertex_ordinals,
            base_edge_keys: graph.edges.keys().copied().collect(),
            ever_edge_keys,
            segments,
        })
    }

    /// Base generation that owns the physical CSR ordinals/slots.
    pub fn base_generation(&self) -> u64 {
        self.base_generation
    }

    /// Maximum number of contiguous vertex rows in one physical segment.
    pub fn segment_vertex_limit(&self) -> usize {
        self.segment_vertex_limit as usize
    }

    /// Number of vertices in this base generation.
    pub fn vertex_count(&self) -> usize {
        self.vertex_keys.len()
    }

    /// Number of logical edges in this base generation.
    pub fn edge_count(&self) -> usize {
        self.base_edge_keys.len()
    }

    /// Number of allocated CSR segments.
    pub fn segment_count(&self) -> usize {
        self.segments.len()
    }

    /// Whether another CSR base belongs to the same stable-key namespace.
    pub fn shares_graph_namespace_with(&self, other: &Self) -> bool {
        self.graph_namespace_id.same(&other.graph_namespace_id)
    }

    /// Resolve a stable vertex key to this base generation's dense ordinal.
    pub fn ordinal_of(&self, key: VertexKey) -> Option<u32> {
        self.vertex_ordinals.get(&key).copied()
    }

    /// Resolve a base-generation ordinal to its stable logical vertex key.
    pub fn key_at_ordinal(&self, ordinal: u32) -> Option<VertexKey> {
        self.vertex_keys.get(ordinal as usize).copied()
    }

    /// Return whether a base edge with this stable logical key exists.
    pub fn contains_edge(&self, key: EdgeKey) -> bool {
        self.base_edge_keys.contains(&key)
    }

    fn row_cursor(&self, source: VertexKey) -> Result<CsrRowCursor<'_>, GraphError> {
        let ordinal = self
            .ordinal_of(source)
            .ok_or(GraphError::UnknownVertex(source))?;
        let segment_index = (ordinal / self.segment_vertex_limit) as usize;
        let segment = self
            .segments
            .get(segment_index)
            .ok_or(GraphError::UnknownVertex(source))?;
        let local_row = (ordinal - segment.first_vertex) as usize;
        let start = *segment
            .offsets
            .get(local_row)
            .ok_or(GraphError::UnknownVertex(source))? as usize;
        let end = *segment
            .offsets
            .get(local_row + 1)
            .ok_or(GraphError::UnknownVertex(source))? as usize;
        Ok(CsrRowCursor {
            base: self,
            segment,
            next_slot: start,
            end_slot: end,
        })
    }

    fn for_each_outgoing(
        &self,
        source: VertexKey,
        visitor: &mut dyn FnMut(EdgeView) -> ControlFlow<GraphError>,
    ) -> Result<ControlFlow<GraphError>, GraphError> {
        let mut row = self.row_cursor(source)?;
        while let Some(edge) = row.next()? {
            let flow = visitor(edge);
            if let ControlFlow::Break(error) = flow {
                return Ok(ControlFlow::Break(error));
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// Read one CSR row and reconstruct stable logical edge records.
    pub fn outgoing(&self, source: VertexKey) -> Result<Vec<EdgeRecord>, GraphError> {
        let ordinal = self
            .ordinal_of(source)
            .ok_or(GraphError::UnknownVertex(source))?;
        let segment_index = (ordinal / self.segment_vertex_limit) as usize;
        let segment = self
            .segments
            .get(segment_index)
            .ok_or(GraphError::UnknownVertex(source))?;
        let local_row = (ordinal - segment.first_vertex) as usize;
        let start = *segment
            .offsets
            .get(local_row)
            .ok_or(GraphError::UnknownVertex(source))? as usize;
        let end = *segment
            .offsets
            .get(local_row + 1)
            .ok_or(GraphError::UnknownVertex(source))? as usize;

        let mut result = Vec::with_capacity(end.saturating_sub(start));
        for slot in start..end {
            let target_ordinal = *segment
                .target_ordinals
                .get(slot)
                .ok_or(GraphError::SegmentOffsetOverflow)?;
            let target = self
                .key_at_ordinal(target_ordinal)
                .ok_or(GraphError::OrdinalSpaceExceeded)?;
            result.push(EdgeRecord {
                key: *segment
                    .edge_keys
                    .get(slot)
                    .ok_or(GraphError::SegmentOffsetOverflow)?,
                source,
                target,
                relation_code: *segment
                    .relation_codes
                    .get(slot)
                    .ok_or(GraphError::SegmentOffsetOverflow)?,
                provenance_digest: *segment
                    .provenance_digests
                    .get(slot)
                    .ok_or(GraphError::SegmentOffsetOverflow)?,
            });
        }
        Ok(result)
    }

    fn all_edges(&self) -> Result<Vec<EdgeRecord>, GraphError> {
        let mut result = Vec::with_capacity(self.edge_count());
        for segment in &self.segments {
            for local_row in 0..segment.vertex_count as usize {
                let source_ordinal = segment.first_vertex + local_row as u32;
                let source = self
                    .key_at_ordinal(source_ordinal)
                    .ok_or(GraphError::OrdinalSpaceExceeded)?;
                let start = segment.offsets[local_row] as usize;
                let end = segment.offsets[local_row + 1] as usize;
                for slot in start..end {
                    let target_ordinal = segment.target_ordinals[slot];
                    let target = self
                        .key_at_ordinal(target_ordinal)
                        .ok_or(GraphError::OrdinalSpaceExceeded)?;
                    result.push(EdgeRecord {
                        key: segment.edge_keys[slot],
                        source,
                        target,
                        relation_code: segment.relation_codes[slot],
                        provenance_digest: segment.provenance_digests[slot],
                    });
                }
            }
        }
        Ok(result)
    }
}

/// One logical change in the bounded ordered delta tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeltaMutation {
    /// Add a new logical edge. Edge keys may never be reused.
    Add(EdgeRecord),
    /// Tombstone one currently effective logical edge.
    Remove(EdgeKey),
}

/// An externally retained journal record; records replay in sequence order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeltaRecord {
    /// One-based, contiguous sequence within this generation's delta tail.
    pub sequence: u64,
    /// The edge addition or tombstone.
    pub mutation: DeltaMutation,
}

impl DeltaRecord {
    /// Create an edge-addition journal record.
    pub fn add(sequence: u64, edge: EdgeRecord) -> Self {
        Self {
            sequence,
            mutation: DeltaMutation::Add(edge),
        }
    }

    /// Create an edge-tombstone journal record.
    pub fn remove(sequence: u64, key: EdgeKey) -> Self {
        Self {
            sequence,
            mutation: DeltaMutation::Remove(key),
        }
    }
}

/// A process-local capability containing the complete ordered delta prefix from one exact
/// graph namespace and CSR base. It is not a suffix/merge API, is deliberately not
/// serializable, and is not a durable recovery format.
#[derive(Clone, PartialEq, Eq)]
pub struct DeltaJournal {
    graph_namespace_id: GraphNamespaceId,
    base_identity: BaseId,
    base_generation: u64,
    records: Vec<DeltaRecord>,
}

impl fmt::Debug for DeltaJournal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeltaJournal")
            .field("base_generation", &self.base_generation)
            .field("record_count", &self.records.len())
            .field(
                "last_sequence",
                &self.records.last().map(|record| record.sequence),
            )
            .finish()
    }
}

impl DeltaJournal {
    /// Create an empty in-memory journal capability for this exact base object.
    pub fn empty_for_base(base: &SegmentedCsr) -> Self {
        Self {
            graph_namespace_id: base.graph_namespace_id.clone(),
            base_identity: base.base_identity.clone(),
            base_generation: base.base_generation,
            records: Vec::new(),
        }
    }

    /// Number of ordered operations carried by this journal capability.
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Whether this journal contains no operations.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DeltaOverlay {
    budget: DeltaBudget,
    /// Sole owner of full Add payloads; indexes below contain only key→record ordinal.
    records: Vec<DeltaRecord>,
    addition_index: BTreeMap<EdgeKey, usize>,
    tombstones: BTreeSet<EdgeKey>,
    last_sequence: u64,
    estimated_bytes: usize,
}

impl DeltaOverlay {
    fn new(budget: DeltaBudget) -> Result<Self, GraphError> {
        if budget.max_operations == 0 || budget.max_overlay_bytes == 0 {
            return Err(GraphError::InvalidDeltaBudget);
        }
        Ok(Self {
            budget,
            records: Vec::new(),
            addition_index: BTreeMap::new(),
            tombstones: BTreeSet::new(),
            last_sequence: 0,
            estimated_bytes: 0,
        })
    }

    fn append(&mut self, base: &SegmentedCsr, record: DeltaRecord) -> Result<(), GraphError> {
        if self.records.len() >= self.budget.max_operations {
            return Err(GraphError::DeltaOverlayFull {
                capacity: self.budget.max_operations,
            });
        }

        let expected = self
            .last_sequence
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        if record.sequence != expected {
            return Err(GraphError::InvalidDeltaSequence {
                expected,
                actual: record.sequence,
            });
        }

        let record_bytes = std::mem::size_of::<DeltaRecord>();
        let additional_bytes = match &record.mutation {
            DeltaMutation::Add(edge) => {
                if base.ever_edge_keys.contains(&edge.key)
                    || self.addition_index.contains_key(&edge.key)
                {
                    return Err(GraphError::EdgeKeyReused(edge.key));
                }
                if base.ordinal_of(edge.source).is_none() {
                    return Err(GraphError::MissingEndpoint {
                        edge: edge.key,
                        vertex: edge.source,
                    });
                }
                if base.ordinal_of(edge.target).is_none() {
                    return Err(GraphError::MissingEndpoint {
                        edge: edge.key,
                        vertex: edge.target,
                    });
                }
                record_bytes
                    .checked_add(std::mem::size_of::<(EdgeKey, usize)>())
                    .ok_or(GraphError::GenerationOverflow)?
            }
            DeltaMutation::Remove(key) => {
                if (!base.contains_edge(*key) && !self.addition_index.contains_key(key))
                    || self.tombstones.contains(key)
                {
                    return Err(GraphError::EdgeNotPresent(*key));
                }
                record_bytes
                    .checked_add(std::mem::size_of::<EdgeKey>())
                    .ok_or(GraphError::GenerationOverflow)?
            }
        };

        let next_bytes = self
            .estimated_bytes
            .checked_add(additional_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        if next_bytes > self.budget.max_overlay_bytes {
            return Err(GraphError::DeltaOverlayBytesExceeded {
                max_bytes: self.budget.max_overlay_bytes,
            });
        }

        self.records
            .try_reserve_exact(1)
            .map_err(|_| GraphError::AllocationFailed)?;
        let record_index = self.records.len();
        match &record.mutation {
            DeltaMutation::Add(edge) => {
                self.addition_index.insert(edge.key, record_index);
            }
            DeltaMutation::Remove(key) => {
                self.tombstones.insert(*key);
            }
        }
        self.last_sequence = record.sequence;
        self.estimated_bytes = next_bytes;
        self.records.push(record);
        Ok(())
    }
}

/// Cursor over one generation's journal-owned Add payloads for a specific source row.
struct DeltaAdditionCursor<'a> {
    index: std::collections::btree_map::Iter<'a, EdgeKey, usize>,
    records: &'a [DeltaRecord],
    source: VertexKey,
}

impl<'a> DeltaAdditionCursor<'a> {
    fn new(delta: &'a DeltaOverlay, source: VertexKey) -> Self {
        Self {
            index: delta.addition_index.iter(),
            records: &delta.records,
            source,
        }
    }

    fn next(&mut self) -> Result<Option<EdgeView>, GraphError> {
        for (key, record_index) in self.index.by_ref() {
            let record = self
                .records
                .get(*record_index)
                .ok_or(GraphError::CorruptDeltaIndex)?;
            let edge = match &record.mutation {
                DeltaMutation::Add(edge) if edge.key == *key => edge,
                _ => return Err(GraphError::CorruptDeltaIndex),
            };
            if edge.source == self.source {
                return Ok(Some(EdgeView {
                    key: edge.key,
                    target: edge.target,
                }));
            }
        }
        Ok(None)
    }
}

/// Immutable logical graph state: one CSR base plus a bounded ordered delta tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphGeneration {
    version: u64,
    base: Arc<SegmentedCsr>,
    delta: DeltaOverlay,
    /// Identity of this immutable generation; clones retain identity.
    generation_identity: HeadId,
    /// The exact committed head from which this unpublished candidate descends.
    /// Several local delta/compaction steps preserve the same publication parent.
    publication_parent: Option<HeadId>,
    /// Assigned by GraphStore::new and preserved by all descendants in that store.
    store_identity: Option<StoreId>,
}

impl GraphGeneration {
    /// Build the first in-memory generation from a validated scalar graph.
    pub fn from_scalar_graph(
        version: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
        delta_budget: DeltaBudget,
    ) -> Result<Self, GraphError> {
        let base = Arc::new(SegmentedCsr::from_scalar_graph(
            version,
            graph,
            segment_vertex_limit,
        )?);
        Ok(Self {
            version,
            base,
            delta: DeltaOverlay::new(delta_budget)?,
            generation_identity: HeadId::fresh(),
            publication_parent: None,
            store_identity: None,
        })
    }

    /// Reconstruct a generation from a base and its exact in-memory journal capability.
    ///
    /// The capability binds the journal to the same graph namespace and exact CSR base
    /// object. It is process-local only; durable export/import requires a separate
    /// canonical base digest and authenticated journal chain.
    pub fn replay(
        base: Arc<SegmentedCsr>,
        journal: &DeltaJournal,
        delta_budget: DeltaBudget,
    ) -> Result<Self, GraphError> {
        if !base.graph_namespace_id.same(&journal.graph_namespace_id) {
            return Err(GraphError::ReplayGraphNamespaceMismatch);
        }
        if !base.base_identity.same(&journal.base_identity)
            || base.base_generation != journal.base_generation
        {
            return Err(GraphError::ReplayBaseMismatch);
        }

        let mut delta = DeltaOverlay::new(delta_budget)?;
        let mut version = base.base_generation();
        for record in &journal.records {
            delta.append(&base, record.clone())?;
            version = version
                .checked_add(1)
                .ok_or(GraphError::GenerationOverflow)?;
        }
        Ok(Self {
            version,
            base,
            delta,
            generation_identity: HeadId::fresh(),
            publication_parent: None,
            store_identity: None,
        })
    }

    /// Current immutable graph-state generation number.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Base generation that owns the physical CSR ordinals and slots.
    pub fn base_generation(&self) -> u64 {
        self.base.base_generation()
    }

    /// Read-only access to the immutable CSR base.
    pub fn base(&self) -> &SegmentedCsr {
        &self.base
    }

    /// Whether another generation belongs to the same stable logical key namespace.
    pub fn shares_graph_namespace_with(&self, other: &Self) -> bool {
        self.base
            .graph_namespace_id
            .same(&other.base.graph_namespace_id)
    }

    /// Number of ordered delta records currently retained.
    pub fn delta_len(&self) -> usize {
        self.delta.records.len()
    }

    /// Capacity of the bounded delta tail.
    pub fn delta_capacity(&self) -> usize {
        self.delta.budget.max_operations
    }

    /// Estimated logical bytes held by the current delta records/index/tombstones.
    pub fn estimated_delta_bytes(&self) -> usize {
        self.delta.estimated_bytes
    }

    /// Export the complete ordered delta prefix as an exact-base, process-local replay capability.
    /// No partial suffix can be constructed through this API.
    pub fn journal(&self) -> DeltaJournal {
        DeltaJournal {
            graph_namespace_id: self.base.graph_namespace_id.clone(),
            base_identity: self.base.base_identity.clone(),
            base_generation: self.base.base_generation,
            records: self.delta.records.clone(),
        }
    }

    /// Create a new immutable successor with one ordered delta operation.
    pub fn with_delta(&self, record: DeltaRecord) -> Result<Self, GraphError> {
        let mut delta = self.delta.clone();
        delta.append(&self.base, record)?;
        let version = self
            .version
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let publication_parent = self
            .publication_parent
            .clone()
            .unwrap_or_else(|| self.generation_identity.clone());
        Ok(Self {
            version,
            base: Arc::clone(&self.base),
            delta,
            generation_identity: HeadId::fresh(),
            publication_parent: Some(publication_parent),
            store_identity: self.store_identity.clone(),
        })
    }

    /// Materialize a new immutable CSR base and reset the delta tail.
    pub fn compact(&self) -> Result<Self, GraphError> {
        let version = self
            .version
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let scalar = self.to_scalar_graph()?;
        let publication_parent = self
            .publication_parent
            .clone()
            .unwrap_or_else(|| self.generation_identity.clone());
        let mut ever_edge_keys = self.base.ever_edge_keys.clone();
        ever_edge_keys.extend(self.delta.addition_index.keys().copied());
        let base = Arc::new(SegmentedCsr::from_scalar_graph_with_history(
            version,
            &scalar,
            self.base.segment_vertex_limit(),
            ever_edge_keys,
            self.base.graph_namespace_id.clone(),
        )?);
        Ok(Self {
            version,
            base,
            delta: DeltaOverlay::new(self.delta.budget)?,
            generation_identity: HeadId::fresh(),
            publication_parent: Some(publication_parent),
            store_identity: self.store_identity.clone(),
        })
    }

    /// Return the effective graph as the scalar reference representation.
    pub fn to_scalar_graph(&self) -> Result<ScalarGraph, GraphError> {
        let mut edges = self
            .base
            .all_edges()?
            .into_iter()
            .map(|edge| (edge.key, edge))
            .collect::<BTreeMap<_, _>>();

        for key in &self.delta.tombstones {
            edges.remove(key);
        }
        for (key, record_index) in &self.delta.addition_index {
            let record = self
                .delta
                .records
                .get(*record_index)
                .ok_or(GraphError::CorruptDeltaIndex)?;
            let edge = match &record.mutation {
                DeltaMutation::Add(edge) if edge.key == *key => edge,
                _ => return Err(GraphError::CorruptDeltaIndex),
            };
            if !self.delta.tombstones.contains(key) {
                edges.insert(*key, edge.clone());
            }
        }

        ScalarGraph::new(self.base.vertex_keys.iter().copied(), edges.into_values())
    }

    /// Return effective outgoing edges in canonical EdgeKey order.
    pub fn outgoing(&self, source: VertexKey) -> Result<Vec<EdgeRecord>, GraphError> {
        if self.base.ordinal_of(source).is_none() {
            return Err(GraphError::UnknownVertex(source));
        }

        let mut by_key = BTreeMap::new();
        for edge in self.base.outgoing(source)? {
            if !self.delta.tombstones.contains(&edge.key) {
                by_key.insert(edge.key, edge);
            }
        }
        for (key, record_index) in &self.delta.addition_index {
            let record = self
                .delta
                .records
                .get(*record_index)
                .ok_or(GraphError::CorruptDeltaIndex)?;
            let edge = match &record.mutation {
                DeltaMutation::Add(edge) if edge.key == *key => edge,
                _ => return Err(GraphError::CorruptDeltaIndex),
            };
            if edge.source == source && !self.delta.tombstones.contains(key) {
                by_key.insert(*key, edge.clone());
            }
        }
        Ok(by_key.into_values().collect())
    }

    fn for_each_outgoing(
        &self,
        source: VertexKey,
        visitor: &mut dyn FnMut(EdgeView) -> ControlFlow<GraphError>,
    ) -> Result<ControlFlow<GraphError>, GraphError> {
        let mut base_row = self.base.row_cursor(source)?;
        let mut addition_row = DeltaAdditionCursor::new(&self.delta, source);
        let mut next_base = base_row.next()?;
        let mut next_addition = addition_row.next()?;

        loop {
            let next = match (&next_base, &next_addition) {
                (Some(base_edge), Some(addition_edge)) => {
                    match base_edge.key.cmp(&addition_edge.key) {
                        std::cmp::Ordering::Less => {
                            let edge = next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_base = base_row.next()?;
                            Some(edge)
                        }
                        std::cmp::Ordering::Greater => {
                            let edge = next_addition.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_addition = addition_row.next()?;
                            Some(edge)
                        }
                        std::cmp::Ordering::Equal => {
                            return Err(GraphError::DuplicateEdge(base_edge.key));
                        }
                    }
                }
                (Some(_), None) => {
                    let edge = next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                    next_base = base_row.next()?;
                    Some(edge)
                }
                (None, Some(_)) => {
                    let edge = next_addition.take().ok_or(GraphError::CorruptDeltaIndex)?;
                    next_addition = addition_row.next()?;
                    Some(edge)
                }
                (None, None) => None,
            };

            let Some(edge) = next else {
                return Ok(ControlFlow::Continue(()));
            };
            if !self.delta.tombstones.contains(&edge.key) {
                let flow = visitor(edge);
                if let ControlFlow::Break(error) = flow {
                    return Ok(ControlFlow::Break(error));
                }
            }
        }
    }

    /// At-most-H reachability over the effective base-plus-delta graph.
    pub fn reachable_at_most_hops(
        &self,
        roots: &[VertexKey],
        max_hops: usize,
        budget: TraversalBudget,
    ) -> Result<BTreeSet<VertexKey>, GraphError> {
        self.reachable_at_most_hops_with_stats(roots, max_hops, budget)
            .map(|(visited, _stats)| visited)
    }

    /// At-most-H reachability plus deterministic bounded-work counters.
    pub fn reachable_at_most_hops_with_stats(
        &self,
        roots: &[VertexKey],
        max_hops: usize,
        budget: TraversalBudget,
    ) -> Result<(BTreeSet<VertexKey>, TraversalStats), GraphError> {
        bounded_bfs(
            roots,
            max_hops,
            budget,
            |vertex, visitor| self.for_each_outgoing(vertex, visitor),
            |vertex| self.base.ordinal_of(vertex).is_some(),
        )
    }
}

/// A lock-protected head pointer. Publishing a candidate is a single in-process CAS.
/// This MVP intentionally provides no rollback/restore API and no cross-process authority.
pub struct GraphStore {
    /// Unique authority token; GraphGeneration::clone never grants ownership of another store.
    store_identity: StoreId,
    head: RwLock<Arc<GraphGeneration>>,
}

impl GraphStore {
    /// Create a store with one already-built immutable generation.
    pub fn new(mut initial: GraphGeneration) -> Self {
        let store_identity = StoreId::fresh();
        // GraphStore::new establishes a new publication authority and a fresh root
        // head even when the supplied immutable generation came from another store
        // or was an unpublished candidate. Never inherit its staging predecessor.
        initial.generation_identity = HeadId::fresh();
        initial.publication_parent = None;
        initial.store_identity = Some(store_identity.clone());
        Self {
            store_identity,
            head: RwLock::new(Arc::new(initial)),
        }
    }

    /// Acquire a reader pin to the exact current immutable generation.
    pub fn pin(&self) -> Result<GraphReadPin, GraphError> {
        let head = self.head.read().map_err(|_| GraphError::LockPoisoned)?;
        Ok(GraphReadPin {
            generation: Arc::clone(&head),
        })
    }

    /// Compare-and-publish an unpublished candidate derived from the exact pinned head.
    ///
    /// A candidate may contain several local delta/compaction steps. Its publication
    /// parent must still be the exact current head. One concurrent writer wins.
    /// Previously pinned generations remain readable because each pin owns an Arc.
    pub fn publish(
        &self,
        expected_version: u64,
        candidate: Arc<GraphGeneration>,
    ) -> Result<(), GraphError> {
        let mut head = self.head.write().map_err(|_| GraphError::LockPoisoned)?;
        let candidate_belongs_to_store = candidate
            .store_identity
            .as_ref()
            .is_some_and(|identity| identity.same(&self.store_identity));
        if !candidate_belongs_to_store {
            return Err(GraphError::CandidateWrongStore);
        }
        let actual = head.version();
        if actual != expected_version {
            return Err(GraphError::PublishConflict {
                expected: expected_version,
                actual,
            });
        }

        let minimum_candidate = expected_version
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        if candidate.version() < minimum_candidate {
            return Err(GraphError::InvalidCandidateGeneration {
                expected: minimum_candidate,
                actual: candidate.version(),
            });
        }

        let parent_matches = candidate
            .publication_parent
            .as_ref()
            .is_some_and(|parent| parent.same(&head.generation_identity));
        if !parent_matches {
            return Err(GraphError::CandidateNotBasedOnHead);
        }

        // Clear the candidate's staging parent only in the committed store copy.
        // Subsequent candidates must descend from this newly committed identity.
        let mut committed = (*candidate).clone();
        committed.publication_parent = None;
        *head = Arc::new(committed);
        Ok(())
    }
}

/// An immutable reader pin. Dropping the last Arc permits process-local memory release;
/// it does not prove OS page return, remote replica drain, backup expiry, or durable GC.
#[derive(Debug, Clone)]
pub struct GraphReadPin {
    generation: Arc<GraphGeneration>,
}

impl GraphReadPin {
    /// Borrow the exact immutable generation held by this pin.
    pub fn generation(&self) -> &GraphGeneration {
        &self.generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    use std::thread;

    fn vertex(value: u128) -> VertexKey {
        VertexKey::from_u128(value)
    }

    fn edge_key(value: u128) -> EdgeKey {
        EdgeKey::from_u128(value)
    }

    fn edge(key: u128, source: u128, target: u128, relation_code: u16) -> EdgeRecord {
        let mut provenance_digest = [0_u8; 32];
        provenance_digest[0..16].copy_from_slice(&key.to_be_bytes());
        EdgeRecord::new(
            edge_key(key),
            vertex(source),
            vertex(target),
            relation_code,
            provenance_digest,
        )
    }

    fn fixture() -> ScalarGraph {
        ScalarGraph::new(
            [vertex(1), vertex(2), vertex(3), vertex(4), vertex(5)],
            [
                edge(10, 1, 2, 1),
                edge(11, 1, 2, 2),
                edge(12, 2, 3, 1),
                edge(13, 3, 4, 1),
                edge(14, 5, 4, 3),
            ],
        )
        .expect("fixture must be valid")
    }

    fn generation(
        graph: &ScalarGraph,
        segment_vertices: usize,
        delta_capacity: usize,
    ) -> GraphGeneration {
        GraphGeneration::from_scalar_graph(
            1,
            graph,
            segment_vertices,
            DeltaBudget::new(delta_capacity, delta_capacity.saturating_mul(512)),
        )
        .expect("generation must build")
    }

    fn traversal_budget(max_vertices: usize) -> TraversalBudget {
        TraversalBudget::new(max_vertices, 100_000, max_vertices.max(1))
    }

    #[test]
    fn segmented_soa_csr_preserves_parallel_edge_identity_and_hot_cold_columns() {
        let graph = fixture();
        let csr = SegmentedCsr::from_scalar_graph(7, &graph, 2).expect("CSR builds");

        assert_eq!(csr.base_generation(), 7);
        assert_eq!(csr.segment_vertex_limit(), 2);
        assert_eq!(csr.vertex_count(), 5);
        assert_eq!(csr.edge_count(), 5);
        assert_eq!(csr.segment_count(), 3);

        let outgoing = csr.outgoing(vertex(1)).expect("source exists");
        assert_eq!(outgoing.len(), 2);
        assert_eq!(outgoing[0].key, edge_key(10));
        assert_eq!(outgoing[1].key, edge_key(11));
        assert_eq!(outgoing[0].target, vertex(2));
        assert_eq!(outgoing[1].target, vertex(2));
        assert_ne!(outgoing[0].key, outgoing[1].key);
        assert_eq!(outgoing[0].relation_code, 1);
        assert_eq!(outgoing[1].relation_code, 2);
        assert_eq!(outgoing[0].provenance_digest[0..16], 10_u128.to_be_bytes());
    }

    #[test]
    fn scalar_oracle_and_segmented_csr_have_identical_bounded_reachability() {
        let graph = fixture();
        let csr = SegmentedCsr::from_scalar_graph(1, &graph, 2).expect("CSR builds");
        let base = Arc::new(csr);
        let empty_journal = DeltaJournal::empty_for_base(&base);
        let store =
            GraphGeneration::replay(Arc::clone(&base), &empty_journal, DeltaBudget::new(8, 4096))
                .expect("empty delta replays");

        for roots in [
            &[vertex(1)][..],
            &[vertex(1), vertex(5)][..],
            &[vertex(3)][..],
        ] {
            for max_hops in 0..=4 {
                let expected = graph
                    .reachable_at_most_hops(roots, max_hops, traversal_budget(16))
                    .expect("scalar traversal succeeds");
                let actual = store
                    .reachable_at_most_hops(roots, max_hops, traversal_budget(16))
                    .expect("CSR traversal succeeds");
                assert_eq!(actual, expected, "roots={roots:?} max_hops={max_hops}");
            }
        }
    }

    #[test]
    fn delta_additions_and_tombstones_are_keyed_by_logical_edge_identity() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);
        let changed = base
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("existing edge tombstone")
            .with_delta(DeltaRecord::add(2, edge(20, 2, 5, 9)))
            .expect("new edge addition");

        let outgoing_from_one = changed.outgoing(vertex(1)).expect("vertex exists");
        assert_eq!(outgoing_from_one.len(), 1);
        assert_eq!(outgoing_from_one[0].key, edge_key(11));

        let outgoing_from_two = changed.outgoing(vertex(2)).expect("vertex exists");
        assert_eq!(outgoing_from_two.len(), 2);
        assert_eq!(outgoing_from_two[0].key, edge_key(12));
        assert_eq!(outgoing_from_two[1].key, edge_key(20));

        let scalar = changed.to_scalar_graph().expect("materialization succeeds");
        assert!(!scalar.contains_edge(edge_key(10)));
        assert!(scalar.contains_edge(edge_key(11)));
        assert!(scalar.contains_edge(edge_key(20)));
        assert_eq!(scalar.edge_count(), 5);
    }

    #[test]
    fn delta_sequence_is_contiguous_and_overlay_capacity_is_fail_closed() {
        let graph = fixture();
        let base = generation(&graph, 2, 1);

        let wrong_sequence = base.with_delta(DeltaRecord::add(2, edge(20, 2, 5, 1)));
        assert_eq!(
            wrong_sequence,
            Err(GraphError::InvalidDeltaSequence {
                expected: 1,
                actual: 2
            })
        );

        let full = base
            .with_delta(DeltaRecord::add(1, edge(20, 2, 5, 1)))
            .expect("one delta fits");
        assert_eq!(
            full.with_delta(DeltaRecord::remove(2, edge_key(10))),
            Err(GraphError::DeltaOverlayFull { capacity: 1 })
        );
    }

    #[test]
    fn delta_byte_budget_rejects_before_sequence_or_payload_is_published() {
        let graph = fixture();
        let base = GraphGeneration::from_scalar_graph(1, &graph, 2, DeltaBudget::new(4, 1))
            .expect("non-zero empty overlay budget is valid");

        assert_eq!(
            base.with_delta(DeltaRecord::add(1, edge(20, 2, 5, 1))),
            Err(GraphError::DeltaOverlayBytesExceeded { max_bytes: 1 })
        );
        assert_eq!(base.delta_len(), 0);
        assert_eq!(base.estimated_delta_bytes(), 0);
    }

    #[test]
    fn delta_add_payload_has_one_journal_owner_and_a_small_key_index() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);
        let changed = base
            .with_delta(DeltaRecord::add(1, edge(20, 2, 5, 1)))
            .expect("delta add fits the byte budget");
        let expected = std::mem::size_of::<DeltaRecord>() + std::mem::size_of::<(EdgeKey, usize)>();
        assert_eq!(changed.estimated_delta_bytes(), expected);
        assert_eq!(changed.delta_len(), 1);
        assert_eq!(changed.journal().len(), 1);
    }

    #[test]
    fn debug_and_display_redact_stable_ids_and_provenance_digest() {
        let secret_key = VertexKey::from_u128(0xfeed_face_cafe_beef_dead_beef_0123_4567);
        let secret_edge = EdgeKey::from_u128(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);
        let record = EdgeRecord::new(
            secret_edge,
            secret_key,
            VertexKey::from_u128(2),
            7,
            [0xab; 32],
        );

        let vertex_debug = format!("{secret_key:?}");
        let edge_debug = format!("{secret_edge:?}");
        let record_debug = format!("{record:?}");
        let error_display = GraphError::UnknownVertex(secret_key).to_string();

        assert!(!vertex_debug.contains("feedfacecafebeefdeadbeef01234567"));
        assert!(!edge_debug.contains("0123456789abcdef0123456789abcdef"));
        assert!(!record_debug.contains(&"ab".repeat(32)));
        assert!(!error_display.contains("feedfacecafebeefdeadbeef01234567"));
    }

    #[test]
    fn tombstones_reject_absent_duplicate_and_reused_edge_keys() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);

        assert_eq!(
            base.with_delta(DeltaRecord::remove(1, edge_key(999))),
            Err(GraphError::EdgeNotPresent(edge_key(999)))
        );

        let removed = base
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("first tombstone succeeds");
        assert_eq!(
            removed.with_delta(DeltaRecord::remove(2, edge_key(10))),
            Err(GraphError::EdgeNotPresent(edge_key(10)))
        );

        let added = base
            .with_delta(DeltaRecord::add(1, edge(20, 2, 5, 1)))
            .expect("first addition succeeds");
        let removed_added = added
            .with_delta(DeltaRecord::remove(2, edge_key(20)))
            .expect("new edge can be tombstoned");
        assert_eq!(
            removed_added.with_delta(DeltaRecord::add(3, edge(20, 2, 5, 1))),
            Err(GraphError::EdgeKeyReused(edge_key(20)))
        );
    }

    #[test]
    fn edge_keys_remain_retired_after_compaction() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);
        let removed_base_edge = base
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("base edge tombstone")
            .compact()
            .expect("compaction preserves key history");
        assert_eq!(
            removed_base_edge.with_delta(DeltaRecord::add(1, edge(10, 1, 2, 1))),
            Err(GraphError::EdgeKeyReused(edge_key(10)))
        );

        let added_then_removed = base
            .with_delta(DeltaRecord::add(1, edge(20, 2, 5, 1)))
            .expect("new edge addition")
            .with_delta(DeltaRecord::remove(2, edge_key(20)))
            .expect("new edge tombstone")
            .compact()
            .expect("compaction carries delta key history");
        assert_eq!(
            added_then_removed.with_delta(DeltaRecord::add(1, edge(20, 2, 5, 1))),
            Err(GraphError::EdgeKeyReused(edge_key(20)))
        );
    }

    #[test]
    fn replay_from_base_and_ordered_journal_matches_online_state_and_compaction() {
        let graph = fixture();
        let base = Arc::new(SegmentedCsr::from_scalar_graph(10, &graph, 2).expect("base builds"));
        let records = vec![
            DeltaRecord::remove(1, edge_key(10)),
            DeltaRecord::add(2, edge(20, 2, 5, 9)),
            DeltaRecord::remove(3, edge_key(13)),
        ];

        let empty_journal = DeltaJournal::empty_for_base(&base);
        let mut online =
            GraphGeneration::replay(Arc::clone(&base), &empty_journal, DeltaBudget::new(8, 4096))
                .expect("base state");
        for record in &records {
            online = online
                .with_delta(record.clone())
                .expect("ordered journal applies");
        }

        let journal = online.journal();
        let recovered =
            GraphGeneration::replay(Arc::clone(&base), &journal, DeltaBudget::new(8, 4096))
                .expect("same-base in-memory replay reconstructs effective graph");
        assert_eq!(recovered.version(), online.version());
        assert_eq!(
            recovered.to_scalar_graph().expect("recovered scalar"),
            online.to_scalar_graph().expect("online scalar")
        );

        let compacted = recovered.compact().expect("local base compaction");
        assert_eq!(compacted.delta_len(), 0);
        assert_eq!(compacted.base_generation(), compacted.version());
        assert_eq!(
            compacted.to_scalar_graph().expect("compacted graph"),
            recovered.to_scalar_graph().expect("recovered graph")
        );
        assert!(recovered.shares_graph_namespace_with(&compacted));
    }

    #[test]
    fn delta_and_compacted_streaming_traversal_match_the_scalar_oracle() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);
        let changed = base
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("retire one parallel edge")
            .with_delta(DeltaRecord::add(2, edge(20, 2, 5, 9)))
            .expect("add a new edge");
        let oracle = changed.to_scalar_graph().expect("scalarized generation");

        for root in [vertex(1), vertex(2), vertex(3), vertex(5)] {
            for hops in 0..=4 {
                assert_eq!(
                    changed.reachable_at_most_hops(&[root], hops, traversal_budget(16)),
                    oracle.reachable_at_most_hops(&[root], hops, traversal_budget(16)),
                    "root={root:?}, hops={hops}"
                );
            }
        }

        let compacted = changed.compact().expect("compact changed graph");
        for root in [vertex(1), vertex(2), vertex(3), vertex(5)] {
            for hops in 0..=4 {
                assert_eq!(
                    compacted.reachable_at_most_hops(&[root], hops, traversal_budget(16)),
                    oracle.reachable_at_most_hops(&[root], hops, traversal_budget(16)),
                    "compacted root={root:?}, hops={hops}"
                );
            }
        }
    }

    #[test]
    fn reader_pin_keeps_old_generation_immutable_across_publication() {
        let graph = fixture();
        let store = GraphStore::new(generation(&graph, 2, 8));
        let old_pin = store.pin().expect("old reader pin");
        let candidate = old_pin
            .generation()
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("candidate delta")
            .compact()
            .expect("candidate compaction");

        store
            .publish(old_pin.generation().version(), Arc::new(candidate))
            .expect("successor publishes");

        assert_eq!(old_pin.generation().version(), 1);
        assert!(
            old_pin
                .generation()
                .to_scalar_graph()
                .expect("old graph")
                .contains_edge(edge_key(10))
        );

        let new_pin = store.pin().expect("new reader pin");
        assert_eq!(new_pin.generation().version(), 3);
        assert!(
            !new_pin
                .generation()
                .to_scalar_graph()
                .expect("new graph")
                .contains_edge(edge_key(10))
        );

        let next_candidate = new_pin
            .generation()
            .with_delta(DeltaRecord::add(1, edge(30, 4, 5, 7)))
            .expect("next candidate descends from the newly committed head");
        store
            .publish(new_pin.generation().version(), Arc::new(next_candidate))
            .expect("newly committed head accepts its own successor");
        assert_eq!(store.pin().expect("latest pin").generation().version(), 4);
    }

    #[test]
    fn cloned_candidate_cannot_be_published_twice_from_the_same_parent() {
        let graph = fixture();
        let store = GraphStore::new(generation(&graph, 2, 8));
        let pin = store.pin().expect("pin root head");
        let candidate = pin
            .generation()
            .with_delta(DeltaRecord::add(1, edge(80, 4, 5, 2)))
            .expect("candidate built from root");
        let stale_copy = candidate.clone();

        store
            .publish(pin.generation().version(), Arc::new(candidate))
            .expect("first copy publishes");
        assert_eq!(
            store.publish(pin.generation().version(), Arc::new(stale_copy)),
            Err(GraphError::PublishConflict {
                expected: 1,
                actual: 2
            })
        );
        assert_eq!(store.pin().expect("current head").generation().version(), 2);
    }

    #[test]
    fn concurrent_writers_cannot_publish_two_successors_of_the_same_head() {
        let graph = fixture();
        let store = Arc::new(GraphStore::new(generation(&graph, 2, 8)));
        let barrier = Arc::new(Barrier::new(2));
        let mut workers = Vec::new();

        for edge_id in [30_u128, 31_u128] {
            let store = Arc::clone(&store);
            let barrier = Arc::clone(&barrier);
            workers.push(thread::spawn(move || {
                let pin = store.pin().expect("pin current head");
                let candidate = pin
                    .generation()
                    .with_delta(DeltaRecord::add(1, edge(edge_id, 4, 5, 7)))
                    .expect("independent candidate");
                barrier.wait();
                store.publish(1, Arc::new(candidate)).is_ok()
            }));
        }

        let successes = workers
            .into_iter()
            .map(|worker| worker.join().expect("writer thread"))
            .filter(|published| *published)
            .count();

        assert_eq!(successes, 1);
        assert_eq!(store.pin().expect("final pin").generation().version(), 2);
    }

    #[test]
    fn store_identity_rejects_candidates_from_a_cloned_generation_root() {
        let graph = fixture();
        let root = generation(&graph, 2, 8);
        let store_a = GraphStore::new(root.clone());
        let store_b = GraphStore::new(root);
        let pin_a = store_a.pin().expect("pin store A");
        let pin_b = store_b.pin().expect("pin store B");
        assert!(
            pin_a
                .generation()
                .generation_identity
                .same(&pin_b.generation().generation_identity)
        );

        let candidate_a = pin_a
            .generation()
            .with_delta(DeltaRecord::add(1, edge(100, 4, 5, 7)))
            .expect("candidate is derived from store A");

        assert_eq!(
            store_b.publish(1, Arc::new(candidate_a.clone())),
            Err(GraphError::CandidateWrongStore)
        );
        assert_eq!(
            store_b
                .pin()
                .expect("store B remains unchanged")
                .generation()
                .version(),
            1
        );
        store_a
            .publish(1, Arc::new(candidate_a))
            .expect("store A accepts its own candidate");
        assert_eq!(store_a.pin().expect("new A head").generation().version(), 2);
    }

    #[test]
    fn replay_capability_is_bound_to_exact_graph_namespace_and_base() {
        let graph = fixture();
        let base_a = Arc::new(SegmentedCsr::from_scalar_graph(10, &graph, 2).expect("base A"));
        let journal = DeltaJournal::empty_for_base(&base_a);

        let other_graph = ScalarGraph::new(
            [vertex(1), vertex(2), vertex(3), vertex(4), vertex(5)],
            [edge(99, 1, 5, 4)],
        )
        .expect("other graph valid");
        let base_b =
            Arc::new(SegmentedCsr::from_scalar_graph(10, &other_graph, 2).expect("base B"));
        assert_eq!(
            GraphGeneration::replay(Arc::clone(&base_b), &journal, DeltaBudget::new(8, 4096)),
            Err(GraphError::ReplayGraphNamespaceMismatch)
        );

        let base_a_successor = Arc::new(
            SegmentedCsr::from_scalar_graph_with_history(
                11,
                &graph,
                2,
                graph.edges.keys().copied().collect(),
                base_a.graph_namespace_id.clone(),
            )
            .expect("new base in same namespace"),
        );
        assert_eq!(
            GraphGeneration::replay(base_a_successor, &journal, DeltaBudget::new(8, 4096)),
            Err(GraphError::ReplayBaseMismatch)
        );

        assert!(GraphGeneration::replay(base_a, &journal, DeltaBudget::new(8, 4096)).is_ok());

        let gap_base = Arc::new(SegmentedCsr::from_scalar_graph(10, &graph, 2).expect("gap base"));
        let mut gap_journal = DeltaJournal::empty_for_base(&gap_base);
        gap_journal
            .records
            .push(DeltaRecord::add(2, edge(90, 2, 5, 1)));
        assert_eq!(
            GraphGeneration::replay(gap_base, &gap_journal, DeltaBudget::new(8, 4096)),
            Err(GraphError::InvalidDeltaSequence {
                expected: 1,
                actual: 2
            })
        );
    }

    #[test]
    fn fresh_scalar_import_uses_a_new_key_namespace() {
        let graph = fixture();
        let original = SegmentedCsr::from_scalar_graph(1, &graph, 2).expect("first import");
        let imported_again = SegmentedCsr::from_scalar_graph(1, &graph, 2).expect("new import");
        assert!(
            !original
                .graph_namespace_id
                .same(&imported_again.graph_namespace_id)
        );
        assert!(!original.shares_graph_namespace_with(&imported_again));
        assert_eq!(original.ever_edge_keys, imported_again.ever_edge_keys);
    }

    #[test]
    fn invalid_endpoints_and_vertex_budget_fail_closed() {
        let missing = ScalarGraph::new([vertex(1)], [edge(1, 1, 2, 1)]);
        assert_eq!(
            missing,
            Err(GraphError::MissingEndpoint {
                edge: edge_key(1),
                vertex: vertex(2)
            })
        );

        let graph = fixture();
        assert_eq!(
            graph.reachable_at_most_hops(&[vertex(1)], 4, traversal_budget(2)),
            Err(GraphError::TraversalBudgetExceeded { limit: 2 })
        );
        assert!(
            graph
                .reachable_at_most_hops(&[vertex(1)], 0, traversal_budget(1))
                .expect("zero hops returns the root")
                .contains(&vertex(1))
        );
    }

    #[test]
    fn streaming_bfs_stops_at_edge_and_frontier_budgets_without_materializing_rows() {
        let vertices = (1_u128..=129).map(vertex).collect::<Vec<_>>();
        let edges = (2_u128..=129)
            .map(|target| edge(target + 1000, 1, target, 1))
            .collect::<Vec<_>>();
        let graph = ScalarGraph::new(vertices, edges).expect("star graph valid");

        assert_eq!(
            graph.reachable_at_most_hops(&[vertex(1)], 1, TraversalBudget::new(128, 1, 128),),
            Err(GraphError::TraversalEdgeBudgetExceeded {
                limit: 1,
                examined: 1
            })
        );

        assert_eq!(
            graph.reachable_at_most_hops(&[vertex(1)], 1, TraversalBudget::new(128, 128, 1),),
            Err(GraphError::TraversalFrontierBudgetExceeded { limit: 1 })
        );

        let (visited, stats) = graph
            .reachable_at_most_hops_with_stats(&[vertex(1)], 1, TraversalBudget::new(129, 128, 129))
            .expect("full streaming traversal fits budgets");
        assert_eq!(visited.len(), 129);
        assert_eq!(stats.rows_opened, 1);
        assert_eq!(stats.edges_examined, 128);
        assert_eq!(stats.vertices_visited, 129);
        assert_eq!(stats.frontier_peak_entries, 128);
        assert_eq!(stats.outgoing_row_materializations, 0);
    }

    #[test]
    fn delta_overlay_stream_merge_matches_materialized_outgoing_order() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);
        let changed = base
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("tombstone base edge")
            .with_delta(DeltaRecord::add(2, edge(20, 1, 5, 4)))
            .expect("add delta edge");

        let materialized = changed
            .outgoing(vertex(1))
            .expect("materialized reference row")
            .into_iter()
            .map(|edge| (edge.key, edge.target))
            .collect::<Vec<_>>();
        let mut streamed = Vec::new();
        changed
            .for_each_outgoing(vertex(1), &mut |edge| {
                streamed.push((edge.key, edge.target));
                ControlFlow::Continue(())
            })
            .expect("streamed row");
        assert_eq!(streamed, materialized);
    }

    #[test]
    fn deterministic_small_graph_sweep_matches_scalar_oracle() {
        let vertices = [vertex(1), vertex(2), vertex(3), vertex(4)];
        let candidates = [
            edge(1, 1, 2, 1),
            edge(2, 1, 3, 1),
            edge(3, 2, 3, 1),
            edge(4, 2, 4, 1),
            edge(5, 3, 4, 1),
            edge(6, 4, 1, 1),
        ];

        for mask in 0_u32..(1_u32 << candidates.len()) {
            let selected = candidates
                .iter()
                .enumerate()
                .filter(|(index, _)| (mask & (1_u32 << index)) != 0)
                .map(|(_, edge)| edge.clone())
                .collect::<Vec<_>>();
            let graph = ScalarGraph::new(vertices, selected).expect("small graph valid");
            let csr = SegmentedCsr::from_scalar_graph(1, &graph, 3).expect("CSR builds");
            let base = Arc::new(csr);
            let empty_journal = DeltaJournal::empty_for_base(&base);
            let generation =
                GraphGeneration::replay(base, &empty_journal, DeltaBudget::new(16, 8192))
                    .expect("empty delta");
            for root in vertices {
                for hops in 0..=3 {
                    assert_eq!(
                        graph.reachable_at_most_hops(&[root], hops, traversal_budget(8)),
                        generation.reachable_at_most_hops(&[root], hops, traversal_budget(8)),
                        "mask={mask:06b}, root={root:?}, hops={hops}"
                    );
                }
            }
        }
    }
}
