//! Amai-owned Graph Core MVP R2 candidate.
//!
//! Scope of this first implementation:
//! - durable logical identity is represented by typed 128-bit keys;
//! - scalar ordered graph is the reference oracle;
//! - immutable segmented CSR stores traversal columns in structure-of-arrays form;
//! - bounded immutable journal chunks are shared across candidate generations;
//! - candidate-only mutable tails never enter a committed Head;
//! - keys carry a runtime graph-namespace stamp at public API boundaries;
//! - physical traversal work and retained allocations have separate budgets;
//! - each published Head is immutable and reader pins retain coherent snapshots;
//! - compaction builds a new base and never mutates arrays visible to pinned readers.
//!
//! Explicit non-claims:
//! - no PostgreSQL source-cut adapter, ACL/currentness evaluator, or WMA admission;
//! - no durable disk journal, multi-process writer fence, distributed CAS, or OS reclaim
//!   receipt; replay capabilities remain process-local;
//! - no connection to the Amai CLI or production retrieval route yet.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::num::NonZeroU64;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

static NEXT_GRAPH_NAMESPACE_ID: AtomicU64 = AtomicU64::new(1);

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

opaque_identity!(BaseId);
opaque_identity!(HeadId);
opaque_identity!(StoreId);
opaque_identity!(ChunkId);

/// Process-local identity for one stable logical key space. It is not a secret or
/// authorization credential and is not a durable graph identifier.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct GraphNamespaceId(NonZeroU64);

#[derive(Debug)]
struct NamespaceAuthority {
    store_claimed: AtomicBool,
}

impl GraphNamespaceId {
    fn fresh() -> Result<Self, GraphError> {
        let value = NEXT_GRAPH_NAMESPACE_ID
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                current.checked_add(1)
            })
            .map_err(|_| GraphError::NamespaceIdExhausted)?;
        let value = NonZeroU64::new(value).ok_or(GraphError::NamespaceIdExhausted)?;
        Ok(Self(value))
    }
}

impl fmt::Debug for GraphNamespaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GraphNamespaceId([opaque])")
    }
}

/// Capability for creating live keys in one process-local graph namespace.
/// Cloning it preserves the namespace; `fresh()` creates a distinct key space.
#[derive(Debug, Clone)]
pub struct GraphNamespace {
    id: GraphNamespaceId,
    authority: Arc<NamespaceAuthority>,
}

impl GraphNamespace {
    pub fn fresh() -> Result<Self, GraphError> {
        Ok(Self {
            id: GraphNamespaceId::fresh()?,
            authority: Arc::new(NamespaceAuthority {
                store_claimed: AtomicBool::new(false),
            }),
        })
    }

    /// Mint a live vertex handle in this namespace.
    pub const fn vertex_key(&self, value: u128) -> VertexKey {
        VertexKey {
            namespace: self.id,
            value,
        }
    }

    /// Mint a live edge handle in this namespace.
    pub const fn edge_key(&self, value: u128) -> EdgeKey {
        EdgeKey {
            namespace: self.id,
            value,
        }
    }

    /// Rebind an imported numeric vertex ID into this namespace. This deliberately
    /// discards any provenance from the graph that supplied the raw number.
    pub const fn import_vertex_id(&self, value: u128) -> VertexKey {
        self.vertex_key(value)
    }

    /// Rebind an imported numeric edge ID into this namespace.
    pub const fn import_edge_id(&self, value: u128) -> EdgeKey {
        self.edge_key(value)
    }
}

/// Stable logical vertex identity within a `GraphNamespaceId`. This is never a CSR ordinal.
/// A raw key value is meaningful only when interpreted with its owning graph generation.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VertexKey {
    namespace: GraphNamespaceId,
    value: u128,
}

impl VertexKey {
    /// Return the raw number for explicit export only; it is not a live graph handle.
    pub const fn as_u128(self) -> u128 {
        self.value
    }

    fn belongs_to(self, namespace: GraphNamespaceId) -> bool {
        self.namespace == namespace
    }
}

impl fmt::Debug for VertexKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VertexKey([redacted])")
    }
}

/// Stable logical edge identity within a `GraphNamespaceId`. Parallel edges keep distinct keys.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EdgeKey {
    namespace: GraphNamespaceId,
    value: u128,
}

impl EdgeKey {
    /// Return the raw number for explicit export only; it is not a live graph handle.
    pub const fn as_u128(self) -> u128 {
        self.value
    }

    fn belongs_to(self, namespace: GraphNamespaceId) -> bool {
        self.namespace == namespace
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
    /// Maximum total physical work units: base slots, per-chunk source-index probes
    /// and delta journal records (including tombstones). This is not a live-edge count.
    pub max_edges_examined: usize,
    /// Maximum number of vertices held in the BFS frontier at once.
    pub max_frontier_entries: usize,
    /// Maximum number of adjacency rows opened during one traversal.
    pub max_rows_opened: usize,
    /// Maximum comparisons used to sort delta events and merge them with the CSR row.
    pub max_delta_comparisons: usize,
    /// Maximum logical VertexKey payload bytes retained by the reachability result set.
    /// BTree node and allocator overhead are intentionally not included.
    pub max_result_key_bytes: usize,
    /// Maximum EdgeRecord count returned by one bounded outgoing-row read.
    pub max_result_edge_records: usize,
    /// Maximum logical EdgeRecord payload bytes returned by one outgoing-row read.
    pub max_result_edge_payload_bytes: usize,
    /// Maximum delta records gathered for one source row before the streaming merge.
    pub max_delta_row_events: usize,
    /// Maximum temporary bytes for one row's index-slice and event-reference buffers.
    pub max_delta_row_temp_bytes: usize,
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
            max_rows_opened: max_vertices,
            max_delta_comparisons: max_edges_examined,
            max_result_key_bytes: max_vertices.saturating_mul(std::mem::size_of::<VertexKey>()),
            max_result_edge_records: max_edges_examined,
            max_result_edge_payload_bytes: max_edges_examined
                .saturating_mul(std::mem::size_of::<EdgeRecord>()),
            max_delta_row_events: max_edges_examined,
            max_delta_row_temp_bytes: max_edges_examined
                .saturating_mul(
                    std::mem::size_of::<(&[DeltaEntry], &[usize])>()
                        + std::mem::size_of::<&DeltaEntry>(),
                )
                .saturating_add(
                    (DELTA_MAX_SEALED_CHUNKS + 1)
                        .saturating_mul(std::mem::size_of::<(&[DeltaEntry], &[usize])>()),
                ),
        }
    }

    /// Override the per-row delta workspace bounds without changing legacy dimensions.
    pub const fn with_delta_row_limits(mut self, max_events: usize, max_temp_bytes: usize) -> Self {
        self.max_delta_row_events = max_events;
        self.max_delta_row_temp_bytes = max_temp_bytes;
        self
    }

    /// Override row-open, comparison and logical result-payload limits.
    pub const fn with_execution_limits(
        mut self,
        max_rows_opened: usize,
        max_delta_comparisons: usize,
        max_result_key_bytes: usize,
        max_result_edge_records: usize,
        max_result_edge_payload_bytes: usize,
    ) -> Self {
        self.max_rows_opened = max_rows_opened;
        self.max_delta_comparisons = max_delta_comparisons;
        self.max_result_key_bytes = max_result_key_bytes;
        self.max_result_edge_records = max_result_edge_records;
        self.max_result_edge_payload_bytes = max_result_edge_payload_bytes;
        self
    }
}

/// Deterministic work counters returned by the bounded traversal API.
/// edges_examined is total physical work units, not only live edges delivered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TraversalStats {
    pub rows_opened: usize,
    pub edges_examined: usize,
    pub base_edge_slots_examined: usize,
    pub delta_index_probes: usize,
    pub delta_records_examined: usize,
    pub delta_tombstones_examined: usize,
    pub delta_sort_comparisons: usize,
    pub delta_merge_comparisons: usize,
    pub delta_row_events_peak: usize,
    pub delta_row_temp_bytes_peak: usize,
    pub result_key_payload_bytes_peak: usize,
    pub result_edge_payload_bytes_peak: usize,
    pub result_edge_records_peak: usize,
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
    /// Create a logical edge record. All handles must belong to one namespace.
    pub fn new(
        key: EdgeKey,
        source: VertexKey,
        target: VertexKey,
        relation_code: u16,
        provenance_digest: [u8; 32],
    ) -> Result<Self, GraphError> {
        if key.namespace != source.namespace || key.namespace != target.namespace {
            return Err(GraphError::ForeignGraphNamespace);
        }
        Ok(Self {
            key,
            source,
            target,
            relation_code,
            provenance_digest,
        })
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
    /// Process-local namespace identity counter is exhausted; identities are never reused.
    NamespaceIdExhausted,
    /// A public key/record handle belongs to another graph namespace.
    ForeignGraphNamespace,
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
    /// The namespace already has a publication authority; use a shared GraphStore handle.
    NamespaceAlreadyOwned,
    /// A new store must start from a fresh, unpublished root generation.
    StoreRootMustBeFresh,
    /// Replay journal belongs to a different graph namespace.
    ReplayGraphNamespaceMismatch,
    /// Replay journal is bound to another exact CSR base object/generation.
    ReplayBaseMismatch,
    /// The delta index does not point to the expected journal Add record.
    CorruptDeltaIndex,
    /// A sealed journal chunk cannot be empty.
    EmptyDeltaChunk,
    /// The active immutable chunk chain reached its bound; compact before appending.
    DeltaChunkChainFull { max_chunks: usize },
    /// A traversal exceeded a measured physical-work or temporary-memory dimension.
    TraversalWorkBudgetExceeded {
        resource: &'static str,
        limit: usize,
    },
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
            Self::NamespaceIdExhausted => {
                f.write_str("process-local graph namespace identity space is exhausted")
            }
            Self::ForeignGraphNamespace => {
                f.write_str("graph key belongs to a different namespace")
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
            Self::NamespaceAlreadyOwned => {
                f.write_str("graph namespace already has a StoreId; clone the existing GraphStore handle")
            }
            Self::StoreRootMustBeFresh => {
                f.write_str("GraphStore root must be a fresh generation without delta history or another StoreId")
            }
            Self::ReplayGraphNamespaceMismatch => {
                f.write_str("delta journal belongs to another graph namespace")
            }
            Self::ReplayBaseMismatch => {
                f.write_str("delta journal is not bound to this exact CSR base")
            }
            Self::CorruptDeltaIndex => f.write_str("delta index does not match its journal record"),
            Self::EmptyDeltaChunk => f.write_str("an empty delta chunk cannot be sealed"),
            Self::DeltaChunkChainFull { max_chunks } => {
                write!(f, "delta chunk chain reached the configured bound {max_chunks}; compact first")
            }
            Self::TraversalWorkBudgetExceeded { resource, limit } => {
                write!(f, "traversal exceeded the {resource} budget {limit}")
            }
            Self::LockPoisoned => f.write_str("graph generation store lock is poisoned"),
        }
    }
}

impl std::error::Error for GraphError {}

/// Deterministic ordered reference graph. It favors clarity over traversal speed.
#[derive(Debug, Clone)]
pub struct ScalarGraph {
    graph_namespace_id: GraphNamespaceId,
    namespace_authority: Arc<NamespaceAuthority>,
    vertices: BTreeSet<VertexKey>,
    edges: BTreeMap<EdgeKey, EdgeRecord>,
}

impl ScalarGraph {
    /// Build and validate an immutable scalar graph.
    pub fn new(
        namespace: GraphNamespace,
        vertices: impl IntoIterator<Item = VertexKey>,
        edges: impl IntoIterator<Item = EdgeRecord>,
    ) -> Result<Self, GraphError> {
        let mut vertex_set = BTreeSet::new();
        for vertex in vertices {
            if !vertex.belongs_to(namespace.id) {
                return Err(GraphError::ForeignGraphNamespace);
            }
            if !vertex_set.insert(vertex) {
                return Err(GraphError::DuplicateVertex(vertex));
            }
        }

        let mut edge_map = BTreeMap::new();
        for edge in edges {
            if !edge.key.belongs_to(namespace.id)
                || !edge.source.belongs_to(namespace.id)
                || !edge.target.belongs_to(namespace.id)
            {
                return Err(GraphError::ForeignGraphNamespace);
            }
            if edge_map.contains_key(&edge.key) {
                return Err(GraphError::DuplicateEdge(edge.key));
            }
            validate_endpoints(&vertex_set, &edge)?;
            edge_map.insert(edge.key, edge);
        }

        Ok(Self {
            graph_namespace_id: namespace.id,
            namespace_authority: Arc::clone(&namespace.authority),
            vertices: vertex_set,
            edges: edge_map,
        })
    }

    /// The namespace capability required to create additional live key handles.
    pub fn namespace(&self) -> GraphNamespace {
        GraphNamespace {
            id: self.graph_namespace_id,
            authority: Arc::clone(&self.namespace_authority),
        }
    }

    /// Explicitly import this graph's raw IDs into a new namespace.
    pub fn rebind_to_fresh_namespace(&self) -> Result<Self, GraphError> {
        let namespace = GraphNamespace::fresh()?;
        let vertices = self
            .vertices
            .iter()
            .map(|key| namespace.vertex_key(key.value))
            .collect::<Vec<_>>();
        let edges = self
            .edges
            .values()
            .map(|edge| {
                EdgeRecord::new(
                    namespace.edge_key(edge.key.value),
                    namespace.vertex_key(edge.source.value),
                    namespace.vertex_key(edge.target.value),
                    edge.relation_code,
                    edge.provenance_digest,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(namespace, vertices, edges)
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
        key.belongs_to(self.graph_namespace_id) && self.vertices.contains(&key)
    }

    /// Return whether a stable edge key exists.
    pub fn contains_edge(&self, key: EdgeKey) -> bool {
        key.belongs_to(self.graph_namespace_id) && self.edges.contains_key(&key)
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
        if !source.belongs_to(self.graph_namespace_id) {
            return Err(GraphError::ForeignGraphNamespace);
        }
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
        stats: &mut TraversalStats,
        budget: TraversalBudget,
        visitor: &mut dyn FnMut(EdgeView) -> ControlFlow<GraphError>,
    ) -> Result<ControlFlow<GraphError>, GraphError> {
        if !source.belongs_to(self.graph_namespace_id) {
            return Err(GraphError::ForeignGraphNamespace);
        }
        if !self.vertices.contains(&source) {
            return Err(GraphError::UnknownVertex(source));
        }
        for edge in self.edges.values().filter(|edge| edge.source == source) {
            charge_physical_work(stats, budget, 1)?;
            stats.base_edge_slots_examined = stats
                .base_edge_slots_examined
                .checked_add(1)
                .ok_or(GraphError::GenerationOverflow)?;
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
        if roots
            .iter()
            .any(|root| !root.belongs_to(self.graph_namespace_id))
        {
            return Err(GraphError::ForeignGraphNamespace);
        }
        bounded_bfs(
            roots,
            max_hops,
            budget,
            |vertex, stats, budget, visitor| self.for_each_outgoing(vertex, stats, budget, visitor),
            |vertex| self.vertices.contains(&vertex),
        )
    }
}

impl PartialEq for ScalarGraph {
    fn eq(&self, other: &Self) -> bool {
        self.graph_namespace_id == other.graph_namespace_id
            && self.vertices == other.vertices
            && self.edges == other.edges
    }
}

impl Eq for ScalarGraph {}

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

fn charge_physical_work(
    stats: &mut TraversalStats,
    budget: TraversalBudget,
    units: usize,
) -> Result<(), GraphError> {
    let next = stats
        .edges_examined
        .checked_add(units)
        .ok_or(GraphError::GenerationOverflow)?;
    if next > budget.max_edges_examined {
        return Err(GraphError::TraversalEdgeBudgetExceeded {
            limit: budget.max_edges_examined,
            examined: stats.edges_examined,
        });
    }
    stats.edges_examined = next;
    Ok(())
}

fn charge_delta_comparison(
    stats: &mut TraversalStats,
    budget: TraversalBudget,
    is_sort: bool,
) -> Result<(), GraphError> {
    let total = stats
        .delta_sort_comparisons
        .checked_add(stats.delta_merge_comparisons)
        .ok_or(GraphError::GenerationOverflow)?;
    if total >= budget.max_delta_comparisons {
        return Err(GraphError::TraversalWorkBudgetExceeded {
            resource: "delta_comparisons",
            limit: budget.max_delta_comparisons,
        });
    }
    let counter = if is_sort {
        &mut stats.delta_sort_comparisons
    } else {
        &mut stats.delta_merge_comparisons
    };
    *counter = counter
        .checked_add(1)
        .ok_or(GraphError::GenerationOverflow)?;
    Ok(())
}

fn bounded_bfs(
    roots: &[VertexKey],
    max_hops: usize,
    budget: TraversalBudget,
    mut for_each_outgoing: impl FnMut(
        VertexKey,
        &mut TraversalStats,
        TraversalBudget,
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
            let result_key_bytes = visited
                .len()
                .checked_mul(std::mem::size_of::<VertexKey>())
                .ok_or(GraphError::GenerationOverflow)?;
            if result_key_bytes > budget.max_result_key_bytes {
                return Err(GraphError::TraversalWorkBudgetExceeded {
                    resource: "result_key_payload_bytes",
                    limit: budget.max_result_key_bytes,
                });
            }
            stats.result_key_payload_bytes_peak =
                stats.result_key_payload_bytes_peak.max(result_key_bytes);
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
        if stats.rows_opened >= budget.max_rows_opened {
            return Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "rows_opened",
                limit: budget.max_rows_opened,
            });
        }
        stats.rows_opened = stats
            .rows_opened
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let mut frontier_peak_entries = stats.frontier_peak_entries;
        let mut result_key_bytes_peak = stats.result_key_payload_bytes_peak;
        let flow = {
            let mut visit_edge = |edge: EdgeView| {
                if !visited.contains(&edge.target) {
                    if visited.len() >= budget.max_vertices {
                        return ControlFlow::Break(GraphError::TraversalBudgetExceeded {
                            limit: budget.max_vertices,
                        });
                    }
                    let Some(next_result_bytes) = visited
                        .len()
                        .checked_add(1)
                        .and_then(|count| count.checked_mul(std::mem::size_of::<VertexKey>()))
                    else {
                        return ControlFlow::Break(GraphError::GenerationOverflow);
                    };
                    if next_result_bytes > budget.max_result_key_bytes {
                        return ControlFlow::Break(GraphError::TraversalWorkBudgetExceeded {
                            resource: "result_key_payload_bytes",
                            limit: budget.max_result_key_bytes,
                        });
                    }
                    result_key_bytes_peak = result_key_bytes_peak.max(next_result_bytes);
                    if queue.len() >= budget.max_frontier_entries {
                        return ControlFlow::Break(GraphError::TraversalFrontierBudgetExceeded {
                            limit: budget.max_frontier_entries,
                        });
                    }
                    visited.insert(edge.target);
                    queue.push_back((edge.target, depth + 1));
                    frontier_peak_entries = frontier_peak_entries.max(queue.len());
                }
                ControlFlow::Continue(())
            };
            for_each_outgoing(vertex, &mut stats, budget, &mut visit_edge)?
        };
        stats.frontier_peak_entries = stats.frontier_peak_entries.max(frontier_peak_entries);
        stats.result_key_payload_bytes_peak = stats
            .result_key_payload_bytes_peak
            .max(result_key_bytes_peak);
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
#[derive(Clone)]
pub struct SegmentedCsr {
    base_generation: u64,
    segment_vertex_limit: u32,
    /// Opaque identity for one logical graph/key namespace (process-local MVP).
    graph_namespace_id: GraphNamespaceId,
    /// Shared namespace owner token; GraphStore claims it exactly once.
    namespace_authority: Arc<NamespaceAuthority>,
    /// Opaque identity for this exact immutable CSR base object.
    base_identity: BaseId,
    vertex_keys: Vec<VertexKey>,
    vertex_ordinals: BTreeMap<VertexKey, u32>,
    base_edge_keys: BTreeSet<EdgeKey>,
    /// Base-edge source lookup. Tombstoning an existing edge does not scan every row.
    edge_sources: BTreeMap<EdgeKey, VertexKey>,
    /// Every edge key observed before or within this base's lifetime, including tombstones.
    ever_edge_keys: BTreeSet<EdgeKey>,
    segments: Vec<CsrSegment>,
}

impl PartialEq for SegmentedCsr {
    fn eq(&self, other: &Self) -> bool {
        self.base_generation == other.base_generation
            && self.segment_vertex_limit == other.segment_vertex_limit
            && self.graph_namespace_id == other.graph_namespace_id
            && self.base_identity == other.base_identity
            && self.vertex_keys == other.vertex_keys
            && self.vertex_ordinals == other.vertex_ordinals
            && self.base_edge_keys == other.base_edge_keys
            && self.edge_sources == other.edge_sources
            && self.ever_edge_keys == other.ever_edge_keys
            && self.segments == other.segments
    }
}

impl Eq for SegmentedCsr {}

impl fmt::Debug for SegmentedCsr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SegmentedCsr")
            .field("base_generation", &self.base_generation)
            .field("segment_vertex_limit", &self.segment_vertex_limit)
            .field("vertex_count", &self.vertex_keys.len())
            .field("edge_count", &self.base_edge_keys.len())
            .field("source_lookup_count", &self.edge_sources.len())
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
    fn has_next(&self) -> bool {
        self.next_slot < self.end_slot
    }

    fn next_with_work(
        &mut self,
        stats: &mut TraversalStats,
        budget: TraversalBudget,
    ) -> Result<Option<EdgeView>, GraphError> {
        if !self.has_next() {
            return Ok(None);
        }
        charge_physical_work(stats, budget, 1)?;
        stats.base_edge_slots_examined = stats
            .base_edge_slots_examined
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        self.next()
    }

    fn next_record_with_work(
        &mut self,
        source: VertexKey,
        stats: &mut TraversalStats,
        budget: TraversalBudget,
    ) -> Result<Option<EdgeRecord>, GraphError> {
        if !self.has_next() {
            return Ok(None);
        }
        charge_physical_work(stats, budget, 1)?;
        stats.base_edge_slots_examined = stats
            .base_edge_slots_examined
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        self.next_record(source)
    }

    fn next_record(&mut self, source: VertexKey) -> Result<Option<EdgeRecord>, GraphError> {
        if !self.has_next() {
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
        Ok(Some(EdgeRecord {
            key: *self
                .segment
                .edge_keys
                .get(slot)
                .ok_or(GraphError::SegmentOffsetOverflow)?,
            source,
            target,
            relation_code: *self
                .segment
                .relation_codes
                .get(slot)
                .ok_or(GraphError::SegmentOffsetOverflow)?,
            provenance_digest: *self
                .segment
                .provenance_digests
                .get(slot)
                .ok_or(GraphError::SegmentOffsetOverflow)?,
        }))
    }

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
            graph.graph_namespace_id,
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
            namespace_authority: Arc::clone(&graph.namespace_authority),
            base_identity: BaseId::fresh(),
            vertex_keys,
            vertex_ordinals,
            base_edge_keys: graph.edges.keys().copied().collect(),
            edge_sources: graph
                .edges
                .values()
                .map(|edge| (edge.key, edge.source))
                .collect(),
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
        self.graph_namespace_id == other.graph_namespace_id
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

    /// Read one CSR row for the test oracle. Production callers use a budgeted generation API.
    #[cfg(test)]
    pub fn outgoing(&self, source: VertexKey) -> Result<Vec<EdgeRecord>, GraphError> {
        if !source.belongs_to(self.graph_namespace_id) {
            return Err(GraphError::ForeignGraphNamespace);
        }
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

const DELTA_CHUNK_MAX_OPERATIONS: usize = 32;
const DELTA_MAX_SEALED_CHUNKS: usize = 32;

/// A journal operation with its source resolved at admission time. Remove records
/// retain their source too, so queries never search unrelated graph rows.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DeltaEntry {
    record: DeltaRecord,
    source: VertexKey,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DeltaTail {
    records: Vec<DeltaEntry>,
    by_source: BTreeMap<VertexKey, Vec<usize>>,
    by_key: BTreeMap<EdgeKey, usize>,
    estimated_bytes: usize,
}

impl DeltaTail {
    fn new() -> Self {
        Self {
            records: Vec::new(),
            by_source: BTreeMap::new(),
            by_key: BTreeMap::new(),
            estimated_bytes: 0,
        }
    }
}

/// Immutable sealed chunk. The previous prefix is shared by Arc; indexes are
/// source-keyed and local to this bounded chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DeltaChunk {
    chunk_id: ChunkId,
    parent_chunk_id: Option<ChunkId>,
    parent: Option<Arc<DeltaChunk>>,
    graph_namespace_id: GraphNamespaceId,
    base_identity: BaseId,
    branch_parent_head_id: HeadId,
    sequence_start: u64,
    sequence_end_exclusive: u64,
    records: Vec<DeltaEntry>,
    by_source: BTreeMap<VertexKey, Vec<usize>>,
    by_key: BTreeMap<EdgeKey, usize>,
    estimated_bytes: usize,
}

impl DeltaChunk {
    fn seal(
        tail: &mut DeltaTail,
        parent: Option<Arc<DeltaChunk>>,
        namespace: GraphNamespaceId,
        base_identity: BaseId,
        branch_parent_head_id: HeadId,
    ) -> Result<Arc<Self>, GraphError> {
        if tail.records.is_empty() {
            return Err(GraphError::EmptyDeltaChunk);
        }
        let sequence_start = tail
            .records
            .first()
            .expect("non-empty tail")
            .record
            .sequence;
        let sequence_last = tail.records.last().expect("non-empty tail").record.sequence;
        let sequence_end_exclusive = sequence_last
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let chunk = Self {
            chunk_id: ChunkId::fresh(),
            parent_chunk_id: parent.as_ref().map(|chunk| chunk.chunk_id.clone()),
            parent,
            graph_namespace_id: namespace,
            base_identity,
            branch_parent_head_id,
            sequence_start,
            sequence_end_exclusive,
            records: std::mem::take(&mut tail.records),
            by_source: std::mem::take(&mut tail.by_source),
            by_key: std::mem::take(&mut tail.by_key),
            estimated_bytes: std::mem::take(&mut tail.estimated_bytes),
        };
        Ok(Arc::new(chunk))
    }
}

/// Materialize a short, bounded oldest-first view for replay/compaction only.
/// Candidate creation and ordinary publication retain just the persistent Arc root.
fn ordered_chunk_chain<'a>(
    root: Option<&'a Arc<DeltaChunk>>,
    expected_count: usize,
) -> Result<Vec<&'a DeltaChunk>, GraphError> {
    if expected_count > DELTA_MAX_SEALED_CHUNKS {
        return Err(GraphError::DeltaChunkChainFull {
            max_chunks: DELTA_MAX_SEALED_CHUNKS,
        });
    }
    let mut chunks = Vec::new();
    chunks
        .try_reserve_exact(expected_count)
        .map_err(|_| GraphError::AllocationFailed)?;
    let mut current = root.map(Arc::as_ref);
    while let Some(chunk) = current {
        if chunks.len() >= expected_count {
            return Err(GraphError::ReplayBaseMismatch);
        }
        chunks.push(chunk);
        current = chunk.parent.as_deref();
    }
    if chunks.len() != expected_count {
        return Err(GraphError::ReplayBaseMismatch);
    }
    chunks.reverse();
    Ok(chunks)
}

/// Process-local full-prefix journal capability. Sealed chunks are Arc-shared;
/// only the bounded tail is copied. It is not serializable or durable recovery.
#[derive(Clone, PartialEq, Eq)]
pub struct DeltaJournal {
    graph_namespace_id: GraphNamespaceId,
    base_identity: BaseId,
    base_generation: u64,
    chunk_root: Option<Arc<DeltaChunk>>,
    chunk_count: usize,
    tail: DeltaTail,
    last_sequence: u64,
    operation_count: usize,
    branch_parent_head_id: HeadId,
}

impl fmt::Debug for DeltaJournal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeltaJournal")
            .field("base_generation", &self.base_generation)
            .field("chunk_count", &self.chunk_count)
            .field("record_count", &self.len())
            .field("last_sequence", &self.last_sequence)
            .finish()
    }
}

impl DeltaJournal {
    pub fn empty_for_base(base: &SegmentedCsr) -> Self {
        Self {
            graph_namespace_id: base.graph_namespace_id,
            base_identity: base.base_identity.clone(),
            base_generation: base.base_generation,
            chunk_root: None,
            chunk_count: 0,
            tail: DeltaTail::new(),
            last_sequence: 0,
            operation_count: 0,
            branch_parent_head_id: HeadId::fresh(),
        }
    }

    pub fn len(&self) -> usize {
        self.operation_count
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DeltaOverlay {
    budget: DeltaBudget,
    /// Persistent immutable root: one Arc clone per candidate, independent of prefix length.
    chunk_root: Option<Arc<DeltaChunk>>,
    chunk_count: usize,
    tail: DeltaTail,
    last_sequence: u64,
    operation_count: usize,
    estimated_bytes: usize,
}

impl DeltaOverlay {
    fn new(budget: DeltaBudget) -> Result<Self, GraphError> {
        if budget.max_operations == 0 || budget.max_overlay_bytes == 0 {
            return Err(GraphError::InvalidDeltaBudget);
        }
        Ok(Self {
            budget,
            chunk_root: None,
            chunk_count: 0,
            tail: DeltaTail::new(),
            last_sequence: 0,
            operation_count: 0,
            estimated_bytes: 0,
        })
    }

    fn find_latest_entry(&self, key: EdgeKey) -> Option<&DeltaEntry> {
        if let Some(index) = self.tail.by_key.get(&key) {
            return self.tail.records.get(*index);
        }
        let mut chunk = self.chunk_root.as_deref();
        while let Some(current) = chunk {
            if let Some(index) = current.by_key.get(&key) {
                return current.records.get(*index);
            }
            chunk = current.parent.as_deref();
        }
        None
    }

    fn find_edge_source(&self, base: &SegmentedCsr, key: EdgeKey) -> Option<VertexKey> {
        if let Some(entry) = self.find_latest_entry(key) {
            return match &entry.record.mutation {
                DeltaMutation::Add(_) => Some(entry.source),
                DeltaMutation::Remove(_) => None,
            };
        }
        base.edge_sources.get(&key).copied()
    }

    fn seal_tail(
        &mut self,
        base: &SegmentedCsr,
        branch_parent_head_id: HeadId,
    ) -> Result<(), GraphError> {
        if self.tail.records.is_empty() {
            return Ok(());
        }
        if self.chunk_count >= DELTA_MAX_SEALED_CHUNKS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_MAX_SEALED_CHUNKS,
            });
        }
        let chunk = DeltaChunk::seal(
            &mut self.tail,
            self.chunk_root.clone(),
            base.graph_namespace_id,
            base.base_identity.clone(),
            branch_parent_head_id,
        )?;
        self.chunk_root = Some(chunk);
        self.chunk_count = self
            .chunk_count
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        Ok(())
    }

    fn append(
        &mut self,
        base: &SegmentedCsr,
        record: DeltaRecord,
        branch_parent_head_id: HeadId,
    ) -> Result<(), GraphError> {
        let source = match &record.mutation {
            DeltaMutation::Add(edge) => {
                if !edge.key.belongs_to(base.graph_namespace_id)
                    || !edge.source.belongs_to(base.graph_namespace_id)
                    || !edge.target.belongs_to(base.graph_namespace_id)
                {
                    return Err(GraphError::ForeignGraphNamespace);
                }
                if base.ever_edge_keys.contains(&edge.key)
                    || self.find_latest_entry(edge.key).is_some()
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
                edge.source
            }
            DeltaMutation::Remove(key) => {
                if !key.belongs_to(base.graph_namespace_id) {
                    return Err(GraphError::ForeignGraphNamespace);
                }
                self.find_edge_source(base, *key)
                    .ok_or(GraphError::EdgeNotPresent(*key))?
            }
        };

        if self.operation_count >= self.budget.max_operations {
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
        if self.tail.records.len() >= DELTA_CHUNK_MAX_OPERATIONS {
            self.seal_tail(base, branch_parent_head_id)?;
        }

        let key = match &record.mutation {
            DeltaMutation::Add(edge) => edge.key,
            DeltaMutation::Remove(key) => *key,
        };
        let additional_bytes = std::mem::size_of::<DeltaEntry>()
            .checked_add(std::mem::size_of::<(VertexKey, usize)>())
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(EdgeKey, usize)>()))
            .ok_or(GraphError::GenerationOverflow)?;
        let next_bytes = self
            .estimated_bytes
            .checked_add(additional_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        if next_bytes > self.budget.max_overlay_bytes {
            return Err(GraphError::DeltaOverlayBytesExceeded {
                max_bytes: self.budget.max_overlay_bytes,
            });
        }

        self.tail
            .records
            .try_reserve_exact(1)
            .map_err(|_| GraphError::AllocationFailed)?;
        let index = self.tail.records.len();
        let row = self.tail.by_source.entry(source).or_default();
        row.try_reserve(1)
            .map_err(|_| GraphError::AllocationFailed)?;
        row.push(index);
        self.tail.by_key.insert(key, index);
        self.tail.records.push(DeltaEntry {
            record: record.clone(),
            source,
        });
        self.tail.estimated_bytes = self
            .tail
            .estimated_bytes
            .checked_add(additional_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        self.last_sequence = record.sequence;
        self.operation_count += 1;
        self.estimated_bytes = next_bytes;
        Ok(())
    }

    fn row_events(
        &self,
        source: VertexKey,
        stats: &mut TraversalStats,
        budget: TraversalBudget,
    ) -> Result<Vec<&DeltaEntry>, GraphError> {
        let directory_capacity = self
            .chunk_count
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let directory_bytes = directory_capacity
            .checked_mul(std::mem::size_of::<(&[DeltaEntry], &[usize])>())
            .ok_or(GraphError::GenerationOverflow)?;
        if directory_bytes > budget.max_delta_row_temp_bytes {
            return Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "delta_row_temp_bytes",
                limit: budget.max_delta_row_temp_bytes,
            });
        }

        // Keep the index slices while counting, then read each source index exactly once.
        // This avoids rescanning the chunk root and makes the probe counter exact.
        let mut row_indexes: Vec<(&[DeltaEntry], &[usize])> = Vec::new();
        row_indexes
            .try_reserve_exact(directory_capacity)
            .map_err(|_| GraphError::AllocationFailed)?;
        let mut count = 0_usize;
        let mut tombstones = 0_usize;
        let mut current = self.chunk_root.as_deref();
        while let Some(chunk) = current {
            charge_physical_work(stats, budget, 1)?;
            stats.delta_index_probes = stats
                .delta_index_probes
                .checked_add(1)
                .ok_or(GraphError::GenerationOverflow)?;
            if let Some(indices) = chunk.by_source.get(&source) {
                count = count
                    .checked_add(indices.len())
                    .ok_or(GraphError::GenerationOverflow)?;
                row_indexes.push((chunk.records.as_slice(), indices.as_slice()));
            }
            current = chunk.parent.as_deref();
        }

        charge_physical_work(stats, budget, 1)?;
        stats.delta_index_probes = stats
            .delta_index_probes
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        if let Some(indices) = self.tail.by_source.get(&source) {
            count = count
                .checked_add(indices.len())
                .ok_or(GraphError::GenerationOverflow)?;
            row_indexes.push((self.tail.records.as_slice(), indices.as_slice()));
        }

        if count > budget.max_delta_row_events {
            return Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "delta_row_events",
                limit: budget.max_delta_row_events,
            });
        }
        let event_bytes = count
            .checked_mul(std::mem::size_of::<&DeltaEntry>())
            .ok_or(GraphError::GenerationOverflow)?;
        let temp_bytes = directory_bytes
            .checked_add(event_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        if temp_bytes > budget.max_delta_row_temp_bytes {
            return Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "delta_row_temp_bytes",
                limit: budget.max_delta_row_temp_bytes,
            });
        }
        charge_physical_work(stats, budget, count)?;
        let mut events = Vec::new();
        events
            .try_reserve_exact(count)
            .map_err(|_| GraphError::AllocationFailed)?;
        for (records, indices) in row_indexes {
            for index in indices {
                let entry = records.get(*index).ok_or(GraphError::CorruptDeltaIndex)?;
                if matches!(&entry.record.mutation, DeltaMutation::Remove(_)) {
                    tombstones = tombstones
                        .checked_add(1)
                        .ok_or(GraphError::GenerationOverflow)?;
                }
                events.push(entry);
            }
        }
        if events.len() != count {
            return Err(GraphError::CorruptDeltaIndex);
        }
        stats.delta_records_examined = stats
            .delta_records_examined
            .checked_add(count)
            .ok_or(GraphError::GenerationOverflow)?;
        stats.delta_tombstones_examined = stats
            .delta_tombstones_examined
            .checked_add(tombstones)
            .ok_or(GraphError::GenerationOverflow)?;
        stats.delta_row_events_peak = stats.delta_row_events_peak.max(count);
        stats.delta_row_temp_bytes_peak = stats.delta_row_temp_bytes_peak.max(temp_bytes);
        sort_delta_events(&mut events, stats, budget)?;
        Ok(events)
    }
}

fn delta_event_key(entry: &DeltaEntry) -> EdgeKey {
    match &entry.record.mutation {
        DeltaMutation::Add(edge) => edge.key,
        DeltaMutation::Remove(key) => *key,
    }
}

fn compare_delta_events(
    left: &DeltaEntry,
    right: &DeltaEntry,
    stats: &mut TraversalStats,
    budget: TraversalBudget,
) -> Result<std::cmp::Ordering, GraphError> {
    charge_delta_comparison(stats, budget, true)?;
    let key_order = delta_event_key(left).cmp(&delta_event_key(right));
    if key_order != std::cmp::Ordering::Equal {
        return Ok(key_order);
    }
    charge_delta_comparison(stats, budget, true)?;
    Ok(left.record.sequence.cmp(&right.record.sequence))
}

fn sift_delta_max_heap(
    events: &mut [&DeltaEntry],
    mut root: usize,
    end: usize,
    stats: &mut TraversalStats,
    budget: TraversalBudget,
) -> Result<(), GraphError> {
    loop {
        let left = root
            .checked_mul(2)
            .and_then(|value| value.checked_add(1))
            .ok_or(GraphError::GenerationOverflow)?;
        if left >= end {
            return Ok(());
        }
        let mut largest = left;
        let right = left + 1;
        if right < end
            && compare_delta_events(events[left], events[right], stats, budget)?
                == std::cmp::Ordering::Less
        {
            largest = right;
        }
        if compare_delta_events(events[root], events[largest], stats, budget)?
            != std::cmp::Ordering::Less
        {
            return Ok(());
        }
        events.swap(root, largest);
        root = largest;
    }
}

/// In-place heapsort with a comparison charged before each key/sequence comparison.
fn sort_delta_events(
    events: &mut [&DeltaEntry],
    stats: &mut TraversalStats,
    budget: TraversalBudget,
) -> Result<(), GraphError> {
    let len = events.len();
    for start in (0..(len / 2)).rev() {
        sift_delta_max_heap(events, start, len, stats, budget)?;
    }
    for end in (1..len).rev() {
        events.swap(0, end);
        sift_delta_max_heap(events, 0, end, stats, budget)?;
    }
    Ok(())
}

fn next_effective_delta_event_with_work<'a>(
    events: &'a [&'a DeltaEntry],
    cursor: &mut usize,
    stats: &mut TraversalStats,
    budget: TraversalBudget,
) -> Result<Option<(EdgeKey, &'a DeltaEntry)>, GraphError> {
    let Some(first) = events.get(*cursor).copied() else {
        return Ok(None);
    };
    let key = delta_event_key(first);
    let mut end = *cursor + 1;
    while let Some(next) = events.get(end) {
        charge_delta_comparison(stats, budget, false)?;
        let next_key = delta_event_key(next);
        if next_key != key {
            break;
        }
        end += 1;
    }
    let latest = events
        .get(end - 1)
        .copied()
        .ok_or(GraphError::CorruptDeltaIndex)?;
    *cursor = end;
    Ok(Some((key, latest)))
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
        if base.graph_namespace_id != journal.graph_namespace_id {
            return Err(GraphError::ReplayGraphNamespaceMismatch);
        }
        if !base.base_identity.same(&journal.base_identity)
            || base.base_generation != journal.base_generation
        {
            return Err(GraphError::ReplayBaseMismatch);
        }

        let ordered_chunks = ordered_chunk_chain(journal.chunk_root.as_ref(), journal.chunk_count)?;
        let mut delta = DeltaOverlay::new(delta_budget)?;
        if journal.operation_count > delta.budget.max_operations {
            return Err(GraphError::DeltaOverlayFull {
                capacity: delta.budget.max_operations,
            });
        }
        let mut version = base.base_generation();
        let mut expected_sequence = 1_u64;
        let mut previous_chunk: Option<&DeltaChunk> = None;
        let mut added_ever = BTreeSet::<EdgeKey>::new();
        let mut added_active = BTreeMap::<EdgeKey, VertexKey>::new();
        let mut tombstoned_base = BTreeSet::<EdgeKey>::new();
        for chunk in ordered_chunks.iter().copied() {
            if chunk.graph_namespace_id != base.graph_namespace_id
                || !chunk.base_identity.same(&base.base_identity)
                || chunk.branch_parent_head_id != journal.branch_parent_head_id
                || chunk.parent_chunk_id
                    != previous_chunk
                        .as_ref()
                        .map(|parent| parent.chunk_id.clone())
            {
                return Err(GraphError::ReplayBaseMismatch);
            }
            if let Some(parent) = previous_chunk {
                let linked = chunk
                    .parent
                    .as_deref()
                    .is_some_and(|candidate| std::ptr::eq(candidate, parent));
                if !linked {
                    return Err(GraphError::ReplayBaseMismatch);
                }
            } else if chunk.parent.is_some() {
                return Err(GraphError::ReplayBaseMismatch);
            }
            if chunk.records.is_empty()
                || chunk.records.len() > DELTA_CHUNK_MAX_OPERATIONS
                || chunk.sequence_start != expected_sequence
                || chunk.sequence_end_exclusive
                    != chunk
                        .sequence_start
                        .checked_add(chunk.records.len() as u64)
                        .ok_or(GraphError::GenerationOverflow)?
            {
                return Err(GraphError::InvalidDeltaSequence {
                    expected: expected_sequence,
                    actual: chunk.sequence_start,
                });
            }
            let mut observed_by_source = BTreeMap::<VertexKey, Vec<usize>>::new();
            let mut observed_by_key = BTreeMap::<EdgeKey, usize>::new();
            for (index, entry) in chunk.records.iter().enumerate() {
                if entry.record.sequence != expected_sequence
                    || !entry.source.belongs_to(base.graph_namespace_id)
                {
                    return Err(GraphError::InvalidDeltaSequence {
                        expected: expected_sequence,
                        actual: entry.record.sequence,
                    });
                }
                let key = match &entry.record.mutation {
                    DeltaMutation::Add(edge) => {
                        if !edge.key.belongs_to(base.graph_namespace_id)
                            || !edge.source.belongs_to(base.graph_namespace_id)
                            || !edge.target.belongs_to(base.graph_namespace_id)
                        {
                            return Err(GraphError::ForeignGraphNamespace);
                        }
                        if edge.source != entry.source {
                            return Err(GraphError::CorruptDeltaIndex);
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
                        if base.ever_edge_keys.contains(&edge.key) || !added_ever.insert(edge.key) {
                            return Err(GraphError::EdgeKeyReused(edge.key));
                        }
                        if added_active.insert(edge.key, edge.source).is_some() {
                            return Err(GraphError::EdgeKeyReused(edge.key));
                        }
                        edge.key
                    }
                    DeltaMutation::Remove(key) => {
                        if !key.belongs_to(base.graph_namespace_id) {
                            return Err(GraphError::ForeignGraphNamespace);
                        }
                        if base.base_edge_keys.contains(key) {
                            if base.edge_sources.get(key) != Some(&entry.source) {
                                return Err(GraphError::CorruptDeltaIndex);
                            }
                            if !tombstoned_base.insert(*key) {
                                return Err(GraphError::EdgeNotPresent(*key));
                            }
                        } else {
                            let Some(source) = added_active.remove(key) else {
                                return Err(GraphError::EdgeNotPresent(*key));
                            };
                            if source != entry.source {
                                return Err(GraphError::CorruptDeltaIndex);
                            }
                        }
                        *key
                    }
                };
                observed_by_source
                    .entry(entry.source)
                    .or_default()
                    .push(index);
                observed_by_key.insert(key, index);
                expected_sequence = expected_sequence
                    .checked_add(1)
                    .ok_or(GraphError::GenerationOverflow)?;
                version = version
                    .checked_add(1)
                    .ok_or(GraphError::GenerationOverflow)?;
            }
            if observed_by_source != chunk.by_source || observed_by_key != chunk.by_key {
                return Err(GraphError::CorruptDeltaIndex);
            }
            let estimated = chunk
                .records
                .len()
                .checked_mul(
                    std::mem::size_of::<DeltaEntry>()
                        + std::mem::size_of::<(VertexKey, usize)>()
                        + std::mem::size_of::<(EdgeKey, usize)>(),
                )
                .ok_or(GraphError::GenerationOverflow)?;
            if estimated != chunk.estimated_bytes {
                return Err(GraphError::CorruptDeltaIndex);
            }
            delta.operation_count = delta
                .operation_count
                .checked_add(chunk.records.len())
                .ok_or(GraphError::GenerationOverflow)?;
            delta.estimated_bytes = delta
                .estimated_bytes
                .checked_add(chunk.estimated_bytes)
                .ok_or(GraphError::GenerationOverflow)?;
            if delta.operation_count > delta.budget.max_operations {
                return Err(GraphError::DeltaOverlayFull {
                    capacity: delta.budget.max_operations,
                });
            }
            if delta.estimated_bytes > delta.budget.max_overlay_bytes {
                return Err(GraphError::DeltaOverlayBytesExceeded {
                    max_bytes: delta.budget.max_overlay_bytes,
                });
            }
            previous_chunk = Some(chunk);
        }
        delta.chunk_root = journal.chunk_root.clone();
        delta.chunk_count = journal.chunk_count;
        if journal.tail.records.len() > DELTA_CHUNK_MAX_OPERATIONS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_CHUNK_MAX_OPERATIONS,
            });
        }
        let tail_start_sequence = expected_sequence;
        for entry in &journal.tail.records {
            if entry.record.sequence != expected_sequence {
                return Err(GraphError::InvalidDeltaSequence {
                    expected: expected_sequence,
                    actual: entry.record.sequence,
                });
            }
            let before = delta.tail.records.len();
            let record = entry.record.clone();
            delta.append(&base, record, journal.branch_parent_head_id.clone())?;
            if delta.tail.records[before].source != entry.source {
                return Err(GraphError::CorruptDeltaIndex);
            }
            expected_sequence = expected_sequence
                .checked_add(1)
                .ok_or(GraphError::GenerationOverflow)?;
            version = version
                .checked_add(1)
                .ok_or(GraphError::GenerationOverflow)?;
        }
        if delta.tail.by_source != journal.tail.by_source
            || delta.tail.by_key != journal.tail.by_key
            || delta.tail.estimated_bytes != journal.tail.estimated_bytes
            || journal.last_sequence != expected_sequence.saturating_sub(1)
            || journal.last_sequence != delta.last_sequence
            || journal.operation_count != delta.operation_count
            || (journal.tail.records.is_empty() && tail_start_sequence > expected_sequence)
        {
            return Err(GraphError::CorruptDeltaIndex);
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
        self.base.graph_namespace_id == other.base.graph_namespace_id
    }

    /// Number of ordered delta records currently retained.
    pub fn delta_len(&self) -> usize {
        self.delta.operation_count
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
        let branch_parent_head_id = self
            .publication_parent
            .clone()
            .unwrap_or_else(|| self.generation_identity.clone());
        DeltaJournal {
            graph_namespace_id: self.base.graph_namespace_id,
            base_identity: self.base.base_identity.clone(),
            base_generation: self.base.base_generation,
            chunk_root: self.delta.chunk_root.clone(),
            chunk_count: self.delta.chunk_count,
            tail: self.delta.tail.clone(),
            last_sequence: self.delta.last_sequence,
            operation_count: self.delta.operation_count,
            branch_parent_head_id,
        }
    }

    /// Create a new immutable successor with one ordered delta operation.
    pub fn with_delta(&self, record: DeltaRecord) -> Result<Self, GraphError> {
        let mut delta = self.delta.clone();
        let publication_parent = self
            .publication_parent
            .clone()
            .unwrap_or_else(|| self.generation_identity.clone());
        delta.append(&self.base, record, publication_parent.clone())?;
        let version = self
            .version
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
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
        let ordered_chunks =
            ordered_chunk_chain(self.delta.chunk_root.as_ref(), self.delta.chunk_count)?;
        for chunk in ordered_chunks {
            for entry in &chunk.records {
                if let DeltaMutation::Add(edge) = &entry.record.mutation {
                    ever_edge_keys.insert(edge.key);
                }
            }
        }
        for entry in &self.delta.tail.records {
            if let DeltaMutation::Add(edge) = &entry.record.mutation {
                ever_edge_keys.insert(edge.key);
            }
        }
        let base = Arc::new(SegmentedCsr::from_scalar_graph_with_history(
            version,
            &scalar,
            self.base.segment_vertex_limit(),
            ever_edge_keys,
            self.base.graph_namespace_id,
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
        let ordered_chunks =
            ordered_chunk_chain(self.delta.chunk_root.as_ref(), self.delta.chunk_count)?;

        for chunk in ordered_chunks {
            for entry in &chunk.records {
                match &entry.record.mutation {
                    DeltaMutation::Add(edge) => {
                        if edge.source != entry.source
                            || !edge.key.belongs_to(self.base.graph_namespace_id)
                        {
                            return Err(GraphError::CorruptDeltaIndex);
                        }
                        edges.insert(edge.key, edge.clone());
                    }
                    DeltaMutation::Remove(key) => {
                        edges.remove(key);
                    }
                }
            }
        }
        for entry in &self.delta.tail.records {
            match &entry.record.mutation {
                DeltaMutation::Add(edge) => {
                    if edge.source != entry.source {
                        return Err(GraphError::CorruptDeltaIndex);
                    }
                    edges.insert(edge.key, edge.clone());
                }
                DeltaMutation::Remove(key) => {
                    edges.remove(key);
                }
            }
        }

        ScalarGraph::new(
            GraphNamespace {
                id: self.base.graph_namespace_id,
                authority: Arc::clone(&self.base.namespace_authority),
            },
            self.base.vertex_keys.iter().copied(),
            edges.into_values(),
        )
    }

    /// Return one effective outgoing row under explicit work and result-size budgets.
    pub fn outgoing_with_budget(
        &self,
        source: VertexKey,
        budget: TraversalBudget,
    ) -> Result<(Vec<EdgeRecord>, TraversalStats), GraphError> {
        if !source.belongs_to(self.base.graph_namespace_id) {
            return Err(GraphError::ForeignGraphNamespace);
        }
        if self.base.ordinal_of(source).is_none() {
            return Err(GraphError::UnknownVertex(source));
        }

        let mut stats = TraversalStats::default();
        let events = self.delta.row_events(source, &mut stats, budget)?;
        let mut event_cursor = 0_usize;
        let mut next_delta =
            next_effective_delta_event_with_work(&events, &mut event_cursor, &mut stats, budget)?;
        let mut base_row = self.base.row_cursor(source)?;
        let mut next_base = base_row.next_record_with_work(source, &mut stats, budget)?;
        let mut result = Vec::new();

        loop {
            let next = match (&next_base, &next_delta) {
                (Some(base_edge), Some((delta_key, _delta_entry))) => {
                    charge_delta_comparison(&mut stats, budget, false)?;
                    match base_edge.key.cmp(delta_key) {
                        std::cmp::Ordering::Less => {
                            let edge = next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_base =
                                base_row.next_record_with_work(source, &mut stats, budget)?;
                            Some(edge)
                        }
                        std::cmp::Ordering::Greater => {
                            let event = next_delta.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_delta = next_effective_delta_event_with_work(
                                &events,
                                &mut event_cursor,
                                &mut stats,
                                budget,
                            )?;
                            match &event.1.record.mutation {
                                DeltaMutation::Add(edge) => Some(edge.clone()),
                                DeltaMutation::Remove(_) => None,
                            }
                        }
                        std::cmp::Ordering::Equal => {
                            let base_edge =
                                next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_base =
                                base_row.next_record_with_work(source, &mut stats, budget)?;
                            let event = next_delta.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_delta = next_effective_delta_event_with_work(
                                &events,
                                &mut event_cursor,
                                &mut stats,
                                budget,
                            )?;
                            match &event.1.record.mutation {
                                DeltaMutation::Remove(_) => None,
                                DeltaMutation::Add(_) => {
                                    return Err(GraphError::DuplicateEdge(base_edge.key));
                                }
                            }
                        }
                    }
                }
                (Some(_), None) => {
                    let edge = next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                    next_base = base_row.next_record_with_work(source, &mut stats, budget)?;
                    Some(edge)
                }
                (None, Some((_key, _entry))) => {
                    let event = next_delta.take().ok_or(GraphError::CorruptDeltaIndex)?;
                    next_delta = next_effective_delta_event_with_work(
                        &events,
                        &mut event_cursor,
                        &mut stats,
                        budget,
                    )?;
                    match &event.1.record.mutation {
                        DeltaMutation::Add(edge) => Some(edge.clone()),
                        DeltaMutation::Remove(_) => None,
                    }
                }
                (None, None) => break,
            };

            if let Some(edge) = next {
                let next_count = result
                    .len()
                    .checked_add(1)
                    .ok_or(GraphError::GenerationOverflow)?;
                if next_count > budget.max_result_edge_records {
                    return Err(GraphError::TraversalWorkBudgetExceeded {
                        resource: "result_edge_records",
                        limit: budget.max_result_edge_records,
                    });
                }
                let next_bytes = next_count
                    .checked_mul(std::mem::size_of::<EdgeRecord>())
                    .ok_or(GraphError::GenerationOverflow)?;
                if next_bytes > budget.max_result_edge_payload_bytes {
                    return Err(GraphError::TraversalWorkBudgetExceeded {
                        resource: "result_edge_payload_bytes",
                        limit: budget.max_result_edge_payload_bytes,
                    });
                }
                result
                    .try_reserve(1)
                    .map_err(|_| GraphError::AllocationFailed)?;
                result.push(edge);
                stats.result_edge_records_peak = stats.result_edge_records_peak.max(next_count);
                stats.result_edge_payload_bytes_peak =
                    stats.result_edge_payload_bytes_peak.max(next_bytes);
            }
        }

        Ok((result, stats))
    }

    /// Unbounded materialization is retained only as a deterministic test oracle.
    #[cfg(test)]
    fn outgoing(&self, source: VertexKey) -> Result<Vec<EdgeRecord>, GraphError> {
        let budget = TraversalBudget::new(usize::MAX, usize::MAX, usize::MAX);
        self.outgoing_with_budget(source, budget)
            .map(|(records, _stats)| records)
    }

    #[cfg(test)]
    fn for_each_outgoing(
        &self,
        source: VertexKey,
        visitor: &mut dyn FnMut(EdgeView) -> ControlFlow<GraphError>,
    ) -> Result<ControlFlow<GraphError>, GraphError> {
        let mut stats = TraversalStats::default();
        let unbounded_budget = TraversalBudget::new(usize::MAX, usize::MAX, usize::MAX);
        self.for_each_outgoing_with_work(source, &mut stats, unbounded_budget, visitor)
    }

    fn for_each_outgoing_with_work(
        &self,
        source: VertexKey,
        stats: &mut TraversalStats,
        budget: TraversalBudget,
        visitor: &mut dyn FnMut(EdgeView) -> ControlFlow<GraphError>,
    ) -> Result<ControlFlow<GraphError>, GraphError> {
        if !source.belongs_to(self.base.graph_namespace_id) {
            return Err(GraphError::ForeignGraphNamespace);
        }
        if self.base.ordinal_of(source).is_none() {
            return Err(GraphError::UnknownVertex(source));
        }
        let events = self.delta.row_events(source, stats, budget)?;
        let mut event_cursor = 0_usize;
        let mut next_delta =
            next_effective_delta_event_with_work(&events, &mut event_cursor, stats, budget)?;
        let mut base_row = self.base.row_cursor(source)?;
        let mut next_base = base_row.next_with_work(stats, budget)?;

        loop {
            let next = match (&next_base, &next_delta) {
                (Some(base_edge), Some((delta_key, _delta_record))) => {
                    charge_delta_comparison(stats, budget, false)?;
                    match base_edge.key.cmp(delta_key) {
                        std::cmp::Ordering::Less => {
                            let edge = next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_base = base_row.next_with_work(stats, budget)?;
                            Some(edge)
                        }
                        std::cmp::Ordering::Greater => {
                            let event = next_delta.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_delta = next_effective_delta_event_with_work(
                                &events,
                                &mut event_cursor,
                                stats,
                                budget,
                            )?;
                            match &event.1.record.mutation {
                                DeltaMutation::Add(edge) => Some(EdgeView {
                                    key: edge.key,
                                    target: edge.target,
                                }),
                                DeltaMutation::Remove(_) => None,
                            }
                        }
                        std::cmp::Ordering::Equal => {
                            let edge = next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_base = base_row.next_with_work(stats, budget)?;
                            let event = next_delta.take().ok_or(GraphError::CorruptDeltaIndex)?;
                            next_delta = next_effective_delta_event_with_work(
                                &events,
                                &mut event_cursor,
                                stats,
                                budget,
                            )?;
                            match &event.1.record.mutation {
                                DeltaMutation::Remove(_) => None,
                                DeltaMutation::Add(_) => {
                                    return Err(GraphError::DuplicateEdge(edge.key));
                                }
                            }
                        }
                    }
                }
                (Some(_), None) => {
                    let edge = next_base.take().ok_or(GraphError::CorruptDeltaIndex)?;
                    next_base = base_row.next_with_work(stats, budget)?;
                    Some(edge)
                }
                (None, Some((_key, _record))) => {
                    let event = next_delta.take().ok_or(GraphError::CorruptDeltaIndex)?;
                    next_delta = next_effective_delta_event_with_work(
                        &events,
                        &mut event_cursor,
                        stats,
                        budget,
                    )?;
                    match &event.1.record.mutation {
                        DeltaMutation::Add(edge) => Some(EdgeView {
                            key: edge.key,
                            target: edge.target,
                        }),
                        DeltaMutation::Remove(_) => None,
                    }
                }
                (None, None) => return Ok(ControlFlow::Continue(())),
            };

            if let Some(edge) = next {
                if let ControlFlow::Break(error) = visitor(edge) {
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
        if roots
            .iter()
            .any(|root| !root.belongs_to(self.base.graph_namespace_id))
        {
            return Err(GraphError::ForeignGraphNamespace);
        }
        bounded_bfs(
            roots,
            max_hops,
            budget,
            |vertex, stats, budget, visitor| {
                self.for_each_outgoing_with_work(vertex, stats, budget, visitor)
            },
            |vertex| self.base.ordinal_of(vertex).is_some(),
        )
    }
}

/// Shared handle to one publication authority. Cloning a GraphStore clones the handle,
/// not an independent root or StoreId.
#[derive(Clone)]
pub struct GraphStore {
    core: Arc<GraphStoreCore>,
}

struct GraphStoreCore {
    store_identity: StoreId,
    head: RwLock<Arc<GraphGeneration>>,
}

impl GraphStore {
    /// Create a store with one already-built immutable generation.
    pub fn new(mut initial: GraphGeneration) -> Result<Self, GraphError> {
        if initial.store_identity.is_some()
            || initial.delta.operation_count != 0
            || initial.delta.chunk_root.is_some()
            || initial.delta.chunk_count != 0
            || !initial.delta.tail.records.is_empty()
        {
            return Err(GraphError::StoreRootMustBeFresh);
        }
        initial
            .base
            .namespace_authority
            .store_claimed
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| GraphError::NamespaceAlreadyOwned)?;
        let store_identity = StoreId::fresh();
        // A fresh GraphNamespace may have exactly one independent StoreCore.
        // Share it by cloning GraphStore; never construct a second root for the same key space.
        initial.generation_identity = HeadId::fresh();
        initial.publication_parent = None;
        initial.store_identity = Some(store_identity.clone());
        Ok(Self {
            core: Arc::new(GraphStoreCore {
                store_identity,
                head: RwLock::new(Arc::new(initial)),
            }),
        })
    }

    /// Acquire a reader pin to the exact current immutable generation.
    pub fn pin(&self) -> Result<GraphReadPin, GraphError> {
        let head = self
            .core
            .head
            .read()
            .map_err(|_| GraphError::LockPoisoned)?;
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
        mut candidate: GraphGeneration,
    ) -> Result<(), GraphError> {
        let mut head = self
            .core
            .head
            .write()
            .map_err(|_| GraphError::LockPoisoned)?;
        let candidate_belongs_to_store = candidate
            .store_identity
            .as_ref()
            .is_some_and(|identity| identity.same(&self.core.store_identity));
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

        let parent = candidate
            .publication_parent
            .as_ref()
            .filter(|parent| parent.same(&head.generation_identity))
            .cloned();
        let Some(parent) = parent else {
            return Err(GraphError::CandidateNotBasedOnHead);
        };

        // Seal the private bounded tail before the root swap. The published Head
        // therefore contains only immutable sealed chunks, never candidate memory.
        candidate.delta.seal_tail(&candidate.base, parent)?;
        candidate.publication_parent = None;
        *head = Arc::new(candidate);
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
    use std::sync::{Barrier, OnceLock};
    use std::thread;

    fn test_namespace() -> GraphNamespace {
        static NAMESPACE: OnceLock<GraphNamespace> = OnceLock::new();
        NAMESPACE
            .get_or_init(|| GraphNamespace::fresh().expect("test namespace"))
            .clone()
    }

    fn vertex(value: u128) -> VertexKey {
        test_namespace().vertex_key(value)
    }

    fn edge_key(value: u128) -> EdgeKey {
        test_namespace().edge_key(value)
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
        .expect("test edge handles share one namespace")
    }

    fn fixture() -> ScalarGraph {
        ScalarGraph::new(
            test_namespace(),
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
        let secret_key = vertex(0xfeed_face_cafe_beef_dead_beef_0123_4567);
        let secret_edge = edge_key(0x0123_4567_89ab_cdef_0123_4567_89ab_cdef);
        let record = EdgeRecord::new(secret_edge, secret_key, vertex(2), 7, [0xab; 32])
            .expect("diagnostic test edge handles share one namespace");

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
        let store = GraphStore::new(generation(&graph, 2, 8)).expect("fresh graph namespace store");
        let old_pin = store.pin().expect("old reader pin");
        let candidate = old_pin
            .generation()
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("candidate delta")
            .compact()
            .expect("candidate compaction");

        store
            .publish(old_pin.generation().version(), candidate)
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
            .publish(new_pin.generation().version(), next_candidate)
            .expect("newly committed head accepts its own successor");
        assert_eq!(store.pin().expect("latest pin").generation().version(), 4);
    }

    #[test]
    fn cloned_candidate_cannot_be_published_twice_from_the_same_parent() {
        let graph = fixture();
        let store = GraphStore::new(generation(&graph, 2, 8)).expect("fresh graph namespace store");
        let pin = store.pin().expect("pin root head");
        let candidate = pin
            .generation()
            .with_delta(DeltaRecord::add(1, edge(80, 4, 5, 2)))
            .expect("candidate built from root");
        let stale_copy = candidate.clone();

        store
            .publish(pin.generation().version(), candidate)
            .expect("first copy publishes");
        assert_eq!(
            store.publish(pin.generation().version(), stale_copy),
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
        let store = Arc::new(
            GraphStore::new(generation(&graph, 2, 8)).expect("fresh graph namespace store"),
        );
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
                store.publish(1, candidate).is_ok()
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
        let store_a = GraphStore::new(generation(&graph, 2, 8)).expect("fresh store A");
        let store_b = store_a.clone();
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

        store_b
            .publish(1, candidate_a)
            .expect("cloned GraphStore handle shares publication authority");
        assert_eq!(store_a.pin().expect("new A head").generation().version(), 2);

        let independent_graph = graph
            .rebind_to_fresh_namespace()
            .expect("fork/import creates a new key namespace");
        let independent_store = GraphStore::new(generation(&independent_graph, 2, 8))
            .expect("independent namespace owns an independent store");
        let independent_pin = independent_store.pin().expect("independent root pin");
        let stale_candidate = pin_b
            .generation()
            .with_delta(DeltaRecord::add(1, edge(101, 4, 5, 7)))
            .expect("candidate still belongs to original namespace/store");
        assert_eq!(
            independent_store.publish(independent_pin.generation().version(), stale_candidate),
            Err(GraphError::CandidateWrongStore)
        );
        assert_eq!(
            independent_store
                .pin()
                .expect("independent unchanged")
                .generation()
                .version(),
            1
        );
        assert_eq!(
            GraphStore::new(generation(&graph, 2, 8)).err(),
            Some(GraphError::NamespaceAlreadyOwned)
        );
    }

    #[test]
    fn replay_capability_is_bound_to_exact_graph_namespace_and_base() {
        let graph = fixture();
        let base_a = Arc::new(SegmentedCsr::from_scalar_graph(10, &graph, 2).expect("base A"));
        let journal = DeltaJournal::empty_for_base(&base_a);

        let other_namespace = GraphNamespace::fresh().expect("second graph namespace");
        let other_graph = ScalarGraph::new(
            other_namespace,
            [1, 2, 3, 4, 5].map(|value| other_namespace.vertex_key(value)),
            [EdgeRecord::new(
                other_namespace.edge_key(99),
                other_namespace.vertex_key(1),
                other_namespace.vertex_key(5),
                4,
                [0x99; 32],
            )
            .expect("foreign graph edge uses its namespace")],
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
                base_a.graph_namespace_id,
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
        let rebound_graph = graph
            .rebind_to_fresh_namespace()
            .expect("explicit fresh-namespace import");
        let imported_again =
            SegmentedCsr::from_scalar_graph(1, &rebound_graph, 2).expect("new import");
        assert_ne!(
            original.graph_namespace_id,
            imported_again.graph_namespace_id
        );
        assert!(!original.shares_graph_namespace_with(&imported_again));
        assert_eq!(original.ever_edge_keys, imported_again.ever_edge_keys);
    }

    #[test]
    fn invalid_endpoints_and_vertex_budget_fail_closed() {
        let missing = ScalarGraph::new(test_namespace(), [vertex(1)], [edge(1, 1, 2, 1)]);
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
        let graph = ScalarGraph::new(test_namespace(), vertices, edges).expect("star graph valid");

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
    fn persistent_delta_chunk_root_shares_prefix_and_replays_full_sequence() {
        let graph = fixture();
        let mut current = generation(&graph, 2, 128);
        let mut first_root = None;

        for sequence in 1_u64..=65 {
            current = current
                .with_delta(DeltaRecord::add(
                    sequence,
                    edge(100 + u128::from(sequence), 1, 5, sequence as u16),
                ))
                .expect("bounded append succeeds");
            if sequence == 33 {
                first_root = current.delta.chunk_root.clone();
            }
        }

        assert_eq!(current.delta.chunk_count, 2);
        let second_root = current
            .delta
            .chunk_root
            .as_ref()
            .expect("second sealed chunk");
        let shared_prefix = second_root.parent.as_ref().expect("first sealed chunk");
        assert!(Arc::ptr_eq(
            shared_prefix,
            first_root.as_ref().expect("first root captured"),
        ));

        let journal = current.journal();
        assert_eq!(journal.len(), 65);
        let replayed = GraphGeneration::replay(
            Arc::clone(&current.base),
            &journal,
            DeltaBudget::new(128, 128 * 512),
        )
        .expect("persistent root replays the complete ordered prefix");
        assert_eq!(replayed.delta_len(), 65);
        assert_eq!(
            replayed.to_scalar_graph().expect("replayed scalar view"),
            current.to_scalar_graph().expect("candidate scalar view"),
        );
    }

    #[test]
    fn replay_rejects_semantically_invalid_sealed_chunks_even_when_indexes_match() {
        let graph = fixture();
        let mut current = generation(&graph, 2, 64);
        for sequence in 1_u64..=33 {
            current = current
                .with_delta(DeltaRecord::add(
                    sequence,
                    edge(100 + u128::from(sequence), 1, 5, sequence as u16),
                ))
                .expect("bounded append succeeds");
        }
        assert_eq!(current.delta.chunk_count, 1);

        let mut journal = current.journal();
        let root = journal.chunk_root.as_mut().expect("sealed chunk exists");
        let chunk = Arc::make_mut(root);
        let first = chunk.records.first_mut().expect("sealed record exists");
        let key = match &first.record.mutation {
            DeltaMutation::Add(edge) => edge.key,
            DeltaMutation::Remove(key) => *key,
        };
        // Preserve the key, sequence, source and all index entries. Only semantics change:
        // deleting an edge that was never present must fail during replay.
        first.record.mutation = DeltaMutation::Remove(key);

        assert_eq!(
            GraphGeneration::replay(
                Arc::clone(&current.base),
                &journal,
                DeltaBudget::new(64, 64 * 512),
            ),
            Err(GraphError::EdgeNotPresent(key)),
        );
    }

    #[test]
    fn physical_traversal_budget_counts_delta_probes_records_tombstones_and_base_slots() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);
        let changed = base
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("tombstone base edge");

        let (visited, stats) = changed
            .reachable_at_most_hops_with_stats(&[vertex(1)], 1, TraversalBudget::new(8, 4, 8))
            .expect("all physical work units fit the budget");
        assert_eq!(visited, [vertex(1), vertex(2)].into_iter().collect());
        assert_eq!(stats.delta_index_probes, 1);
        assert_eq!(stats.delta_records_examined, 1);
        assert_eq!(stats.delta_tombstones_examined, 1);
        assert_eq!(stats.base_edge_slots_examined, 2);
        assert_eq!(stats.edges_examined, 4);

        assert_eq!(
            changed.reachable_at_most_hops(&[vertex(1)], 1, TraversalBudget::new(8, 3, 8),),
            Err(GraphError::TraversalEdgeBudgetExceeded {
                limit: 3,
                examined: 3,
            })
        );
    }

    #[test]
    fn bounded_outgoing_streams_csr_and_delta_under_result_budgets() {
        let graph = fixture();
        let generation = generation(&graph, 2, 8);
        let (row, stats) = generation
            .outgoing_with_budget(vertex(1), traversal_budget(16))
            .expect("outgoing row fits the bounded result budget");
        assert_eq!(row.len(), 2);
        assert_eq!(row[0].key, edge_key(10));
        assert_eq!(row[1].key, edge_key(11));
        assert_eq!(stats.base_edge_slots_examined, 2);
        assert_eq!(stats.result_edge_records_peak, 2);
        assert_eq!(
            stats.result_edge_payload_bytes_peak,
            2 * std::mem::size_of::<EdgeRecord>(),
        );

        let one_record = TraversalBudget::new(16, 128, 16).with_execution_limits(
            16,
            128,
            16 * std::mem::size_of::<VertexKey>(),
            1,
            std::mem::size_of::<EdgeRecord>(),
        );
        assert_eq!(
            generation.outgoing_with_budget(vertex(1), one_record),
            Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "result_edge_records",
                limit: 1,
            })
        );

        let one_payload = TraversalBudget::new(16, 128, 16).with_execution_limits(
            16,
            128,
            16 * std::mem::size_of::<VertexKey>(),
            8,
            std::mem::size_of::<EdgeRecord>(),
        );
        assert_eq!(
            generation.outgoing_with_budget(vertex(1), one_payload),
            Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "result_edge_payload_bytes",
                limit: std::mem::size_of::<EdgeRecord>(),
            })
        );
    }

    #[test]
    fn traversal_limits_rows_result_payload_and_delta_merge_comparisons() {
        let graph = fixture();
        let generation = generation(&graph, 2, 8);
        let no_rows = traversal_budget(16).with_execution_limits(
            0,
            128,
            16 * std::mem::size_of::<VertexKey>(),
            128,
            128 * std::mem::size_of::<EdgeRecord>(),
        );
        assert_eq!(
            generation.reachable_at_most_hops(&[vertex(1)], 1, no_rows),
            Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "rows_opened",
                limit: 0,
            })
        );

        let no_result_keys = traversal_budget(16).with_execution_limits(
            16,
            128,
            std::mem::size_of::<VertexKey>(),
            128,
            128 * std::mem::size_of::<EdgeRecord>(),
        );
        assert_eq!(
            generation.reachable_at_most_hops(&[vertex(1)], 1, no_result_keys),
            Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "result_key_payload_bytes",
                limit: std::mem::size_of::<VertexKey>(),
            })
        );

        let changed = generation
            .with_delta(DeltaRecord::remove(1, edge_key(10)))
            .expect("one tombstone is admitted");
        let no_comparisons = traversal_budget(16).with_execution_limits(
            16,
            0,
            16 * std::mem::size_of::<VertexKey>(),
            128,
            128 * std::mem::size_of::<EdgeRecord>(),
        );
        assert_eq!(
            changed.reachable_at_most_hops(&[vertex(1)], 1, no_comparisons),
            Err(GraphError::TraversalWorkBudgetExceeded {
                resource: "delta_comparisons",
                limit: 0,
            })
        );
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
            let graph =
                ScalarGraph::new(test_namespace(), vertices, selected).expect("small graph valid");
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
