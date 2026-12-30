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
use std::sync::{Arc, RwLock};

/// Stable logical vertex identity. This is never a CSR ordinal.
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
        write!(f, "VertexKey({:032x})", self.0)
    }
}

/// Stable logical edge identity. Parallel edges keep distinct keys.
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
        write!(f, "EdgeKey({:032x})", self.0)
    }
}

/// One logical relationship. The edge key is independent of every physical slot.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// The generation counter cannot advance.
    GenerationOverflow,
    /// A writer based on a stale generation lost the publication CAS.
    PublishConflict { expected: u64, actual: u64 },
    /// Candidate must be the immediate successor of the expected generation.
    InvalidCandidateGeneration { expected: u64, actual: u64 },
    /// An unpublished candidate must descend from the exact pinned store head.
    CandidateNotBasedOnHead,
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

    /// At-most-H reachability, including roots at depth zero.
    ///
    /// The budget includes roots. Exceeding it returns an error rather than a
    /// misleading partial set; exact-H semantics are deliberately not provided
    /// by this API.
    pub fn reachable_at_most_hops(
        &self,
        roots: &[VertexKey],
        max_hops: usize,
        max_vertices: usize,
    ) -> Result<BTreeSet<VertexKey>, GraphError> {
        bounded_bfs(
            roots,
            max_hops,
            max_vertices,
            |vertex| self.outgoing(vertex),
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
    max_vertices: usize,
    mut outgoing: impl FnMut(VertexKey) -> Result<Vec<EdgeRecord>, GraphError>,
    contains_vertex: impl Fn(VertexKey) -> bool,
) -> Result<BTreeSet<VertexKey>, GraphError> {
    if roots.is_empty() {
        return Ok(BTreeSet::new());
    }
    if max_vertices == 0 {
        return Err(GraphError::TraversalBudgetExceeded { limit: 0 });
    }

    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();

    for root in roots.iter().copied() {
        if !contains_vertex(root) {
            return Err(GraphError::UnknownVertex(root));
        }
        if visited.insert(root) {
            if visited.len() > max_vertices {
                return Err(GraphError::TraversalBudgetExceeded {
                    limit: max_vertices,
                });
            }
            queue.push_back((root, 0_usize));
        }
    }

    while let Some((vertex, depth)) = queue.pop_front() {
        if depth >= max_hops {
            continue;
        }
        for edge in outgoing(vertex)? {
            if visited.insert(edge.target) {
                if visited.len() > max_vertices {
                    return Err(GraphError::TraversalBudgetExceeded {
                        limit: max_vertices,
                    });
                }
                queue.push_back((edge.target, depth + 1));
            }
        }
    }

    Ok(visited)
}

/// Immutable physical CSR segment with separate hot and cold edge columns.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CsrSegment {
    first_vertex: u32,
    vertex_count: u32,
    offsets: Vec<u32>,
    target_ordinals: Vec<u32>,
    edge_keys: Vec<EdgeKey>,
    relation_codes: Vec<u16>,
    provenance_digests: Vec<[u8; 32]>,
}

/// Immutable segmented CSR base. Dense ordinals are local to this base generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedCsr {
    base_generation: u64,
    segment_vertex_limit: u32,
    vertex_keys: Vec<VertexKey>,
    vertex_ordinals: BTreeMap<VertexKey, u32>,
    base_edge_keys: BTreeSet<EdgeKey>,
    /// Every edge key observed before or within this base's lifetime, including tombstones.
    ever_edge_keys: BTreeSet<EdgeKey>,
    segments: Vec<CsrSegment>,
}

impl SegmentedCsr {
    /// Build a deterministic segmented CSR base from the scalar oracle.
    pub fn from_scalar_graph(
        base_generation: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
    ) -> Result<Self, GraphError> {
        Self::from_scalar_graph_with_history(
            base_generation,
            graph,
            segment_vertex_limit,
            graph.edges.keys().copied().collect(),
        )
    }

    fn from_scalar_graph_with_history(
        base_generation: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
        mut ever_edge_keys: BTreeSet<EdgeKey>,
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
                vertex_ordinals
                    .get(&edge.source)
                    .copied()
                    .map(|source_ordinal| (source_ordinal, edge))
                    .ok_or(GraphError::UnknownVertex(edge.source))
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct DeltaOverlay {
    capacity: usize,
    records: Vec<DeltaRecord>,
    additions: BTreeMap<EdgeKey, EdgeRecord>,
    tombstones: BTreeSet<EdgeKey>,
    seen_edge_keys: BTreeSet<EdgeKey>,
    last_sequence: u64,
}

impl DeltaOverlay {
    fn new(capacity: usize) -> Result<Self, GraphError> {
        if capacity == 0 {
            return Err(GraphError::InvalidDeltaCapacity);
        }
        Ok(Self {
            capacity,
            records: Vec::new(),
            additions: BTreeMap::new(),
            tombstones: BTreeSet::new(),
            seen_edge_keys: BTreeSet::new(),
            last_sequence: 0,
        })
    }

    fn append(&mut self, base: &SegmentedCsr, record: DeltaRecord) -> Result<(), GraphError> {
        if self.records.len() >= self.capacity {
            return Err(GraphError::DeltaOverlayFull {
                capacity: self.capacity,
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

        match &record.mutation {
            DeltaMutation::Add(edge) => {
                if base.ever_edge_keys.contains(&edge.key)
                    || self.seen_edge_keys.contains(&edge.key)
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
                self.seen_edge_keys.insert(edge.key);
                self.additions.insert(edge.key, edge.clone());
            }
            DeltaMutation::Remove(key) => {
                let present_in_base = base.contains_edge(*key);
                let present_in_delta = self.additions.contains_key(key);
                if (!present_in_base && !present_in_delta) || self.tombstones.contains(key) {
                    return Err(GraphError::EdgeNotPresent(*key));
                }
                self.tombstones.insert(*key);
            }
        }

        self.last_sequence = record.sequence;
        self.records.push(record);
        Ok(())
    }
}

/// Immutable logical graph state: one CSR base plus a bounded ordered delta tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphGeneration {
    version: u64,
    base: Arc<SegmentedCsr>,
    delta: DeltaOverlay,
    /// Identity of this immutable generation; clones retain identity.
    generation_identity: Arc<()>,
    /// The exact committed head from which this unpublished candidate descends.
    /// Several local delta/compaction steps preserve the same publication parent.
    publication_parent: Option<Arc<()>>,
}

impl GraphGeneration {
    /// Build the first in-memory generation from a validated scalar graph.
    pub fn from_scalar_graph(
        version: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
        delta_capacity: usize,
    ) -> Result<Self, GraphError> {
        let base = Arc::new(SegmentedCsr::from_scalar_graph(
            version,
            graph,
            segment_vertex_limit,
        )?);
        Ok(Self {
            version,
            base,
            delta: DeltaOverlay::new(delta_capacity)?,
            generation_identity: Arc::new(()),
            publication_parent: None,
        })
    }

    /// Reconstruct a generation from a base and its externally retained ordered journal.
    ///
    /// This is deterministic replay logic only. The caller is responsible for
    /// durable journal storage and source-cut completeness.
    pub fn replay(
        base: Arc<SegmentedCsr>,
        records: &[DeltaRecord],
        delta_capacity: usize,
    ) -> Result<Self, GraphError> {
        let mut delta = DeltaOverlay::new(delta_capacity)?;
        let mut version = base.base_generation();
        for record in records {
            delta.append(&base, record.clone())?;
            version = version
                .checked_add(1)
                .ok_or(GraphError::GenerationOverflow)?;
        }
        Ok(Self {
            version,
            base,
            delta,
            generation_identity: Arc::new(()),
            publication_parent: None,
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

    /// Number of ordered delta records currently retained.
    pub fn delta_len(&self) -> usize {
        self.delta.records.len()
    }

    /// Capacity of the bounded delta tail.
    pub fn delta_capacity(&self) -> usize {
        self.delta.capacity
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
            .unwrap_or_else(|| Arc::clone(&self.generation_identity));
        Ok(Self {
            version,
            base: Arc::clone(&self.base),
            delta,
            generation_identity: Arc::new(()),
            publication_parent: Some(publication_parent),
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
            .unwrap_or_else(|| Arc::clone(&self.generation_identity));
        let mut ever_edge_keys = self.base.ever_edge_keys.clone();
        ever_edge_keys.extend(self.delta.seen_edge_keys.iter().copied());
        let base = Arc::new(SegmentedCsr::from_scalar_graph_with_history(
            version,
            &scalar,
            self.base.segment_vertex_limit(),
            ever_edge_keys,
        )?);
        Ok(Self {
            version,
            base,
            delta: DeltaOverlay::new(self.delta.capacity)?,
            generation_identity: Arc::new(()),
            publication_parent: Some(publication_parent),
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
        for (key, edge) in &self.delta.additions {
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
        for (key, edge) in &self.delta.additions {
            if edge.source == source && !self.delta.tombstones.contains(key) {
                by_key.insert(*key, edge.clone());
            }
        }
        Ok(by_key.into_values().collect())
    }

    /// At-most-H reachability over the effective base-plus-delta graph.
    pub fn reachable_at_most_hops(
        &self,
        roots: &[VertexKey],
        max_hops: usize,
        max_vertices: usize,
    ) -> Result<BTreeSet<VertexKey>, GraphError> {
        bounded_bfs(
            roots,
            max_hops,
            max_vertices,
            |vertex| self.outgoing(vertex),
            |vertex| self.base.ordinal_of(vertex).is_some(),
        )
    }
}

/// A lock-protected head pointer. Publishing a candidate is a single in-process CAS.
pub struct GraphStore {
    head: RwLock<Arc<GraphGeneration>>,
}

impl GraphStore {
    /// Create a store with one already-built immutable generation.
    pub fn new(initial: GraphGeneration) -> Self {
        Self {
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
            .is_some_and(|parent| Arc::ptr_eq(parent, &head.generation_identity));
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
        GraphGeneration::from_scalar_graph(1, graph, segment_vertices, delta_capacity)
            .expect("generation must build")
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
        let store = GraphGeneration::replay(Arc::new(csr), &[], 8).expect("empty delta replays");

        for roots in [
            &[vertex(1)][..],
            &[vertex(1), vertex(5)][..],
            &[vertex(3)][..],
        ] {
            for max_hops in 0..=4 {
                let expected = graph
                    .reachable_at_most_hops(roots, max_hops, 16)
                    .expect("scalar traversal succeeds");
                let actual = store
                    .reachable_at_most_hops(roots, max_hops, 16)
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
        let journal = vec![
            DeltaRecord::remove(1, edge_key(10)),
            DeltaRecord::add(2, edge(20, 2, 5, 9)),
            DeltaRecord::remove(3, edge_key(13)),
        ];

        let mut online = GraphGeneration::replay(Arc::clone(&base), &[], 8).expect("base state");
        for record in &journal {
            online = online
                .with_delta(record.clone())
                .expect("ordered journal applies");
        }

        let recovered = GraphGeneration::replay(Arc::clone(&base), &journal, 8)
            .expect("restart replay reconstructs same effective graph");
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
    fn publication_rejects_an_unrelated_candidate_with_the_same_version() {
        let graph = fixture();
        let store = GraphStore::new(generation(&graph, 2, 8));
        let unrelated_graph = ScalarGraph::new(
            [vertex(1), vertex(2), vertex(3), vertex(4), vertex(5)],
            [edge(99, 1, 5, 4)],
        )
        .expect("unrelated graph is valid");
        let unrelated = generation(&unrelated_graph, 2, 8)
            .with_delta(DeltaRecord::add(1, edge(100, 4, 5, 7)))
            .expect("unrelated candidate builds at the same version");

        assert_eq!(
            store.publish(1, Arc::new(unrelated)),
            Err(GraphError::CandidateNotBasedOnHead)
        );
        assert_eq!(store.pin().expect("current pin").generation().version(), 1);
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
            graph.reachable_at_most_hops(&[vertex(1)], 4, 2),
            Err(GraphError::TraversalBudgetExceeded { limit: 2 })
        );
        assert!(
            graph
                .reachable_at_most_hops(&[vertex(1)], 0, 1)
                .expect("zero hops returns the root")
                .contains(&vertex(1))
        );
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
            let generation = GraphGeneration::replay(Arc::new(csr), &[], 16).expect("empty delta");
            for root in vertices {
                for hops in 0..=3 {
                    assert_eq!(
                        graph.reachable_at_most_hops(&[root], hops, 8),
                        generation.reachable_at_most_hops(&[root], hops, 8),
                        "mask={mask:06b}, root={root:?}, hops={hops}"
                    );
                }
            }
        }
    }
}
