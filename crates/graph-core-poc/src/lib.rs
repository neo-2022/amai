#![forbid(unsafe_code)]

//! POC-1: typed stable keys and an immutable segmented CSR snapshot.
//!
//! This crate uses synthetic inputs only. It is not a production authority,
//! is not integrated with Amai services, and does not implement ACL,
//! provenance, temporal/currentness, delta overlays, compaction, publication,
//! reclamation, caches, or Working Memory. Dense ordinals are local to one
//! snapshot and must never be persisted as identity.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::iter::FusedIterator;

/// A fixed-width identifier. The byte representation is stable; its meaning
/// is supplied only by a nominal wrapper such as [`VertexKey`] or [`EdgeKey`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct StableId([u8; 16]);

impl StableId {
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }
}

/// Persistent identity of a vertex. Never interchangeable with an ordinal.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct VertexKey(StableId);

impl VertexKey {
    pub const fn new(id: StableId) -> Self {
        Self(id)
    }

    pub const fn stable_id(self) -> StableId {
        self.0
    }
}

/// Persistent identity of a logical edge. Parallel edges use distinct keys.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct EdgeKey(StableId);

impl EdgeKey {
    pub const fn new(id: StableId) -> Self {
        Self(id)
    }

    pub const fn stable_id(self) -> StableId {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GraphKind(u16);

impl GraphKind {
    pub const fn new(code: u16) -> Self {
        Self(code)
    }

    pub const fn code(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScopeKind {
    Project,
    Tenant,
    Namespace,
}

/// Structural scope label carried in the immutable snapshot header.
/// It does not itself enforce authorization or isolation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScopeBoundary {
    kind: ScopeKind,
    id: StableId,
}

impl ScopeBoundary {
    pub const fn new(kind: ScopeKind, id: StableId) -> Self {
        Self { kind, id }
    }

    pub const fn kind(self) -> ScopeKind {
        self.kind
    }

    pub const fn id(self) -> StableId {
        self.id
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RelationCode(u16);

impl RelationCode {
    pub const fn new(code: u16) -> Self {
        Self(code)
    }

    pub const fn code(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StateCode(u8);

impl StateCode {
    pub const fn new(code: u8) -> Self {
        Self(code)
    }

    pub const fn code(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GraphHeader {
    graph_kind: GraphKind,
    scope: ScopeBoundary,
}

impl GraphHeader {
    pub const fn new(graph_kind: GraphKind, scope: ScopeBoundary) -> Self {
        Self { graph_kind, scope }
    }

    pub const fn graph_kind(self) -> GraphKind {
        self.graph_kind
    }

    pub const fn scope(self) -> ScopeBoundary {
        self.scope
    }
}

/// An input edge. The builder resolves both endpoint keys into snapshot-local
/// ordinals; those ordinals are never exposed as durable identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EdgeInput {
    source: VertexKey,
    destination: VertexKey,
    edge_key: EdgeKey,
    relation: RelationCode,
    state: StateCode,
}

impl EdgeInput {
    pub const fn new(
        source: VertexKey,
        destination: VertexKey,
        edge_key: EdgeKey,
        relation: RelationCode,
        state: StateCode,
    ) -> Self {
        Self {
            source,
            destination,
            edge_key,
            relation,
            state,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GraphError {
    ZeroSegmentCapacity,
    SegmentCapacityOverflow,
    VertexOrdinalOverflow,
    EdgeCountOverflow,
    SegmentOffsetOverflow,
    DuplicateVertexKey(VertexKey),
    DuplicateEdgeKey(EdgeKey),
    MissingSource(VertexKey),
    MissingDestination(VertexKey),
    InvariantViolation(&'static str),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct IndexedEdge {
    source_ordinal: u32,
    destination_ordinal: u32,
    edge_key: EdgeKey,
    relation: RelationCode,
    state: StateCode,
}

fn indexed_edge_order(left: &IndexedEdge, right: &IndexedEdge) -> Ordering {
    left.source_ordinal
        .cmp(&right.source_ordinal)
        .then_with(|| left.relation.0.cmp(&right.relation.0))
        .then_with(|| left.destination_ordinal.cmp(&right.destination_ordinal))
        .then_with(|| left.edge_key.cmp(&right.edge_key))
}

fn checked_vertex_ordinal(value: u64) -> Result<u32, GraphError> {
    u32::try_from(value).map_err(|_| GraphError::VertexOrdinalOverflow)
}

fn checked_segment_offset(value: u64) -> Result<u32, GraphError> {
    u32::try_from(value).map_err(|_| GraphError::SegmentOffsetOverflow)
}

/// One contiguous vertex range in the snapshot's forward CSR view.
/// Row offsets are local to this segment; destination ordinals are global to
/// this snapshot. All arrays are private and exposed only as immutable slices.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CsrSegment {
    first_vertex_ordinal: u32,
    vertex_count: u32,
    row_offsets: Vec<u32>,
    destination_ordinals: Vec<u32>,
    edge_keys: Vec<EdgeKey>,
    relation_codes: Vec<RelationCode>,
    state_codes: Vec<StateCode>,
}

impl CsrSegment {
    pub const fn first_vertex_ordinal(&self) -> u32 {
        self.first_vertex_ordinal
    }

    pub const fn vertex_count(&self) -> u32 {
        self.vertex_count
    }

    pub fn row_offsets(&self) -> &[u32] {
        &self.row_offsets
    }

    pub fn destination_ordinals(&self) -> &[u32] {
        &self.destination_ordinals
    }

    pub fn edge_keys(&self) -> &[EdgeKey] {
        &self.edge_keys
    }

    pub fn relation_codes(&self) -> &[RelationCode] {
        &self.relation_codes
    }

    pub fn state_codes(&self) -> &[StateCode] {
        &self.state_codes
    }

    pub fn edge_count(&self) -> usize {
        self.destination_ordinals.len()
    }
}

/// Immutable, directed, segmented CSR forward view.
///
/// The sorted `vertex_keys` vector defines deterministic snapshot-local u32
/// ordinals. Every segment covers a contiguous range in that vector.
#[derive(Debug)]
pub struct GraphSnapshot {
    header: GraphHeader,
    segment_capacity: u32,
    vertex_keys: Vec<VertexKey>,
    segments: Vec<CsrSegment>,
    edge_count: u64,
}

impl GraphSnapshot {
    /// Builds a deterministic directed snapshot from synthetic/keyed inputs.
    ///
    /// Vertices are sorted by stable key before ordinals are assigned. Edges
    /// are sorted within each source row by `(relation, destination ordinal,
    /// EdgeKey)`. No reverse edge is synthesized.
    pub fn build(
        header: GraphHeader,
        vertices: Vec<VertexKey>,
        edges: Vec<EdgeInput>,
        segment_capacity: usize,
    ) -> Result<Self, GraphError> {
        if segment_capacity == 0 {
            return Err(GraphError::ZeroSegmentCapacity);
        }

        let segment_capacity_u64 =
            u64::try_from(segment_capacity).map_err(|_| GraphError::SegmentCapacityOverflow)?;
        let segment_capacity_u32 =
            u32::try_from(segment_capacity_u64).map_err(|_| GraphError::SegmentCapacityOverflow)?;

        let vertex_count = checked_vertex_ordinal(
            u64::try_from(vertices.len()).map_err(|_| GraphError::VertexOrdinalOverflow)?,
        )?;
        let edge_count = u64::try_from(edges.len()).map_err(|_| GraphError::EdgeCountOverflow)?;

        let mut vertex_keys = vertices;
        vertex_keys.sort_unstable();
        for pair in vertex_keys.windows(2) {
            if pair[0] == pair[1] {
                return Err(GraphError::DuplicateVertexKey(pair[0]));
            }
        }

        // Keep the builder's transient edge representation flat. A Vec per
        // vertex adds one allocation/header per row and is especially wasteful
        // for large sparse graphs. Sort once, then stream rows into their final
        // segment-local CSR arrays.
        let mut indexed_edges = Vec::with_capacity(edges.len());
        let mut seen_edge_keys = HashSet::with_capacity(edges.len());

        for edge in edges {
            if !seen_edge_keys.insert(edge.edge_key) {
                return Err(GraphError::DuplicateEdgeKey(edge.edge_key));
            }

            let source_ordinal = vertex_keys
                .binary_search(&edge.source)
                .map_err(|_| GraphError::MissingSource(edge.source))?;
            let destination_ordinal = vertex_keys
                .binary_search(&edge.destination)
                .map_err(|_| GraphError::MissingDestination(edge.destination))?;

            indexed_edges.push(IndexedEdge {
                source_ordinal: checked_vertex_ordinal(
                    u64::try_from(source_ordinal).map_err(|_| GraphError::VertexOrdinalOverflow)?,
                )?,
                destination_ordinal: checked_vertex_ordinal(
                    u64::try_from(destination_ordinal)
                        .map_err(|_| GraphError::VertexOrdinalOverflow)?,
                )?,
                edge_key: edge.edge_key,
                relation: edge.relation,
                state: edge.state,
            });
        }
        indexed_edges.sort_unstable_by(indexed_edge_order);

        let segment_count = if vertex_keys.is_empty() {
            0
        } else {
            (vertex_keys.len() - 1) / segment_capacity + 1
        };
        let mut segments = Vec::with_capacity(segment_count);
        let mut first_vertex = 0usize;
        let mut edge_cursor = 0usize;

        while first_vertex < vertex_keys.len() {
            let end_vertex = first_vertex
                .checked_add(segment_capacity)
                .unwrap_or(vertex_keys.len())
                .min(vertex_keys.len());
            let local_vertex_count = end_vertex - first_vertex;
            let row_offset_capacity = local_vertex_count
                .checked_add(1)
                .ok_or(GraphError::SegmentOffsetOverflow)?;

            // `indexed_edges` is ordered by global source ordinal. Determine
            // this segment's exact edge range before allocating its parallel
            // CSR arrays. Besides avoiding repeated growth/reallocation, this
            // rejects a segment-local u32 offset overflow before allocating
            // the destination/key/relation/state arrays.
            let segment_edge_start = edge_cursor;
            let end_vertex_ordinal = checked_vertex_ordinal(
                u64::try_from(end_vertex).map_err(|_| GraphError::VertexOrdinalOverflow)?,
            )?;
            while indexed_edges
                .get(edge_cursor)
                .is_some_and(|edge| edge.source_ordinal < end_vertex_ordinal)
            {
                edge_cursor += 1;
            }
            let segment_edge_end = edge_cursor;
            let segment_edge_count = segment_edge_end - segment_edge_start;
            checked_segment_offset(
                u64::try_from(segment_edge_count).map_err(|_| GraphError::SegmentOffsetOverflow)?,
            )?;

            let mut row_offsets = Vec::with_capacity(row_offset_capacity);
            let mut destination_ordinals = Vec::with_capacity(segment_edge_count);
            let mut edge_keys = Vec::with_capacity(segment_edge_count);
            let mut relation_codes = Vec::with_capacity(segment_edge_count);
            let mut state_codes = Vec::with_capacity(segment_edge_count);
            row_offsets.push(0);
            let mut row_edge_cursor = segment_edge_start;

            for global_row in first_vertex..end_vertex {
                let source_ordinal = checked_vertex_ordinal(
                    u64::try_from(global_row).map_err(|_| GraphError::VertexOrdinalOverflow)?,
                )?;
                while let Some(edge) = indexed_edges.get(row_edge_cursor) {
                    if edge.source_ordinal != source_ordinal {
                        break;
                    }
                    destination_ordinals.push(edge.destination_ordinal);
                    edge_keys.push(edge.edge_key);
                    relation_codes.push(edge.relation);
                    state_codes.push(edge.state);
                    row_edge_cursor += 1;
                }
                let next_offset = checked_segment_offset(
                    u64::try_from(destination_ordinals.len())
                        .map_err(|_| GraphError::SegmentOffsetOverflow)?,
                )?;
                row_offsets.push(next_offset);
            }

            if row_edge_cursor != segment_edge_end {
                return Err(GraphError::InvariantViolation(
                    "segment edge range contains an unassigned source row",
                ));
            }

            let first_vertex_ordinal = checked_vertex_ordinal(
                u64::try_from(first_vertex).map_err(|_| GraphError::VertexOrdinalOverflow)?,
            )?;
            let local_vertex_count = checked_vertex_ordinal(
                u64::try_from(local_vertex_count).map_err(|_| GraphError::VertexOrdinalOverflow)?,
            )?;

            segments.push(CsrSegment {
                first_vertex_ordinal,
                vertex_count: local_vertex_count,
                row_offsets,
                destination_ordinals,
                edge_keys,
                relation_codes,
                state_codes,
            });
            first_vertex = end_vertex;
        }

        if edge_cursor != indexed_edges.len() {
            return Err(GraphError::InvariantViolation(
                "builder did not consume every indexed edge",
            ));
        }

        let snapshot = Self {
            header,
            segment_capacity: segment_capacity_u32,
            vertex_keys,
            segments,
            edge_count,
        };
        snapshot.check_invariants()?;
        debug_assert_eq!(snapshot.vertex_count(), vertex_count);
        Ok(snapshot)
    }

    pub const fn header(&self) -> GraphHeader {
        self.header
    }

    pub const fn vertex_count(&self) -> u32 {
        self.vertex_keys.len() as u32
    }

    pub const fn edge_count(&self) -> u64 {
        self.edge_count
    }

    pub const fn segment_capacity(&self) -> u32 {
        self.segment_capacity
    }

    pub fn vertex_keys(&self) -> &[VertexKey] {
        &self.vertex_keys
    }

    pub fn segments(&self) -> &[CsrSegment] {
        &self.segments
    }

    pub fn vertex_key(&self, ordinal: u32) -> Option<&VertexKey> {
        self.vertex_keys.get(ordinal as usize)
    }

    pub fn ordinal_of(&self, key: VertexKey) -> Option<u32> {
        self.vertex_keys
            .binary_search(&key)
            .ok()
            .and_then(|ordinal| u32::try_from(ordinal).ok())
    }

    /// Returns a read-only iterator for one directed source row.
    pub fn edges_from(&self, source: VertexKey) -> Result<NeighborIter<'_>, GraphError> {
        let source_ordinal = self
            .ordinal_of(source)
            .ok_or(GraphError::MissingSource(source))?;
        let segment_index = (source_ordinal / self.segment_capacity) as usize;
        let segment = self
            .segments
            .get(segment_index)
            .ok_or(GraphError::InvariantViolation("source segment is missing"))?;
        let local_row = (source_ordinal - segment.first_vertex_ordinal) as usize;
        let start = *segment
            .row_offsets
            .get(local_row)
            .ok_or(GraphError::InvariantViolation(
                "source row start is missing",
            ))? as usize;
        let end = *segment
            .row_offsets
            .get(local_row + 1)
            .ok_or(GraphError::InvariantViolation("source row end is missing"))?
            as usize;

        Ok(NeighborIter {
            snapshot: self,
            segment,
            position: start,
            end,
        })
    }

    /// Checks the representation without mutating or repairing it.
    pub fn check_invariants(&self) -> Result<(), GraphError> {
        if self.segment_capacity == 0 {
            return Err(GraphError::InvariantViolation("segment capacity is zero"));
        }
        if self.vertex_keys.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(GraphError::InvariantViolation(
                "vertex keys are not strictly increasing",
            ));
        }

        let vertex_count = checked_vertex_ordinal(
            u64::try_from(self.vertex_keys.len()).map_err(|_| GraphError::VertexOrdinalOverflow)?,
        )?;
        if vertex_count == 0 && !self.segments.is_empty() {
            return Err(GraphError::InvariantViolation(
                "empty snapshot contains CSR segments",
            ));
        }
        if vertex_count > 0 && self.segments.is_empty() {
            return Err(GraphError::InvariantViolation(
                "non-empty snapshot has no CSR segments",
            ));
        }

        let expected_segment_count = if vertex_count == 0 {
            0u64
        } else {
            (u64::from(vertex_count) - 1) / u64::from(self.segment_capacity) + 1
        };
        if u64::try_from(self.segments.len())
            .map_err(|_| GraphError::InvariantViolation("segment count does not fit u64"))?
            != expected_segment_count
        {
            return Err(GraphError::InvariantViolation(
                "segment count does not match vertex coverage",
            ));
        }

        let mut next_first_vertex = 0u32;
        let mut total_edges = 0u64;
        let mut seen_edge_keys = HashSet::new();

        for segment in &self.segments {
            let remaining_vertices = vertex_count.checked_sub(next_first_vertex).ok_or(
                GraphError::InvariantViolation("segment starts beyond vertex coverage"),
            )?;
            let expected_segment_vertices = remaining_vertices.min(self.segment_capacity);
            if segment.vertex_count != expected_segment_vertices {
                return Err(GraphError::InvariantViolation(
                    "segment widths do not match ordinal-to-segment routing",
                ));
            }
            if segment.first_vertex_ordinal != next_first_vertex {
                return Err(GraphError::InvariantViolation(
                    "segments are not contiguous",
                ));
            }
            if segment.vertex_count == 0 || segment.vertex_count > self.segment_capacity {
                return Err(GraphError::InvariantViolation(
                    "segment vertex count is outside capacity",
                ));
            }
            let expected_rows = (segment.vertex_count as usize)
                .checked_add(1)
                .ok_or(GraphError::SegmentOffsetOverflow)?;
            if segment.row_offsets.len() != expected_rows {
                return Err(GraphError::InvariantViolation(
                    "row offset count must equal vertex count plus one",
                ));
            }

            let edge_len = segment.destination_ordinals.len();
            if segment.edge_keys.len() != edge_len
                || segment.relation_codes.len() != edge_len
                || segment.state_codes.len() != edge_len
            {
                return Err(GraphError::InvariantViolation(
                    "parallel CSR arrays have different lengths",
                ));
            }
            if segment.row_offsets.first() != Some(&0)
                || segment.row_offsets.last().copied()
                    != Some(checked_segment_offset(
                        u64::try_from(edge_len).map_err(|_| GraphError::SegmentOffsetOverflow)?,
                    )?)
            {
                return Err(GraphError::InvariantViolation(
                    "row offsets do not span the segment edge arrays",
                ));
            }

            for pair in segment.row_offsets.windows(2) {
                if pair[0] > pair[1] || pair[1] as usize > edge_len {
                    return Err(GraphError::InvariantViolation(
                        "row offsets are not monotonic or exceed edge arrays",
                    ));
                }
            }

            for local_row in 0..segment.vertex_count as usize {
                let start = segment.row_offsets[local_row] as usize;
                let end = segment.row_offsets[local_row + 1] as usize;
                let source_ordinal = segment
                    .first_vertex_ordinal
                    .checked_add(
                        u32::try_from(local_row).map_err(|_| GraphError::VertexOrdinalOverflow)?,
                    )
                    .ok_or(GraphError::VertexOrdinalOverflow)?;
                for index in start..end {
                    let destination = segment.destination_ordinals[index];
                    if destination >= vertex_count {
                        return Err(GraphError::InvariantViolation(
                            "destination ordinal is outside this snapshot",
                        ));
                    }
                    if !seen_edge_keys.insert(segment.edge_keys[index]) {
                        return Err(GraphError::InvariantViolation(
                            "edge keys are not globally unique",
                        ));
                    }
                    if index > start {
                        let previous = index - 1;
                        let left = IndexedEdge {
                            source_ordinal,
                            destination_ordinal: segment.destination_ordinals[previous],
                            edge_key: segment.edge_keys[previous],
                            relation: segment.relation_codes[previous],
                            state: segment.state_codes[previous],
                        };
                        let right = IndexedEdge {
                            source_ordinal,
                            destination_ordinal: destination,
                            edge_key: segment.edge_keys[index],
                            relation: segment.relation_codes[index],
                            state: segment.state_codes[index],
                        };
                        if indexed_edge_order(&left, &right) == Ordering::Greater {
                            return Err(GraphError::InvariantViolation(
                                "source row is not in deterministic order",
                            ));
                        }
                    }
                }
            }

            total_edges = total_edges
                .checked_add(u64::try_from(edge_len).map_err(|_| GraphError::EdgeCountOverflow)?)
                .ok_or(GraphError::EdgeCountOverflow)?;
            next_first_vertex = next_first_vertex
                .checked_add(segment.vertex_count)
                .ok_or(GraphError::VertexOrdinalOverflow)?;
        }

        if next_first_vertex != vertex_count {
            return Err(GraphError::InvariantViolation(
                "segments do not cover every vertex",
            ));
        }
        if total_edges != self.edge_count {
            return Err(GraphError::InvariantViolation(
                "snapshot edge count does not match CSR arrays",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Neighbor<'a> {
    pub edge_key: &'a EdgeKey,
    pub destination: &'a VertexKey,
    pub relation: RelationCode,
    pub state: StateCode,
}

pub struct NeighborIter<'a> {
    snapshot: &'a GraphSnapshot,
    segment: &'a CsrSegment,
    position: usize,
    end: usize,
}

impl<'a> Iterator for NeighborIter<'a> {
    type Item = Neighbor<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.position >= self.end {
            return None;
        }
        let index = self.position;
        self.position += 1;
        let destination_ordinal = self.segment.destination_ordinals[index];
        Some(Neighbor {
            edge_key: &self.segment.edge_keys[index],
            destination: &self.snapshot.vertex_keys[destination_ordinal as usize],
            relation: self.segment.relation_codes[index],
            state: self.segment.state_codes[index],
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.end - self.position;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for NeighborIter<'_> {}
impl FusedIterator for NeighborIter<'_> {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn stable_id(value: u128) -> StableId {
        StableId::from_bytes(value.to_be_bytes())
    }

    fn vertex(value: u128) -> VertexKey {
        VertexKey::new(stable_id(value))
    }

    fn edge_key(value: u128) -> EdgeKey {
        EdgeKey::new(stable_id(value))
    }

    fn header() -> GraphHeader {
        GraphHeader::new(
            GraphKind::new(7),
            ScopeBoundary::new(ScopeKind::Project, stable_id(900)),
        )
    }

    fn edge(
        source: VertexKey,
        destination: VertexKey,
        key: u128,
        relation: u16,
        state: u8,
    ) -> EdgeInput {
        EdgeInput::new(
            source,
            destination,
            edge_key(key),
            RelationCode::new(relation),
            StateCode::new(state),
        )
    }

    type OracleRow = (EdgeKey, VertexKey, RelationCode, StateCode);

    /// Deliberately independent of CSR, segment offsets and snapshot ordinals.
    fn scalar_oracle(
        vertices: &[VertexKey],
        edges: &[EdgeInput],
    ) -> BTreeMap<VertexKey, Vec<OracleRow>> {
        let mut rows: BTreeMap<VertexKey, Vec<OracleRow>> = vertices
            .iter()
            .copied()
            .map(|key| (key, Vec::new()))
            .collect();
        for edge in edges {
            rows.get_mut(&edge.source)
                .expect("generated source belongs to vertex set")
                .push((edge.edge_key, edge.destination, edge.relation, edge.state));
        }
        for row in rows.values_mut() {
            row.sort_unstable_by(|left, right| {
                left.2
                    .code()
                    .cmp(&right.2.code())
                    .then_with(|| left.1.cmp(&right.1))
                    .then_with(|| left.0.cmp(&right.0))
            });
        }
        rows
    }

    fn actual_row(snapshot: &GraphSnapshot, source: VertexKey) -> Vec<OracleRow> {
        snapshot
            .edges_from(source)
            .unwrap()
            .map(|neighbor| {
                (
                    *neighbor.edge_key,
                    *neighbor.destination,
                    neighbor.relation,
                    neighbor.state,
                )
            })
            .collect()
    }

    #[test]
    fn invariant_check_rejects_segment_width_that_breaks_ordinal_routing() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2), vertex(3), vertex(4), vertex(5)],
            Vec::new(),
            3,
        )
        .unwrap();

        // This malformed [2, 3] partition passes the simpler coverage and
        // capacity checks, but ordinal / capacity would select the wrong row.
        snapshot.segments[0].vertex_count = 2;
        snapshot.segments[0].row_offsets.pop();
        snapshot.segments[1].first_vertex_ordinal = 2;
        snapshot.segments[1].vertex_count = 3;
        snapshot.segments[1].row_offsets.push(0);

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "segment widths do not match ordinal-to-segment routing"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_non_monotonic_row_offsets() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2), vertex(3)],
            vec![
                edge(vertex(1), vertex(2), 1, 1, 0),
                edge(vertex(2), vertex(3), 2, 1, 0),
            ],
            3,
        )
        .unwrap();
        snapshot.segments[0].row_offsets[1] = 2;
        snapshot.segments[0].row_offsets[2] = 1;

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "row offsets are not monotonic or exceed edge arrays"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_parallel_array_length_mismatch() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2)],
            vec![edge(vertex(1), vertex(2), 1, 1, 0)],
            2,
        )
        .unwrap();
        snapshot.segments[0].state_codes.pop();

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "parallel CSR arrays have different lengths"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_destination_ordinal_outside_snapshot() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2)],
            vec![edge(vertex(1), vertex(2), 1, 1, 0)],
            2,
        )
        .unwrap();
        snapshot.segments[0].destination_ordinals[0] = snapshot.vertex_count();

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "destination ordinal is outside this snapshot"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_snapshot_edge_count_mismatch() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2)],
            vec![edge(vertex(1), vertex(2), 1, 1, 0)],
            2,
        )
        .unwrap();
        snapshot.edge_count = 2;

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "snapshot edge count does not match CSR arrays"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_row_offsets_that_do_not_start_at_zero() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2)],
            vec![edge(vertex(1), vertex(2), 1, 1, 0)],
            2,
        )
        .unwrap();
        snapshot.segments[0].row_offsets[0] = 1;

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "row offsets do not span the segment edge arrays"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_duplicate_edge_keys_across_segments() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2), vertex(3), vertex(4)],
            vec![
                edge(vertex(1), vertex(4), 10, 1, 0),
                edge(vertex(3), vertex(2), 11, 1, 0),
            ],
            2,
        )
        .unwrap();
        snapshot.segments[1].edge_keys[0] = snapshot.segments[0].edge_keys[0];

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "edge keys are not globally unique"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_discontinuous_segment_coverage() {
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![vertex(1), vertex(2), vertex(3), vertex(4)],
            Vec::new(),
            2,
        )
        .unwrap();
        snapshot.segments[1].first_vertex_ordinal = 3;

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "segments are not contiguous"
            ))
        );
    }

    #[test]
    fn invariant_check_rejects_zero_vertex_segment_descriptors() {
        let vertices = vec![vertex(1), vertex(2), vertex(3), vertex(4)];
        for insertion_index in 0..=2 {
            let mut snapshot =
                GraphSnapshot::build(header(), vertices.clone(), Vec::new(), 2).unwrap();
            snapshot.segments.insert(
                insertion_index,
                CsrSegment {
                    first_vertex_ordinal: 0,
                    vertex_count: 0,
                    row_offsets: vec![0],
                    destination_ordinals: Vec::new(),
                    edge_keys: Vec::new(),
                    relation_codes: Vec::new(),
                    state_codes: Vec::new(),
                },
            );

            assert!(matches!(
                snapshot.check_invariants(),
                Err(GraphError::InvariantViolation(_))
            ));
        }
    }

    #[test]
    fn sparse_rows_preserve_local_offsets_and_global_edge_accounting() {
        let vertices: Vec<VertexKey> = (1..=8).map(vertex).collect();
        let snapshot = GraphSnapshot::build(
            header(),
            vertices.clone(),
            vec![
                edge(vertices[0], vertices[7], 10, 1, 0),
                edge(vertices[1], vertices[2], 11, 1, 0),
                edge(vertices[3], vertices[0], 12, 1, 0),
                edge(vertices[6], vertices[5], 13, 1, 0),
                edge(vertices[6], vertices[7], 14, 2, 1),
            ],
            3,
        )
        .unwrap();

        assert_eq!(snapshot.edge_count(), 5);
        assert_eq!(
            snapshot
                .segments()
                .iter()
                .map(CsrSegment::edge_count)
                .collect::<Vec<_>>(),
            vec![2, 1, 2]
        );
        assert_eq!(snapshot.segments()[0].row_offsets(), &[0, 1, 2, 2]);
        assert_eq!(snapshot.segments()[1].row_offsets(), &[0, 1, 1, 1]);
        assert_eq!(snapshot.segments()[2].row_offsets(), &[0, 2, 2]);
        assert_eq!(
            snapshot
                .segments()
                .iter()
                .map(CsrSegment::edge_count)
                .sum::<usize>() as u64,
            snapshot.edge_count()
        );
        snapshot.check_invariants().unwrap();
    }

    #[test]
    fn capacity_matrix_has_full_segments_and_at_most_one_short_tail() {
        let vertices: Vec<VertexKey> = (1..=7).map(vertex).collect();
        for capacity in [1usize, 2, 3, 7, 8, u32::MAX as usize] {
            let snapshot =
                GraphSnapshot::build(header(), vertices.clone(), Vec::new(), capacity).unwrap();
            let expected_segment_count = (vertices.len() - 1) / capacity + 1;

            assert_eq!(snapshot.segments().len(), expected_segment_count);
            for (index, segment) in snapshot.segments().iter().enumerate() {
                let expected_width = (vertices.len() - index * capacity).min(capacity);
                assert_eq!(segment.vertex_count() as usize, expected_width);
                assert!(segment.vertex_count() > 0);
                assert_eq!(segment.row_offsets().len(), expected_width + 1);
                assert_eq!(segment.row_offsets().last(), Some(&0));
                assert_eq!(segment.edge_count(), 0);
            }
            snapshot.check_invariants().unwrap();
        }
    }

    #[test]
    fn segment_capacity_above_u32_range_is_rejected_without_allocation() {
        if let Some(capacity) = (u32::MAX as usize).checked_add(1) {
            assert_eq!(
                GraphSnapshot::build(header(), vec![vertex(1)], Vec::new(), capacity).unwrap_err(),
                GraphError::SegmentCapacityOverflow
            );
        }
    }

    #[test]
    fn snapshot_local_ordinals_change_when_a_lower_key_is_inserted() {
        let second = vertex(2);
        let fourth = vertex(4);
        let first_snapshot =
            GraphSnapshot::build(header(), vec![second, fourth], Vec::new(), 2).unwrap();
        let second_snapshot =
            GraphSnapshot::build(header(), vec![vertex(1), second, fourth], Vec::new(), 2).unwrap();

        assert_eq!(first_snapshot.vertex_key(0), Some(&second));
        assert_eq!(second_snapshot.vertex_key(1), Some(&second));
        assert_eq!(first_snapshot.ordinal_of(second), Some(0));
        assert_eq!(second_snapshot.ordinal_of(second), Some(1));
        assert_ne!(
            first_snapshot.ordinal_of(second),
            second_snapshot.ordinal_of(second)
        );
        assert_eq!(first_snapshot.ordinal_of(fourth), Some(1));
        assert_eq!(second_snapshot.ordinal_of(fourth), Some(2));
    }

    #[test]
    fn neighbor_iterator_is_exact_size_and_fused() {
        let a = vertex(1);
        let b = vertex(2);
        let c = vertex(3);
        let snapshot = GraphSnapshot::build(
            header(),
            vec![a, b, c],
            vec![edge(a, b, 1, 1, 0), edge(a, c, 2, 2, 1)],
            2,
        )
        .unwrap();
        let mut iter = snapshot.edges_from(a).unwrap();

        assert_eq!(iter.len(), 2);
        assert_eq!(iter.next().unwrap().destination, &b);
        assert_eq!(iter.len(), 1);
        assert_eq!(iter.next().unwrap().destination, &c);
        assert_eq!(iter.len(), 0);
        assert!(iter.next().is_none());
        assert!(iter.next().is_none());
        assert_eq!(iter.len(), 0);
    }

    #[test]
    fn row_order_is_relation_then_destination_then_edge_key() {
        let a = vertex(1);
        let b = vertex(2);
        let c = vertex(3);
        let snapshot = GraphSnapshot::build(
            header(),
            vec![a, b, c],
            vec![
                edge(a, c, 90, 1, 0),
                edge(a, c, 10, 1, 9),
                edge(a, b, 50, 1, 7),
                edge(a, b, 5, 0, 4),
            ],
            3,
        )
        .unwrap();

        assert_eq!(
            actual_row(&snapshot, a),
            vec![
                (edge_key(5), b, RelationCode::new(0), StateCode::new(4)),
                (edge_key(50), b, RelationCode::new(1), StateCode::new(7)),
                (edge_key(10), c, RelationCode::new(1), StateCode::new(9)),
                (edge_key(90), c, RelationCode::new(1), StateCode::new(0)),
            ]
        );
    }

    #[test]
    fn invariant_check_rejects_reordered_edges_within_a_source_row() {
        let a = vertex(1);
        let b = vertex(2);
        let c = vertex(3);
        let mut snapshot = GraphSnapshot::build(
            header(),
            vec![a, b, c],
            vec![edge(a, b, 10, 1, 0), edge(a, c, 20, 1, 0)],
            3,
        )
        .unwrap();

        // Preserve the parallel-array association while violating the
        // canonical (relation, destination ordinal, EdgeKey) row order.
        let segment = &mut snapshot.segments[0];
        segment.destination_ordinals.swap(0, 1);
        segment.edge_keys.swap(0, 1);
        segment.relation_codes.swap(0, 1);
        segment.state_codes.swap(0, 1);

        assert_eq!(
            snapshot.check_invariants(),
            Err(GraphError::InvariantViolation(
                "source row is not in deterministic order"
            ))
        );
    }

    #[test]
    fn duplicate_edge_key_for_same_endpoints_is_rejected() {
        let a = vertex(1);
        let b = vertex(2);
        let duplicate = edge_key(5);
        assert_eq!(
            GraphSnapshot::build(
                header(),
                vec![a, b],
                vec![
                    edge(a, b, 5, 1, 0),
                    EdgeInput::new(a, b, duplicate, RelationCode::new(1), StateCode::new(0)),
                ],
                2,
            )
            .unwrap_err(),
            GraphError::DuplicateEdgeKey(duplicate)
        );
    }

    #[test]
    fn empty_graph_is_valid() {
        let snapshot = GraphSnapshot::build(header(), Vec::new(), Vec::new(), 4).unwrap();
        assert_eq!(snapshot.vertex_count(), 0);
        assert_eq!(snapshot.edge_count(), 0);
        assert!(snapshot.segments().is_empty());
        snapshot.check_invariants().unwrap();
    }

    #[test]
    fn singleton_graph_has_one_empty_csr_row() {
        let key = vertex(1);
        let snapshot = GraphSnapshot::build(header(), vec![key], Vec::new(), 8).unwrap();
        assert_eq!(snapshot.vertex_count(), 1);
        assert_eq!(snapshot.segments().len(), 1);
        assert_eq!(snapshot.segments()[0].row_offsets(), &[0, 0]);
        assert!(actual_row(&snapshot, key).is_empty());
    }

    #[test]
    fn edges_cross_segment_boundaries_using_global_ordinals() {
        let a = vertex(1);
        let b = vertex(2);
        let c = vertex(3);
        let d = vertex(4);
        let snapshot = GraphSnapshot::build(
            header(),
            vec![d, b, a, c],
            vec![edge(a, d, 10, 1, 0), edge(c, b, 11, 2, 1)],
            2,
        )
        .unwrap();

        assert_eq!(snapshot.segments().len(), 2);
        assert_eq!(snapshot.ordinal_of(a), Some(0));
        assert_eq!(snapshot.ordinal_of(d), Some(3));
        assert_eq!(actual_row(&snapshot, a)[0].1, d);
        assert_eq!(actual_row(&snapshot, c)[0].1, b);
    }

    #[test]
    fn layout_is_independent_of_input_permutation() {
        let vertices = vec![vertex(5), vertex(2), vertex(4), vertex(1), vertex(3)];
        let edges = vec![
            edge(vertex(1), vertex(5), 30, 2, 1),
            edge(vertex(1), vertex(3), 31, 1, 0),
            edge(vertex(5), vertex(2), 32, 1, 1),
            edge(vertex(4), vertex(1), 33, 3, 0),
        ];
        let first = GraphSnapshot::build(header(), vertices.clone(), edges.clone(), 2).unwrap();
        let second = GraphSnapshot::build(
            header(),
            vertices.into_iter().rev().collect(),
            edges.into_iter().rev().collect(),
            2,
        )
        .unwrap();

        assert_eq!(first.vertex_keys(), second.vertex_keys());
        assert_eq!(first.segments(), second.segments());
    }

    #[test]
    fn graph_is_directed_and_does_not_synthesize_reverse_edges() {
        let a = vertex(1);
        let b = vertex(2);
        let snapshot =
            GraphSnapshot::build(header(), vec![a, b], vec![edge(a, b, 40, 1, 0)], 1).unwrap();

        assert_eq!(actual_row(&snapshot, a).len(), 1);
        assert!(actual_row(&snapshot, b).is_empty());
    }

    #[test]
    fn parallel_edges_and_self_loops_preserve_distinct_edge_keys() {
        let a = vertex(1);
        let b = vertex(2);
        let snapshot = GraphSnapshot::build(
            header(),
            vec![a, b],
            vec![
                edge(a, b, 51, 2, 0),
                edge(a, b, 50, 2, 1),
                edge(a, a, 52, 1, 0),
            ],
            2,
        )
        .unwrap();
        let row = actual_row(&snapshot, a);

        assert_eq!(row.len(), 3);
        assert_eq!(row[0].0, edge_key(52));
        assert_eq!(row[1].0, edge_key(50));
        assert_eq!(row[2].0, edge_key(51));
        assert_eq!(row[1].1, b);
        assert_eq!(row[2].1, b);
    }

    #[test]
    fn duplicate_vertex_keys_are_rejected() {
        let key = vertex(1);
        let result = GraphSnapshot::build(header(), vec![key, key], Vec::new(), 1);
        assert_eq!(result.unwrap_err(), GraphError::DuplicateVertexKey(key));
    }

    #[test]
    fn duplicate_edge_keys_are_rejected_even_for_different_endpoints() {
        let a = vertex(1);
        let b = vertex(2);
        let c = vertex(3);
        let duplicate = edge_key(60);
        let result = GraphSnapshot::build(
            header(),
            vec![a, b, c],
            vec![
                edge(a, b, 60, 1, 0),
                EdgeInput::new(c, b, duplicate, RelationCode::new(2), StateCode::new(0)),
            ],
            2,
        );
        assert_eq!(result.unwrap_err(), GraphError::DuplicateEdgeKey(duplicate));
    }

    #[test]
    fn missing_source_and_destination_are_rejected() {
        let a = vertex(1);
        let b = vertex(2);
        assert_eq!(
            GraphSnapshot::build(header(), vec![a], vec![edge(b, a, 70, 1, 0)], 1).unwrap_err(),
            GraphError::MissingSource(b)
        );
        assert_eq!(
            GraphSnapshot::build(header(), vec![a], vec![edge(a, b, 71, 1, 0)], 1).unwrap_err(),
            GraphError::MissingDestination(b)
        );
    }

    #[test]
    fn zero_segment_capacity_is_rejected() {
        assert_eq!(
            GraphSnapshot::build(header(), vec![vertex(1)], Vec::new(), 0).unwrap_err(),
            GraphError::ZeroSegmentCapacity
        );
    }

    #[test]
    fn u32_ordinal_and_offset_boundaries_are_checked_without_large_allocations() {
        assert_eq!(checked_vertex_ordinal(u64::from(u32::MAX)), Ok(u32::MAX));
        assert_eq!(checked_segment_offset(u64::from(u32::MAX)), Ok(u32::MAX));
        assert_eq!(
            checked_vertex_ordinal(u64::from(u32::MAX) + 1),
            Err(GraphError::VertexOrdinalOverflow)
        );
        assert_eq!(
            checked_segment_offset(u64::from(u32::MAX) + 1),
            Err(GraphError::SegmentOffsetOverflow)
        );
    }

    #[test]
    fn deterministic_generated_graphs_match_independent_scalar_oracle() {
        for case in 0..64u64 {
            let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ case;
            let vertex_count = (next_random(&mut state) % 16 + 1) as usize;
            let vertices: Vec<VertexKey> = (0..vertex_count)
                .map(|value| vertex(value as u128 + 1))
                .collect();
            let edge_count = (next_random(&mut state) % (vertex_count as u64 * 4 + 1)) as usize;
            let mut edges = Vec::with_capacity(edge_count);
            for edge_index in 0..edge_count {
                let source = vertices[(next_random(&mut state) as usize) % vertex_count];
                let destination = vertices[(next_random(&mut state) as usize) % vertex_count];
                let relation = (next_random(&mut state) % 5) as u16;
                let edge_state = (next_random(&mut state) % 4) as u8;
                edges.push(edge(
                    source,
                    destination,
                    10_000 + case as u128 * 100 + edge_index as u128,
                    relation,
                    edge_state,
                ));
            }

            let oracle = scalar_oracle(&vertices, &edges);
            for capacity in [1usize, 2, 3, 5, 17] {
                let snapshot =
                    GraphSnapshot::build(header(), vertices.clone(), edges.clone(), capacity)
                        .unwrap();
                for source in &vertices {
                    assert_eq!(
                        actual_row(&snapshot, *source),
                        oracle[source],
                        "semantic parity failed for seed case={case}, capacity={capacity}"
                    );
                }

                let permuted = GraphSnapshot::build(
                    header(),
                    vertices.iter().copied().rev().collect(),
                    edges.iter().copied().rev().collect(),
                    capacity,
                )
                .unwrap();
                assert_eq!(
                    snapshot.vertex_keys(),
                    permuted.vertex_keys(),
                    "vertex order changed for seed case={case}, capacity={capacity}"
                );
                assert_eq!(
                    snapshot.segments(),
                    permuted.segments(),
                    "CSR layout changed for seed case={case}, capacity={capacity}"
                );
            }
        }
    }

    #[test]
    fn header_preserves_graph_kind_and_scope_boundary() {
        let snapshot = GraphSnapshot::build(header(), vec![vertex(1)], Vec::new(), 1).unwrap();

        assert_eq!(snapshot.header().graph_kind(), GraphKind::new(7));
        assert_eq!(
            snapshot.header().scope(),
            ScopeBoundary::new(ScopeKind::Project, stable_id(900))
        );
    }

    #[test]
    fn stable_key_lookup_round_trips_snapshot_local_ordinals() {
        let a = vertex(1);
        let b = vertex(2);
        let c = vertex(3);
        let snapshot = GraphSnapshot::build(header(), vec![c, a, b], Vec::new(), 2).unwrap();

        assert_eq!(snapshot.ordinal_of(a), Some(0));
        assert_eq!(snapshot.ordinal_of(b), Some(1));
        assert_eq!(snapshot.ordinal_of(c), Some(2));
        assert_eq!(snapshot.vertex_key(0), Some(&a));
        assert_eq!(snapshot.vertex_key(2), Some(&c));
        assert_eq!(snapshot.ordinal_of(vertex(99)), None);
        assert!(snapshot.vertex_key(3).is_none());
    }

    fn next_random(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        *state
    }
}
