//! Amai-owned Graph Core MVP R3 in-memory candidate.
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

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::num::NonZeroU64;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

static NEXT_GRAPH_NAMESPACE_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_JOURNAL_NODE_ID: AtomicU64 = AtomicU64::new(1);

fn next_journal_node_id() -> Result<NonZeroU64, GraphError> {
    let value = NEXT_JOURNAL_NODE_ID
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            current.checked_add(1)
        })
        .map_err(|_| GraphError::JournalIdentityExhausted)?;
    NonZeroU64::new(value).ok_or(GraphError::JournalIdentityExhausted)
}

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

opaque_identity!(HeadId);
opaque_identity!(StoreId);

macro_rules! monotonic_identity {
    ($name:ident) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        struct $name(NonZeroU64);

        impl $name {
            fn fresh() -> Result<Self, GraphError> {
                Ok(Self(next_journal_node_id()?))
            }

            fn same(&self, other: &Self) -> bool {
                self == other
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "([opaque])"))
            }
        }
    };
}

monotonic_identity!(BaseId);
monotonic_identity!(JournalLineageId);
monotonic_identity!(JournalBranchId);
monotonic_identity!(JournalPrefixId);
monotonic_identity!(ChunkId);
monotonic_identity!(CatalogId);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResourceVector {
    pub retained_bytes: u64,
    pub live_branches: u64,
    pub prefix_nodes: u64,
    pub active_builders: u64,
    pub live_bases: u64,
    pub replay_candidates: u64,
    pub sealed_chunks: u64,
}

impl ResourceVector {
    fn checked_add(self, rhs: Self) -> Option<Self> {
        Some(Self {
            retained_bytes: self.retained_bytes.checked_add(rhs.retained_bytes)?,
            live_branches: self.live_branches.checked_add(rhs.live_branches)?,
            prefix_nodes: self.prefix_nodes.checked_add(rhs.prefix_nodes)?,
            active_builders: self.active_builders.checked_add(rhs.active_builders)?,
            live_bases: self.live_bases.checked_add(rhs.live_bases)?,
            replay_candidates: self.replay_candidates.checked_add(rhs.replay_candidates)?,
            sealed_chunks: self.sealed_chunks.checked_add(rhs.sealed_chunks)?,
        })
    }

    fn checked_sub(self, rhs: Self) -> Option<Self> {
        Some(Self {
            retained_bytes: self.retained_bytes.checked_sub(rhs.retained_bytes)?,
            live_branches: self.live_branches.checked_sub(rhs.live_branches)?,
            prefix_nodes: self.prefix_nodes.checked_sub(rhs.prefix_nodes)?,
            active_builders: self.active_builders.checked_sub(rhs.active_builders)?,
            live_bases: self.live_bases.checked_sub(rhs.live_bases)?,
            replay_candidates: self.replay_candidates.checked_sub(rhs.replay_candidates)?,
            sealed_chunks: self.sealed_chunks.checked_sub(rhs.sealed_chunks)?,
        })
    }

    fn first_exceeded(self, limits: Self) -> Option<(&'static str, u64)> {
        [
            ("retained_bytes", self.retained_bytes, limits.retained_bytes),
            ("live_branches", self.live_branches, limits.live_branches),
            ("prefix_nodes", self.prefix_nodes, limits.prefix_nodes),
            (
                "active_builders",
                self.active_builders,
                limits.active_builders,
            ),
            ("live_bases", self.live_bases, limits.live_bases),
            (
                "replay_candidates",
                self.replay_candidates,
                limits.replay_candidates,
            ),
            ("sealed_chunks", self.sealed_chunks, limits.sealed_chunks),
        ]
        .into_iter()
        .find_map(|(name, actual, limit)| (actual > limit).then_some((name, limit)))
    }

    fn is_zero(self) -> bool {
        self == Self::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudgetRevision(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceSnapshot {
    pub budget_revision: Option<ResourceBudgetRevision>,
    pub used: ResourceVector,
    pub reserved: ResourceVector,
    pub available: Option<ResourceVector>,
}

struct ResourceGovernorState {
    budget_revision: Option<ResourceBudgetRevision>,
    limits: Option<ResourceVector>,
    used: ResourceVector,
    reserved: ResourceVector,
    reservations: BTreeMap<u64, ResourceVector>,
    allocations: BTreeMap<u64, ResourceVector>,
}

/// One process-wide atomic resource admission owner. `None` limits are not treated
/// as infinity: until a versioned budget is installed, admission is unavailable.
pub struct AmaiResourceGovernor {
    next_id: AtomicU64,
    state: Mutex<ResourceGovernorState>,
}

impl fmt::Debug for AmaiResourceGovernor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let snapshot = self.snapshot().ok();
        f.debug_struct("AmaiResourceGovernor")
            .field("snapshot", &snapshot)
            .finish()
    }
}

impl AmaiResourceGovernor {
    pub fn unconfigured() -> Arc<Self> {
        Arc::new(Self {
            next_id: AtomicU64::new(1),
            state: Mutex::new(ResourceGovernorState {
                budget_revision: None,
                limits: None,
                used: ResourceVector::default(),
                reserved: ResourceVector::default(),
                reservations: BTreeMap::new(),
                allocations: BTreeMap::new(),
            }),
        })
    }

    pub fn configure(
        &self,
        revision: ResourceBudgetRevision,
        limits: ResourceVector,
    ) -> Result<(), GraphError> {
        if revision.0 == 0 {
            return Err(GraphError::InvalidResourceBudgetRevision);
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        if state.limits.is_some()
            || !state.used.is_zero()
            || !state.reserved.is_zero()
            || !state.reservations.is_empty()
            || !state.allocations.is_empty()
        {
            return Err(GraphError::ResourceBudgetAlreadyConfigured);
        }
        state.limits = Some(limits);
        state.budget_revision = Some(revision);
        Ok(())
    }

    fn next_allocation_id(&self) -> Result<u64, GraphError> {
        self.next_id
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                current.checked_add(1)
            })
            .map_err(|_| GraphError::ResourceIdentityExhausted)
    }

    pub fn snapshot(&self) -> Result<ResourceSnapshot, GraphError> {
        let state = self
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        let available = state.limits.and_then(|limits| {
            state
                .used
                .checked_add(state.reserved)
                .and_then(|committed| limits.checked_sub(committed))
        });
        Ok(ResourceSnapshot {
            budget_revision: state.budget_revision,
            used: state.used,
            reserved: state.reserved,
            available,
        })
    }

    pub fn try_reserve(
        self: &Arc<Self>,
        request: ResourceVector,
    ) -> Result<ResourceReservation, GraphError> {
        if request.is_zero() {
            return Err(GraphError::InvalidResourceReservation);
        }
        let id = self.next_allocation_id()?;
        let mut state = self
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        let limits = state
            .limits
            .ok_or(GraphError::ResourceGovernorUnavailable)?;
        let projected = state
            .used
            .checked_add(state.reserved)
            .and_then(|current| current.checked_add(request))
            .ok_or(GraphError::GenerationOverflow)?;
        if let Some((resource, limit)) = projected.first_exceeded(limits) {
            return Err(GraphError::ResourceBudgetExceeded { resource, limit });
        }
        state.reserved = state
            .reserved
            .checked_add(request)
            .ok_or(GraphError::GenerationOverflow)?;
        state.reservations.insert(id, request);
        Ok(ResourceReservation {
            governor: Arc::clone(self),
            id,
            request,
            active: true,
        })
    }
}

static PROCESS_AMAI_RESOURCE_GOVERNOR: OnceLock<Arc<AmaiResourceGovernor>> = OnceLock::new();

/// Install the one process-wide Amai governor before any Graph Core allocation.
/// Production capacities must come from the versioned ResourceBudgetRevision;
/// no numeric host-specific defaults are invented here.
pub fn install_process_resource_governor(
    revision: ResourceBudgetRevision,
    limits: ResourceVector,
) -> Result<Arc<AmaiResourceGovernor>, GraphError> {
    let governor = AmaiResourceGovernor::unconfigured();
    governor.configure(revision, limits)?;
    PROCESS_AMAI_RESOURCE_GOVERNOR
        .set(Arc::clone(&governor))
        .map_err(|_| GraphError::ResourceBudgetAlreadyConfigured)?;
    Ok(governor)
}

fn process_resource_governor() -> Result<Arc<AmaiResourceGovernor>, GraphError> {
    #[cfg(test)]
    {
        static TEST_GOVERNOR: OnceLock<Arc<AmaiResourceGovernor>> = OnceLock::new();
        return Ok(Arc::clone(TEST_GOVERNOR.get_or_init(|| {
            let governor = AmaiResourceGovernor::unconfigured();
            governor
                .configure(
                    ResourceBudgetRevision(1),
                    ResourceVector {
                        retained_bytes: 1 << 40,
                        live_branches: 1 << 20,
                        prefix_nodes: 1 << 24,
                        active_builders: 1 << 16,
                        live_bases: 1 << 16,
                        replay_candidates: 1 << 12,
                        sealed_chunks: 1 << 20,
                    },
                )
                .expect("test-only resource budget configures");
            governor
        })));
    }
    #[cfg(not(test))]
    {
        PROCESS_AMAI_RESOURCE_GOVERNOR
            .get()
            .cloned()
            .ok_or(GraphError::ResourceGovernorUnavailable)
    }
}

pub struct ResourceReservation {
    governor: Arc<AmaiResourceGovernor>,
    id: u64,
    request: ResourceVector,
    active: bool,
}

impl ResourceReservation {
    pub fn commit(mut self) -> Result<ResourceLease, GraphError> {
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        let request = state
            .reservations
            .remove(&self.id)
            .ok_or(GraphError::ResourceReservationLost)?;
        state.reserved = state
            .reserved
            .checked_sub(request)
            .ok_or(GraphError::ResourceReservationLost)?;
        state.used = state
            .used
            .checked_add(request)
            .ok_or(GraphError::GenerationOverflow)?;
        state.allocations.insert(self.id, request);
        self.active = false;
        Ok(ResourceLease {
            governor: Arc::clone(&self.governor),
            id: self.id,
            active: true,
        })
    }
}

impl Drop for ResourceReservation {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        if let Ok(mut state) = self.governor.state.lock() {
            if let Some(request) = state.reservations.remove(&self.id) {
                state.reserved = state.reserved.checked_sub(request).unwrap_or_default();
            }
        }
        self.active = false;
    }
}

pub struct ResourceLease {
    governor: Arc<AmaiResourceGovernor>,
    id: u64,
    active: bool,
}

impl fmt::Debug for ResourceLease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResourceLease")
            .field("active", &self.active)
            .finish()
    }
}

impl ResourceLease {
    pub fn grow(&mut self, additional: ResourceVector) -> Result<(), GraphError> {
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        let current = *state
            .allocations
            .get(&self.id)
            .ok_or(GraphError::ResourceReservationLost)?;
        let projected = state
            .used
            .checked_add(state.reserved)
            .and_then(|value| value.checked_add(additional))
            .ok_or(GraphError::GenerationOverflow)?;
        let limits = state
            .limits
            .ok_or(GraphError::ResourceGovernorUnavailable)?;
        if let Some((resource, limit)) = projected.first_exceeded(limits) {
            return Err(GraphError::ResourceBudgetExceeded { resource, limit });
        }
        state.allocations.insert(
            self.id,
            current
                .checked_add(additional)
                .ok_or(GraphError::GenerationOverflow)?,
        );
        state.used = state
            .used
            .checked_add(additional)
            .ok_or(GraphError::GenerationOverflow)?;
        Ok(())
    }

    pub fn shrink(&mut self, amount: ResourceVector) -> Result<(), GraphError> {
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        let current = *state
            .allocations
            .get(&self.id)
            .ok_or(GraphError::ResourceReservationLost)?;
        let next = current
            .checked_sub(amount)
            .ok_or(GraphError::ResourceReservationLost)?;
        state.allocations.insert(self.id, next);
        state.used = state
            .used
            .checked_sub(amount)
            .ok_or(GraphError::ResourceReservationLost)?;
        Ok(())
    }

    /// Transfer an already charged unique allocation subset to a new owner without
    /// changing aggregate usage. This is used when a private tail becomes a shared chunk.
    pub fn split_off(&mut self, amount: ResourceVector) -> Result<ResourceLease, GraphError> {
        let new_id = self.governor.next_allocation_id()?;
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        let current = *state
            .allocations
            .get(&self.id)
            .ok_or(GraphError::ResourceReservationLost)?;
        let remainder = current
            .checked_sub(amount)
            .ok_or(GraphError::ResourceReservationLost)?;
        state.allocations.insert(self.id, remainder);
        state.allocations.insert(new_id, amount);
        Ok(ResourceLease {
            governor: Arc::clone(&self.governor),
            id: new_id,
            active: true,
        })
    }
}

impl Drop for ResourceLease {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        if let Ok(mut state) = self.governor.state.lock() {
            if let Some(allocation) = state.allocations.remove(&self.id) {
                state.used = state.used.checked_sub(allocation).unwrap_or_default();
            }
        }
        self.active = false;
    }
}

/// Compact base-local CSR edge reference. Its numeric ordinal is meaningful only
/// together with the BaseId-scoped handle returned by SegmentedCsr.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalEdgeId(u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct CatalogEntryId(u32);

/// Public boundary handle binds a compact local ordinal to the exact base/catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseScopedLocalEdgeId {
    base_id: BaseId,
    catalog_id: CatalogId,
    local_edge_id: LocalEdgeId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgeCatalogLifecycle {
    Live,
    Retired,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EdgeCatalogEntry {
    key: EdgeKey,
    source: Option<VertexKey>,
    lifecycle: EdgeCatalogLifecycle,
}

/// One canonical EdgeKey owner for a base lineage. CSR arrays never duplicate
/// full EdgeKey payloads; they carry LocalEdgeId values resolved through this catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EdgeIdentityCatalog {
    id: CatalogId,
    namespace: GraphNamespaceId,
    entries: Vec<EdgeCatalogEntry>,
}

impl EdgeIdentityCatalog {
    fn entry_id(&self, key: EdgeKey) -> Option<CatalogEntryId> {
        if !key.belongs_to(self.namespace) {
            return None;
        }
        self.entries
            .binary_search_by_key(&key, |entry| entry.key)
            .ok()
            .and_then(|index| u32::try_from(index).ok())
            .map(CatalogEntryId)
    }

    fn entry(&self, id: CatalogEntryId) -> Option<&EdgeCatalogEntry> {
        self.entries.get(id.0 as usize)
    }
}

/// A content digest for one exact process-local prefix. It verifies the canonical
/// operation chain inside this process; it is not a signature, ACL or durable root.
#[derive(Clone, Copy, PartialEq, Eq)]
struct PrefixDigest([u8; 32]);

impl fmt::Debug for PrefixDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrefixDigest([redacted])")
    }
}

/// Canonical digest of one exact immutable CSR base snapshot. This is an
/// in-process consistency commitment, not an authenticated or durable root.
#[derive(Clone, Copy, PartialEq, Eq)]
struct BaseSnapshotDigest([u8; 32]);

impl fmt::Debug for BaseSnapshotDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BaseSnapshotDigest([redacted])")
    }
}

/// Immutable branch ancestry. A fork names the exact parent prefix, not merely
/// the same base, lineage or numeric sequence.
#[derive(Debug, Clone)]
struct JournalBranch {
    id: JournalBranchId,
    parent: Option<Arc<JournalBranch>>,
    /// One unique allocation ticket; Arc clones share this ticket with the node.
    _allocation_lease: Arc<ResourceLease>,
    depth: usize,
    fork_parent_prefix_id: Option<JournalPrefixId>,
    fork_parent_prefix_digest: Option<PrefixDigest>,
    fork_sequence: u64,
}

impl JournalBranch {
    fn root() -> Result<Arc<Self>, GraphError> {
        let governor = process_resource_governor()?;
        let allocation_lease = Arc::new(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: std::mem::size_of::<JournalBranch>() as u64,
                    live_branches: 1,
                    ..ResourceVector::default()
                })?
                .commit()?,
        );
        Ok(Arc::new(Self {
            id: JournalBranchId::fresh()?,
            parent: None,
            _allocation_lease: allocation_lease,
            depth: 1,
            fork_parent_prefix_id: None,
            fork_parent_prefix_digest: None,
            fork_sequence: 0,
        }))
    }

    fn fork(
        parent: Arc<Self>,
        prefix_id: JournalPrefixId,
        prefix_digest: PrefixDigest,
        sequence: u64,
    ) -> Result<Arc<Self>, GraphError> {
        let depth = parent
            .depth
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        if depth > DELTA_MAX_BRANCH_DEPTH {
            return Err(GraphError::DeltaBranchChainFull {
                max_branches: DELTA_MAX_BRANCH_DEPTH,
            });
        }
        let governor = process_resource_governor()?;
        let allocation_lease = Arc::new(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: std::mem::size_of::<JournalBranch>() as u64,
                    live_branches: 1,
                    ..ResourceVector::default()
                })?
                .commit()?,
        );
        Ok(Arc::new(Self {
            id: JournalBranchId::fresh()?,
            parent: Some(parent),
            _allocation_lease: allocation_lease,
            depth,
            fork_parent_prefix_id: Some(prefix_id),
            fork_parent_prefix_digest: Some(prefix_digest),
            fork_sequence: sequence,
        }))
    }
}

impl PartialEq for JournalBranch {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.parent.as_ref().map(|branch| branch.id)
                == other.parent.as_ref().map(|branch| branch.id)
            && self.depth == other.depth
            && self.fork_parent_prefix_id == other.fork_parent_prefix_id
            && self.fork_parent_prefix_digest == other.fork_parent_prefix_digest
            && self.fork_sequence == other.fork_sequence
    }
}

impl Eq for JournalBranch {}

/// Process-local identity for one stable logical key space. It is not a secret or
/// authorization credential, tenant ID, ACL, currentness proof or durable graph identifier.
/// Source-read/data-use/retention/result-read authorization must be checked independently
/// by the owning service at every read/import/export/disclosure boundary.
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
/// GraphNamespaceId is a process-local key domain, NOT a tenant identity, ACL or permission.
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

/// Delta-tail operation and logical retained-metadata byte limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeltaBudget {
    /// Maximum number of ordered delta operations retained in one generation.
    pub max_operations: usize,
    /// Maximum estimated logical bytes held by records, indexes, tombstones, sealed
    /// chunk headers and branch-DAG nodes. Arc allocator headers, allocator rounding,
    /// spare capacity and fragmentation are excluded and must be measured separately.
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
    /// Process-local journal branch/prefix identity counter is exhausted; identities are never reused.
    JournalIdentityExhausted,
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
    /// Journal branch ancestry is missing, reordered or does not anchor at the exact parent prefix.
    ReplayBranchMismatch,
    /// A sealed chunk's parent/result prefix identity does not match the contiguous chain.
    ReplayPrefixMismatch,
    /// A canonical prefix digest differs from the recomputed operation chain.
    ReplayPrefixDigestMismatch,
    /// The delta index does not point to the expected journal Add record.
    CorruptDeltaIndex,
    /// Resource admission is not configured for this process.
    ResourceGovernorUnavailable,
    /// The resource governor mutex was poisoned; admission fails closed.
    ResourceGovernorPoisoned,
    /// A resource reservation or allocation ticket is missing or inconsistent.
    ResourceReservationLost,
    /// The configured resource budget has already been installed or used.
    ResourceBudgetAlreadyConfigured,
    /// Resource budget revisions must be nonzero.
    InvalidResourceBudgetRevision,
    /// Empty resource reservations are rejected.
    InvalidResourceReservation,
    /// Process-local allocation identity space is exhausted.
    ResourceIdentityExhausted,
    /// One resource dimension would exceed its installed hard limit.
    ResourceBudgetExceeded { resource: &'static str, limit: u64 },
    /// A base-local edge handle belongs to another BaseId/CatalogId or is stale.
    StaleLocalEdgeId,
    /// The canonical edge catalog or its base-local mapping is internally inconsistent.
    CorruptEdgeCatalog,
    /// A sealed journal chunk cannot be empty.
    EmptyDeltaChunk,
    /// The active immutable chunk chain reached its bound; compact before appending.
    DeltaChunkChainFull { max_chunks: usize },
    /// Immutable branch ancestry reached its configured process-local bound.
    DeltaBranchChainFull { max_branches: usize },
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
            Self::JournalIdentityExhausted => {
                f.write_str("process-local journal identity space is exhausted")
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
            Self::ReplayBranchMismatch => {
                f.write_str("delta journal branch is not anchored to the exact parent prefix")
            }
            Self::ReplayPrefixMismatch => {
                f.write_str("delta journal prefix identity is not contiguous")
            }
            Self::ReplayPrefixDigestMismatch => {
                f.write_str("delta journal prefix digest does not match its canonical operations")
            }
            Self::StaleLocalEdgeId => {
                f.write_str("local edge ID does not belong to this exact base/catalog")
            }
            Self::CorruptEdgeCatalog => {
                f.write_str("edge identity catalog or base-local mapping is inconsistent")
            }
            Self::CorruptDeltaIndex => f.write_str("delta index does not match its journal record"),
            Self::ResourceGovernorUnavailable => f.write_str("process-wide Amai resource governor is unconfigured"),
            Self::ResourceGovernorPoisoned => f.write_str("process-wide Amai resource governor is unavailable after lock poisoning"),
            Self::ResourceReservationLost => f.write_str("resource reservation/allocation ticket is missing or inconsistent"),
            Self::ResourceBudgetAlreadyConfigured => f.write_str("resource governor budget is already configured or in use"),
            Self::InvalidResourceBudgetRevision => f.write_str("resource budget revision must be nonzero"),
            Self::InvalidResourceReservation => f.write_str("resource reservation must reserve at least one resource dimension"),
            Self::ResourceIdentityExhausted => f.write_str("process-local resource allocation identity space is exhausted"),
            Self::ResourceBudgetExceeded { resource, limit } => write!(f, "resource budget exceeded for {resource} (limit {limit})"),
            Self::EmptyDeltaChunk => f.write_str("an empty delta chunk cannot be sealed"),
            Self::DeltaChunkChainFull { max_chunks } => {
                write!(f, "delta chunk chain reached the configured bound {max_chunks}; compact first")
            }
            Self::DeltaBranchChainFull { max_branches } => {
                write!(f, "delta branch chain reached the configured bound {max_branches}; compact first")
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
/// Segments are deterministically derived from the canonical base snapshot fields.
#[derive(Clone, PartialEq, Eq)]
struct CsrSegment {
    first_vertex: u32,
    vertex_count: u32,
    offsets: Vec<u32>,
    target_ordinals: Vec<u32>,
    edge_ids: Vec<LocalEdgeId>,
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
pub struct SegmentedCsr {
    /// Shared process-wide allocator/admission owner for every Graph Core store.
    resource_governor: Arc<AmaiResourceGovernor>,
    /// Unique base allocation; shared by Arc pins and released only with the base.
    _allocation_lease: Arc<ResourceLease>,
    base_generation: u64,
    segment_vertex_limit: u32,
    /// Opaque identity for one logical graph/key namespace (process-local MVP).
    graph_namespace_id: GraphNamespaceId,
    /// Shared namespace owner token; GraphStore claims it exactly once.
    namespace_authority: Arc<NamespaceAuthority>,
    /// Opaque identity for this exact immutable CSR base object.
    base_identity: BaseId,
    /// Canonical logical/physical snapshot commitment bound into every journal root.
    base_snapshot_digest: BaseSnapshotDigest,
    vertex_keys: Vec<VertexKey>,
    vertex_ordinals: BTreeMap<VertexKey, u32>,
    /// One canonical owner for all live/retired EdgeKey payloads in this base.
    edge_catalog: Arc<EdgeIdentityCatalog>,
    /// Base-local CSR ordinal -> canonical catalog entry. Invalid after BaseId changes.
    local_to_catalog: Vec<CatalogEntryId>,
    /// Reverse catalog entry -> base-local ordinal; retired entries contain None.
    catalog_to_local: Vec<Option<LocalEdgeId>>,
    segments: Vec<CsrSegment>,
}

impl PartialEq for SegmentedCsr {
    fn eq(&self, other: &Self) -> bool {
        self.base_generation == other.base_generation
            && self.segment_vertex_limit == other.segment_vertex_limit
            && self.graph_namespace_id == other.graph_namespace_id
            && self.base_identity == other.base_identity
            && self.base_snapshot_digest == other.base_snapshot_digest
            && self.vertex_keys == other.vertex_keys
            && self.vertex_ordinals == other.vertex_ordinals
            && self.edge_catalog == other.edge_catalog
            && self.local_to_catalog == other.local_to_catalog
            && self.catalog_to_local == other.catalog_to_local
            && self.segments == other.segments
    }
}

impl Eq for SegmentedCsr {}

/// Logical retained and peak scratch envelope for one immutable CSR build.
/// The estimate covers typed payloads, indexes and array capacities; allocator
/// metadata/fragmentation and process RSS remain separate measurements, not inferred.
fn estimate_csr_base_bytes(
    vertex_count: usize,
    edge_count: usize,
    catalog_count: usize,
    segment_vertex_limit: usize,
) -> Result<(u64, u64), GraphError> {
    let segments = if vertex_count == 0 {
        0
    } else {
        vertex_count / segment_vertex_limit + usize::from(vertex_count % segment_vertex_limit != 0)
    };
    let bytes = |count: usize, width: usize| -> Result<u64, GraphError> {
        let count = u64::try_from(count).map_err(|_| GraphError::GenerationOverflow)?;
        let width = u64::try_from(width).map_err(|_| GraphError::GenerationOverflow)?;
        count
            .checked_mul(width)
            .ok_or(GraphError::GenerationOverflow)
    };
    let retained = [
        u64::try_from(std::mem::size_of::<SegmentedCsr>())
            .map_err(|_| GraphError::GenerationOverflow)?,
        bytes(
            vertex_count,
            std::mem::size_of::<VertexKey>()
                + std::mem::size_of::<(VertexKey, u32)>()
                + std::mem::size_of::<u32>(),
        )?,
        bytes(catalog_count, std::mem::size_of::<EdgeCatalogEntry>())?,
        bytes(
            edge_count,
            std::mem::size_of::<LocalEdgeId>()
                + std::mem::size_of::<CatalogEntryId>()
                + std::mem::size_of::<Option<LocalEdgeId>>()
                + std::mem::size_of::<u32>()
                + std::mem::size_of::<u16>()
                + std::mem::size_of::<[u8; 32]>(),
        )?,
        bytes(segments, std::mem::size_of::<CsrSegment>())?,
    ]
    .into_iter()
    .try_fold(0_u64, |sum, width| {
        sum.checked_add(width).ok_or(GraphError::GenerationOverflow)
    })?;
    let scratch = [
        bytes(edge_count, std::mem::size_of::<(u32, EdgeRecord)>())?,
        bytes(catalog_count, std::mem::size_of::<EdgeCatalogEntry>())?,
        bytes(catalog_count, std::mem::size_of::<(EdgeKey, VertexKey)>())?,
        bytes(vertex_count, std::mem::size_of::<(VertexKey, u32)>())?,
    ]
    .into_iter()
    .try_fold(0_u64, |sum, value| {
        sum.checked_add(value).ok_or(GraphError::GenerationOverflow)
    })?;
    Ok((retained, scratch))
}

impl fmt::Debug for SegmentedCsr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SegmentedCsr")
            .field("base_generation", &self.base_generation)
            .field("segment_vertex_limit", &self.segment_vertex_limit)
            .field("vertex_count", &self.vertex_keys.len())
            .field("edge_count", &self.local_to_catalog.len())
            .field("catalog_entry_count", &self.edge_catalog.entries.len())
            .field(
                "retired_key_count",
                &self
                    .edge_catalog
                    .entries
                    .iter()
                    .filter(|entry| entry.lifecycle == EdgeCatalogLifecycle::Retired)
                    .count(),
            )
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
            key: self.base.resolve_local_edge_id_unchecked(
                *self
                    .segment
                    .edge_ids
                    .get(slot)
                    .ok_or(GraphError::SegmentOffsetOverflow)?,
            )?,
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
        let key = self.base.resolve_local_edge_id_unchecked(
            *self
                .segment
                .edge_ids
                .get(slot)
                .ok_or(GraphError::SegmentOffsetOverflow)?,
        )?;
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
            graph
                .edges
                .values()
                .map(|edge| (edge.key, edge.source))
                .collect(),
            graph.graph_namespace_id,
        )
    }

    fn from_scalar_graph_with_history(
        base_generation: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
        mut ever_edge_keys: BTreeSet<EdgeKey>,
        mut ever_edge_sources: BTreeMap<EdgeKey, VertexKey>,
        graph_namespace_id: GraphNamespaceId,
    ) -> Result<Self, GraphError> {
        if segment_vertex_limit == 0 {
            return Err(GraphError::InvalidSegmentVertexLimit);
        }
        let governor = process_resource_governor()?;
        let catalog_upper_bound = ever_edge_keys
            .len()
            .checked_add(graph.edges.len())
            .ok_or(GraphError::GenerationOverflow)?;
        let (retained_bytes, scratch_bytes) = estimate_csr_base_bytes(
            graph.vertices.len(),
            graph.edges.len(),
            catalog_upper_bound,
            segment_vertex_limit,
        )?;
        let reservation_bytes = retained_bytes
            .checked_add(scratch_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        let mut allocation_lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: reservation_bytes,
                live_bases: 1,
                ..ResourceVector::default()
            })?
            .commit()?;
        ever_edge_keys.extend(graph.edges.keys().copied());
        ever_edge_sources.extend(graph.edges.values().map(|edge| (edge.key, edge.source)));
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
        if u32::try_from(ever_edge_keys.len()).is_err() {
            return Err(GraphError::OrdinalSpaceExceeded);
        }
        let catalog_entries = ever_edge_keys
            .iter()
            .copied()
            .map(|key| {
                let live_source = graph.edges.get(&key).map(|edge| edge.source);
                let source = live_source.or_else(|| ever_edge_sources.get(&key).copied());
                EdgeCatalogEntry {
                    key,
                    source,
                    lifecycle: if live_source.is_some() {
                        EdgeCatalogLifecycle::Live
                    } else {
                        EdgeCatalogLifecycle::Retired
                    },
                }
            })
            .collect::<Vec<_>>();
        let base_snapshot_digest = canonical_base_snapshot_digest(
            base_generation,
            segment_vertex_limit,
            graph_namespace_id,
            &vertex_keys,
            &ordered_edges,
            &catalog_entries,
        )?;
        let edge_catalog = Arc::new(EdgeIdentityCatalog {
            id: CatalogId::fresh()?,
            namespace: graph_namespace_id,
            entries: catalog_entries,
        });
        let mut local_to_catalog = Vec::new();
        local_to_catalog
            .try_reserve_exact(ordered_edges.len())
            .map_err(|_| GraphError::AllocationFailed)?;
        let mut catalog_to_local = Vec::new();
        catalog_to_local
            .try_reserve_exact(edge_catalog.entries.len())
            .map_err(|_| GraphError::AllocationFailed)?;
        catalog_to_local.resize(edge_catalog.entries.len(), None);

        let mut segments = Vec::new();
        let mut edge_cursor = 0_usize;
        let mut first_vertex = 0_u32;

        while first_vertex < vertex_count {
            let remaining = vertex_count - first_vertex;
            let current_vertex_count = remaining.min(segment_vertex_limit);
            let end_vertex = first_vertex + current_vertex_count;

            let mut offsets = Vec::with_capacity(current_vertex_count as usize + 1);
            let mut target_ordinals = Vec::new();
            let mut edge_ids = Vec::new();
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
                    let catalog_entry_id = edge_catalog
                        .entry_id(edge.key)
                        .ok_or(GraphError::CorruptEdgeCatalog)?;
                    let local_ordinal = u32::try_from(local_to_catalog.len())
                        .map_err(|_| GraphError::OrdinalSpaceExceeded)?;
                    local_to_catalog.push(catalog_entry_id);
                    let local_edge_id = LocalEdgeId(local_ordinal);
                    catalog_to_local[catalog_entry_id.0 as usize] = Some(local_edge_id);
                    edge_ids.push(local_edge_id);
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
                edge_ids,
                relation_codes,
                provenance_digests,
            });
            first_vertex = end_vertex;
        }

        if edge_cursor != ordered_edges.len() {
            return Err(GraphError::OrdinalSpaceExceeded);
        }

        allocation_lease.shrink(ResourceVector {
            retained_bytes: scratch_bytes,
            ..ResourceVector::default()
        })?;
        Ok(Self {
            resource_governor: governor,
            _allocation_lease: Arc::new(allocation_lease),
            base_generation,
            segment_vertex_limit,
            graph_namespace_id,
            namespace_authority: Arc::clone(&graph.namespace_authority),
            base_identity: BaseId::fresh()?,
            base_snapshot_digest,
            vertex_keys,
            vertex_ordinals,
            edge_catalog,
            local_to_catalog,
            catalog_to_local,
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
        self.local_to_catalog.len()
    }

    /// Opaque identity of this exact base; LocalEdgeIds must be resolved against it.
    pub fn base_id(&self) -> BaseId {
        self.base_identity
    }

    /// Convert a public EdgeKey to a base/catalog-scoped compact CSR reference.
    pub fn local_edge_id_for_key(&self, key: EdgeKey) -> Result<BaseScopedLocalEdgeId, GraphError> {
        if !key.belongs_to(self.graph_namespace_id) {
            return Err(GraphError::ForeignGraphNamespace);
        }
        let entry_id = self
            .edge_catalog
            .entry_id(key)
            .ok_or(GraphError::EdgeNotPresent(key))?;
        let entry = self
            .edge_catalog
            .entry(entry_id)
            .ok_or(GraphError::CorruptEdgeCatalog)?;
        if entry.lifecycle != EdgeCatalogLifecycle::Live {
            return Err(GraphError::EdgeNotPresent(key));
        }
        if entry.source.is_none() {
            return Err(GraphError::CorruptEdgeCatalog);
        }
        let local_edge_id = self
            .catalog_to_local
            .get(entry_id.0 as usize)
            .copied()
            .flatten()
            .ok_or(GraphError::CorruptEdgeCatalog)?;
        Ok(BaseScopedLocalEdgeId {
            base_id: self.base_identity,
            catalog_id: self.edge_catalog.id,
            local_edge_id,
        })
    }

    /// Resolve a compact handle only against the exact BaseId and CatalogId that issued it.
    pub fn resolve_local_edge_id(
        &self,
        handle: BaseScopedLocalEdgeId,
    ) -> Result<EdgeKey, GraphError> {
        if handle.base_id != self.base_identity || handle.catalog_id != self.edge_catalog.id {
            return Err(GraphError::StaleLocalEdgeId);
        }
        self.resolve_local_edge_id_with_mapping(
            handle.local_edge_id,
            &self.local_to_catalog,
            &self.catalog_to_local,
        )
    }

    fn resolve_local_edge_id_with_mapping(
        &self,
        local_edge_id: LocalEdgeId,
        local_to_catalog: &[CatalogEntryId],
        catalog_to_local: &[Option<LocalEdgeId>],
    ) -> Result<EdgeKey, GraphError> {
        let catalog_entry_id = *local_to_catalog
            .get(local_edge_id.0 as usize)
            .ok_or(GraphError::StaleLocalEdgeId)?;
        if catalog_to_local
            .get(catalog_entry_id.0 as usize)
            .copied()
            .flatten()
            != Some(local_edge_id)
        {
            return Err(GraphError::CorruptEdgeCatalog);
        }
        let entry = self
            .edge_catalog
            .entry(catalog_entry_id)
            .ok_or(GraphError::CorruptEdgeCatalog)?;
        if entry.lifecycle != EdgeCatalogLifecycle::Live || entry.source.is_none() {
            return Err(GraphError::CorruptEdgeCatalog);
        }
        Ok(entry.key)
    }

    fn resolve_local_edge_id_unchecked(
        &self,
        local_edge_id: LocalEdgeId,
    ) -> Result<EdgeKey, GraphError> {
        self.resolve_local_edge_id_with_mapping(
            local_edge_id,
            &self.local_to_catalog,
            &self.catalog_to_local,
        )
    }

    fn edge_was_ever_used(&self, key: EdgeKey) -> bool {
        self.edge_catalog.entry_id(key).is_some()
    }

    fn base_edge_source(&self, key: EdgeKey) -> Option<VertexKey> {
        let entry = self.edge_catalog.entry(self.edge_catalog.entry_id(key)?)?;
        (entry.lifecycle == EdgeCatalogLifecycle::Live)
            .then_some(entry.source)
            .flatten()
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
        self.base_edge_source(key).is_some()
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
                key: self.resolve_local_edge_id_unchecked(
                    *segment
                        .edge_ids
                        .get(slot)
                        .ok_or(GraphError::SegmentOffsetOverflow)?,
                )?,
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
                        key: self.resolve_local_edge_id_unchecked(segment.edge_ids[slot])?,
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

/// Canonical digest codec v2: each field is encoded as (u16 tag, u64 byte length,
/// payload), all integers little-endian. Collections carry an explicit count and
/// ordered elements. No native-memory layout, Debug output or map iteration order
/// outside the canonical BTree/CSR order is hashed.
const GRAPH_DIGEST_SCHEMA_VERSION: u16 = 3;

fn hash_tagged_field(hasher: &mut Sha256, tag: u16, bytes: &[u8]) {
    hasher.update(tag.to_be_bytes());
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

fn hash_u16_field(hasher: &mut Sha256, tag: u16, value: u16) {
    hash_tagged_field(hasher, tag, &value.to_le_bytes());
}

fn hash_u32_field(hasher: &mut Sha256, tag: u16, value: u32) {
    hash_tagged_field(hasher, tag, &value.to_le_bytes());
}

fn hash_u64_field(hasher: &mut Sha256, tag: u16, value: u64) {
    hash_tagged_field(hasher, tag, &value.to_le_bytes());
}

fn hash_u128_field(hasher: &mut Sha256, tag: u16, value: u128) {
    hash_tagged_field(hasher, tag, &value.to_le_bytes());
}

fn prefix_root_digest(
    namespace: GraphNamespaceId,
    base_identity: &BaseId,
    root_prefix_id: &JournalPrefixId,
    base_snapshot_digest: BaseSnapshotDigest,
    base_generation: u64,
    lineage: &JournalLineageId,
    branch: &JournalBranchId,
) -> PrefixDigest {
    let mut hasher = Sha256::new();
    hasher.update(b"AMAI-GRAPH-CORE-PREFIX-ROOT-v3\0");
    hash_u16_field(&mut hasher, 0, GRAPH_DIGEST_SCHEMA_VERSION);
    hash_u64_field(&mut hasher, 1, namespace.0.get());
    hash_u64_field(&mut hasher, 2, base_identity.0.get());
    hash_u64_field(&mut hasher, 3, root_prefix_id.0.get());
    hash_tagged_field(&mut hasher, 4, &base_snapshot_digest.0);
    hash_u64_field(&mut hasher, 5, base_generation);
    hash_u64_field(&mut hasher, 6, lineage.0.get());
    hash_u64_field(&mut hasher, 7, branch.0.get());
    PrefixDigest(hasher.finalize().into())
}

fn prefix_next_digest(
    parent_digest: PrefixDigest,
    parent_prefix_id: &JournalPrefixId,
    namespace: GraphNamespaceId,
    base_identity: &BaseId,
    base_snapshot_digest: BaseSnapshotDigest,
    lineage: &JournalLineageId,
    branch: &JournalBranchId,
    sequence: u64,
    source: VertexKey,
    mutation: &DeltaMutation,
) -> PrefixDigest {
    let mut hasher = Sha256::new();
    hasher.update(b"AMAI-GRAPH-CORE-PREFIX-ENTRY-v3\0");
    hash_u16_field(&mut hasher, 0, GRAPH_DIGEST_SCHEMA_VERSION);
    hash_tagged_field(&mut hasher, 1, &parent_digest.0);
    hash_u64_field(&mut hasher, 2, parent_prefix_id.0.get());
    hash_u64_field(&mut hasher, 3, namespace.0.get());
    hash_u64_field(&mut hasher, 4, base_identity.0.get());
    hash_tagged_field(&mut hasher, 5, &base_snapshot_digest.0);
    hash_u64_field(&mut hasher, 6, lineage.0.get());
    hash_u64_field(&mut hasher, 7, branch.0.get());
    hash_u64_field(&mut hasher, 8, sequence);
    hash_u128_field(&mut hasher, 9, source.value);
    match mutation {
        DeltaMutation::Add(edge) => {
            hash_u16_field(&mut hasher, 10, 1);
            hash_u128_field(&mut hasher, 11, edge.key.value);
            hash_u128_field(&mut hasher, 12, edge.source.value);
            hash_u128_field(&mut hasher, 13, edge.target.value);
            hash_u16_field(&mut hasher, 14, edge.relation_code);
            hash_tagged_field(&mut hasher, 15, &edge.provenance_digest);
        }
        DeltaMutation::Remove(key) => {
            hash_u16_field(&mut hasher, 10, 2);
            hash_u128_field(&mut hasher, 16, key.value);
        }
    }
    PrefixDigest(hasher.finalize().into())
}

/// BaseSnapshotDigest v3 covers the complete current semantic state of ScalarGraph/SegmentedCsr:
/// namespace, base generation/layout, ordered vertex identity set, every ordered edge's
/// key/source/target/relation/provenance, and the complete ever-used EdgeKey history.
/// `vertex_ordinals`, `base_edge_keys`, `edge_sources`, offsets, segment boundaries and
/// CSR hot/cold arrays are derived from those fields by the deterministic constructor;
/// they are not independent semantic authorities. Adding a semantic field to either
/// source struct requires adding it here and extending the field-inventory tests. The
/// digest is process-local integrity metadata, never tenant authorization or durable proof.
fn canonical_base_snapshot_digest(
    base_generation: u64,
    segment_vertex_limit: u32,
    namespace: GraphNamespaceId,
    vertices: &[VertexKey],
    ordered_edges: &[(u32, EdgeRecord)],
    catalog_entries: &[EdgeCatalogEntry],
) -> Result<BaseSnapshotDigest, GraphError> {
    let vertex_count = u64::try_from(vertices.len()).map_err(|_| GraphError::GenerationOverflow)?;
    let edge_count =
        u64::try_from(ordered_edges.len()).map_err(|_| GraphError::GenerationOverflow)?;
    let catalog_count =
        u64::try_from(catalog_entries.len()).map_err(|_| GraphError::GenerationOverflow)?;
    let mut hasher = Sha256::new();
    hasher.update(b"AMAI-GRAPH-CORE-BASE-SNAPSHOT-v3\0");
    hash_u16_field(&mut hasher, 0, GRAPH_DIGEST_SCHEMA_VERSION);
    hash_u64_field(&mut hasher, 1, namespace.0.get());
    hash_u64_field(&mut hasher, 2, base_generation);
    hash_u32_field(&mut hasher, 3, segment_vertex_limit);
    hash_u64_field(&mut hasher, 4, vertex_count);
    for (ordinal, vertex) in vertices.iter().enumerate() {
        hash_u64_field(
            &mut hasher,
            5,
            u64::try_from(ordinal).map_err(|_| GraphError::GenerationOverflow)?,
        );
        hash_u128_field(&mut hasher, 6, vertex.value);
    }
    hash_u64_field(&mut hasher, 7, edge_count);
    for (source_ordinal, edge) in ordered_edges {
        hash_u32_field(&mut hasher, 8, *source_ordinal);
        hash_u128_field(&mut hasher, 9, edge.key.value);
        hash_u128_field(&mut hasher, 10, edge.source.value);
        hash_u128_field(&mut hasher, 11, edge.target.value);
        hash_u16_field(&mut hasher, 12, edge.relation_code);
        hash_tagged_field(&mut hasher, 13, &edge.provenance_digest);
    }
    hash_u64_field(&mut hasher, 14, catalog_count);
    for (ordinal, entry) in catalog_entries.iter().enumerate() {
        hash_u64_field(
            &mut hasher,
            15,
            u64::try_from(ordinal).map_err(|_| GraphError::GenerationOverflow)?,
        );
        hash_u128_field(&mut hasher, 16, entry.key.value);
        hash_u16_field(
            &mut hasher,
            17,
            match entry.lifecycle {
                EdgeCatalogLifecycle::Live => 1,
                EdgeCatalogLifecycle::Retired => 2,
            },
        );
        match entry.source {
            Some(source) => {
                hash_u16_field(&mut hasher, 18, 1);
                hash_u128_field(&mut hasher, 19, source.value);
            }
            None => hash_u16_field(&mut hasher, 18, 0),
        }
    }
    Ok(BaseSnapshotDigest(hasher.finalize().into()))
}

const DELTA_CHUNK_MAX_OPERATIONS: usize = 32;
const DELTA_MAX_SEALED_CHUNKS: usize = 32;
const DELTA_MAX_BRANCH_DEPTH: usize = 256;

/// A journal operation with its source resolved at admission time. Remove records
/// retain their source too, so queries never search unrelated graph rows.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DeltaEntry {
    record: DeltaRecord,
    source: VertexKey,
    prefix_id: JournalPrefixId,
    prefix_digest: PrefixDigest,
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
#[derive(Debug, Clone)]
struct DeltaChunk {
    /// Unique chunk payload allocation; Arc clones share this exact ticket.
    _allocation_lease: Arc<ResourceLease>,
    chunk_id: ChunkId,
    parent_chunk_id: Option<ChunkId>,
    parent: Option<Arc<DeltaChunk>>,
    graph_namespace_id: GraphNamespaceId,
    base_identity: BaseId,
    base_snapshot_digest: BaseSnapshotDigest,
    journal_lineage_id: JournalLineageId,
    branch_id: JournalBranchId,
    parent_prefix_id: JournalPrefixId,
    parent_prefix_digest: PrefixDigest,
    result_prefix_id: JournalPrefixId,
    result_prefix_digest: PrefixDigest,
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
        allocation_lease: Arc<ResourceLease>,
        chunk_id: ChunkId,
        parent: Option<Arc<DeltaChunk>>,
        namespace: GraphNamespaceId,
        base_identity: BaseId,
        base_snapshot_digest: BaseSnapshotDigest,
        journal_lineage_id: JournalLineageId,
        branch_id: JournalBranchId,
        parent_prefix_id: JournalPrefixId,
        parent_prefix_digest: PrefixDigest,
        result_prefix_id: JournalPrefixId,
        result_prefix_digest: PrefixDigest,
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
        let estimated_bytes = tail
            .estimated_bytes
            .checked_add(std::mem::size_of::<DeltaChunk>())
            .ok_or(GraphError::GenerationOverflow)?;
        // All fallible admission, identity and sequence checks happen before the
        // tail payload is moved. Once construction begins, the allocation ticket
        // follows the moved vectors/indexes into this shared immutable chunk.
        let tail_payload_bytes = std::mem::take(&mut tail.estimated_bytes);
        debug_assert_eq!(
            tail_payload_bytes + std::mem::size_of::<DeltaChunk>(),
            estimated_bytes
        );
        let chunk = Self {
            _allocation_lease: allocation_lease,
            chunk_id,
            parent_chunk_id: parent.as_ref().map(|chunk| chunk.chunk_id.clone()),
            parent,
            graph_namespace_id: namespace,
            base_identity,
            base_snapshot_digest,
            journal_lineage_id,
            branch_id,
            parent_prefix_id,
            parent_prefix_digest,
            result_prefix_id,
            result_prefix_digest,
            sequence_start,
            sequence_end_exclusive,
            records: std::mem::take(&mut tail.records),
            by_source: std::mem::take(&mut tail.by_source),
            by_key: std::mem::take(&mut tail.by_key),
            estimated_bytes,
        };
        Ok(Arc::new(chunk))
    }
}

impl PartialEq for DeltaChunk {
    fn eq(&self, other: &Self) -> bool {
        self.chunk_id == other.chunk_id
            && self.parent_chunk_id == other.parent_chunk_id
            && self.parent == other.parent
            && self.graph_namespace_id == other.graph_namespace_id
            && self.base_identity == other.base_identity
            && self.base_snapshot_digest == other.base_snapshot_digest
            && self.journal_lineage_id == other.journal_lineage_id
            && self.branch_id == other.branch_id
            && self.parent_prefix_id == other.parent_prefix_id
            && self.parent_prefix_digest == other.parent_prefix_digest
            && self.result_prefix_id == other.result_prefix_id
            && self.result_prefix_digest == other.result_prefix_digest
            && self.sequence_start == other.sequence_start
            && self.sequence_end_exclusive == other.sequence_end_exclusive
            && self.records == other.records
            && self.by_source == other.by_source
            && self.by_key == other.by_key
            && self.estimated_bytes == other.estimated_bytes
    }
}

impl Eq for DeltaChunk {}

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

fn ordered_branch_path(leaf: &Arc<JournalBranch>) -> Result<Vec<Arc<JournalBranch>>, GraphError> {
    if leaf.depth == 0 || leaf.depth > DELTA_MAX_BRANCH_DEPTH {
        return Err(GraphError::ReplayBranchMismatch);
    }
    let mut branches = Vec::new();
    branches
        .try_reserve_exact(leaf.depth)
        .map_err(|_| GraphError::AllocationFailed)?;
    let mut current = Some(Arc::clone(leaf));
    while let Some(branch) = current {
        if branches.len() >= leaf.depth {
            return Err(GraphError::ReplayBranchMismatch);
        }
        current = branch.parent.clone();
        branches.push(branch);
    }
    branches.reverse();
    let Some(root) = branches.first() else {
        return Err(GraphError::ReplayBranchMismatch);
    };
    if root.parent.is_some()
        || root.depth != 1
        || root.fork_parent_prefix_id.is_some()
        || root.fork_parent_prefix_digest.is_some()
        || root.fork_sequence != 0
    {
        return Err(GraphError::ReplayBranchMismatch);
    }
    for pair in branches.windows(2) {
        let parent = &pair[0];
        let child = &pair[1];
        if child
            .parent
            .as_ref()
            .is_none_or(|actual| !Arc::ptr_eq(actual, parent))
            || child.depth != parent.depth + 1
            || child.fork_parent_prefix_id.is_none()
            || child.fork_parent_prefix_digest.is_none()
        {
            return Err(GraphError::ReplayBranchMismatch);
        }
    }
    let mut branch_tokens = BTreeSet::new();
    if branches
        .iter()
        .any(|branch| !branch_tokens.insert(branch.id.0.get()))
        || branches.len() != leaf.depth
    {
        return Err(GraphError::ReplayBranchMismatch);
    }
    Ok(branches)
}

fn advance_branch_path(
    current_branch: &mut Arc<JournalBranch>,
    branch_path: &[Arc<JournalBranch>],
    branch_index: &mut usize,
    prefix_id: &JournalPrefixId,
    prefix_digest: PrefixDigest,
    sequence_frontier: u64,
) -> Result<(), GraphError> {
    loop {
        let Some(child) = branch_path.get(*branch_index + 1) else {
            return Ok(());
        };
        if child.fork_sequence > sequence_frontier {
            return Ok(());
        }
        if child.fork_sequence < sequence_frontier
            || child
                .parent
                .as_ref()
                .is_none_or(|parent| !Arc::ptr_eq(parent, current_branch))
            || child.fork_parent_prefix_id.as_ref() != Some(prefix_id)
            || child.fork_parent_prefix_digest != Some(prefix_digest)
            || child.depth != current_branch.depth + 1
        {
            return Err(GraphError::ReplayBranchMismatch);
        }
        *current_branch = Arc::clone(child);
        *branch_index += 1;
    }
}

/// Process-local full-prefix journal capability. Sealed chunks are Arc-shared;
/// only the bounded tail is copied. It is not serializable or durable recovery.
#[derive(Clone, PartialEq, Eq)]
pub struct DeltaJournal {
    graph_namespace_id: GraphNamespaceId,
    base_identity: BaseId,
    base_snapshot_digest: BaseSnapshotDigest,
    base_generation: u64,
    journal_lineage_id: JournalLineageId,
    branch: Arc<JournalBranch>,
    root_prefix_id: JournalPrefixId,
    root_prefix_digest: PrefixDigest,
    prefix_id: JournalPrefixId,
    prefix_digest: PrefixDigest,
    chunk_root: Option<Arc<DeltaChunk>>,
    chunk_count: usize,
    tail: DeltaTail,
    last_sequence: u64,
    operation_count: usize,
}

impl fmt::Debug for DeltaJournal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeltaJournal")
            .field("base_generation", &self.base_generation)
            .field("chunk_count", &self.chunk_count)
            .field("record_count", &self.len())
            .field("last_sequence", &self.last_sequence)
            .field("prefix_digest", &"[redacted]")
            .finish()
    }
}

impl DeltaJournal {
    pub fn empty_for_base(base: &SegmentedCsr) -> Result<Self, GraphError> {
        let journal_lineage_id = JournalLineageId::fresh()?;
        let branch = JournalBranch::root()?;
        let root_prefix_id = JournalPrefixId::fresh()?;
        let root_prefix_digest = prefix_root_digest(
            base.graph_namespace_id,
            &base.base_identity,
            &root_prefix_id,
            base.base_snapshot_digest,
            base.base_generation,
            &journal_lineage_id,
            &branch.id,
        );
        Ok(Self {
            graph_namespace_id: base.graph_namespace_id,
            base_identity: base.base_identity.clone(),
            base_snapshot_digest: base.base_snapshot_digest,
            base_generation: base.base_generation,
            journal_lineage_id,
            branch,
            root_prefix_id: root_prefix_id.clone(),
            root_prefix_digest,
            prefix_id: root_prefix_id,
            prefix_digest: root_prefix_digest,
            chunk_root: None,
            chunk_count: 0,
            tail: DeltaTail::new(),
            last_sequence: 0,
            operation_count: 0,
        })
    }

    pub fn len(&self) -> usize {
        self.operation_count
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug)]
struct DeltaOverlay {
    budget: DeltaBudget,
    journal_lineage_id: JournalLineageId,
    branch: Arc<JournalBranch>,
    root_prefix_id: JournalPrefixId,
    root_prefix_digest: PrefixDigest,
    prefix_id: JournalPrefixId,
    prefix_digest: PrefixDigest,
    /// Persistent immutable root: one Arc clone per candidate, independent of prefix length.
    chunk_root: Option<Arc<DeltaChunk>>,
    chunk_count: usize,
    tail: DeltaTail,
    last_sequence: u64,
    operation_count: usize,
    estimated_bytes: usize,
    /// Charges only this overlay's private metadata and mutable tail; chunks own tickets.
    allocation_lease: ResourceLease,
}

impl PartialEq for DeltaOverlay {
    fn eq(&self, other: &Self) -> bool {
        self.budget == other.budget
            && self.journal_lineage_id == other.journal_lineage_id
            && self.branch == other.branch
            && self.root_prefix_id == other.root_prefix_id
            && self.root_prefix_digest == other.root_prefix_digest
            && self.prefix_id == other.prefix_id
            && self.prefix_digest == other.prefix_digest
            && self.chunk_root == other.chunk_root
            && self.chunk_count == other.chunk_count
            && self.tail == other.tail
            && self.last_sequence == other.last_sequence
            && self.operation_count == other.operation_count
            && self.estimated_bytes == other.estimated_bytes
    }
}

impl Eq for DeltaOverlay {}

impl DeltaOverlay {
    fn new(base: &SegmentedCsr, budget: DeltaBudget) -> Result<Self, GraphError> {
        let journal_lineage_id = JournalLineageId::fresh()?;
        let branch = JournalBranch::root()?;
        let root_prefix_id = JournalPrefixId::fresh()?;
        let root_prefix_digest = prefix_root_digest(
            base.graph_namespace_id,
            &base.base_identity,
            &root_prefix_id,
            base.base_snapshot_digest,
            base.base_generation,
            &journal_lineage_id,
            &branch.id,
        );
        Self::new_with_identity(
            budget,
            journal_lineage_id,
            branch,
            root_prefix_id,
            root_prefix_digest,
            1,
            Arc::clone(&base.resource_governor),
        )
    }

    fn new_with_identity(
        budget: DeltaBudget,
        journal_lineage_id: JournalLineageId,
        branch: Arc<JournalBranch>,
        root_prefix_id: JournalPrefixId,
        root_prefix_digest: PrefixDigest,
        branch_node_count: usize,
        governor: Arc<AmaiResourceGovernor>,
    ) -> Result<Self, GraphError> {
        if budget.max_operations == 0 || budget.max_overlay_bytes == 0 {
            return Err(GraphError::InvalidDeltaBudget);
        }
        let estimated_bytes = branch_node_count
            .checked_mul(std::mem::size_of::<JournalBranch>())
            .ok_or(GraphError::GenerationOverflow)?;
        let allocation_lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: (std::mem::size_of::<DeltaOverlay>()
                    + std::mem::size_of::<DeltaTail>()) as u64,
                ..ResourceVector::default()
            })?
            .commit()?;
        Ok(Self {
            budget,
            journal_lineage_id,
            branch,
            root_prefix_id: root_prefix_id.clone(),
            root_prefix_digest,
            prefix_id: root_prefix_id,
            prefix_digest: root_prefix_digest,
            chunk_root: None,
            chunk_count: 0,
            tail: DeltaTail::new(),
            last_sequence: 0,
            operation_count: 0,
            estimated_bytes,
            allocation_lease,
        })
    }

    fn fork_copy(&self, base: &SegmentedCsr) -> Result<Self, GraphError> {
        let private_tail_bytes = (std::mem::size_of::<DeltaOverlay>()
            + std::mem::size_of::<DeltaTail>())
            .checked_add(self.tail.estimated_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        let allocation_lease = base
            .resource_governor
            .try_reserve(ResourceVector {
                retained_bytes: u64::try_from(private_tail_bytes)
                    .map_err(|_| GraphError::GenerationOverflow)?,
                ..ResourceVector::default()
            })?
            .commit()?;
        Ok(Self {
            budget: self.budget,
            journal_lineage_id: self.journal_lineage_id,
            branch: Arc::clone(&self.branch),
            root_prefix_id: self.root_prefix_id,
            root_prefix_digest: self.root_prefix_digest,
            prefix_id: self.prefix_id,
            prefix_digest: self.prefix_digest,
            chunk_root: self.chunk_root.clone(),
            chunk_count: self.chunk_count,
            tail: self.tail.clone(),
            last_sequence: self.last_sequence,
            operation_count: self.operation_count,
            estimated_bytes: self.estimated_bytes,
            allocation_lease,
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
        base.base_edge_source(key)
    }

    fn seal_tail(&mut self, base: &SegmentedCsr) -> Result<(), GraphError> {
        if self.tail.records.is_empty() {
            return Ok(());
        }
        if self.chunk_count >= DELTA_MAX_SEALED_CHUNKS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_MAX_SEALED_CHUNKS,
            });
        }
        // Charge the immutable chunk header before sealing/moving the tail. The
        // allocator's Arc header/rounding remains outside this logical estimate.
        let next_bytes = self
            .estimated_bytes
            .checked_add(std::mem::size_of::<DeltaChunk>())
            .ok_or(GraphError::GenerationOverflow)?;
        if next_bytes > self.budget.max_overlay_bytes {
            return Err(GraphError::DeltaOverlayBytesExceeded {
                max_bytes: self.budget.max_overlay_bytes,
            });
        }
        let (parent_prefix_id, parent_prefix_digest) = self
            .chunk_root
            .as_ref()
            .map(|chunk| (chunk.result_prefix_id.clone(), chunk.result_prefix_digest))
            .unwrap_or_else(|| (self.root_prefix_id.clone(), self.root_prefix_digest));
        let chunk = DeltaChunk::seal(
            &mut self.tail,
            self.chunk_root.clone(),
            base.graph_namespace_id,
            base.base_identity.clone(),
            base.base_snapshot_digest,
            self.journal_lineage_id.clone(),
            self.branch.id.clone(),
            parent_prefix_id,
            parent_prefix_digest,
            self.prefix_id.clone(),
            self.prefix_digest,
        )?;
        self.chunk_root = Some(chunk);
        self.chunk_count = self
            .chunk_count
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        self.estimated_bytes = next_bytes;
        Ok(())
    }

    fn append(
        &mut self,
        base: &SegmentedCsr,
        record: DeltaRecord,
        replay_prefix: Option<(JournalPrefixId, PrefixDigest)>,
    ) -> Result<(), GraphError> {
        let source = match &record.mutation {
            DeltaMutation::Add(edge) => {
                if !edge.key.belongs_to(base.graph_namespace_id)
                    || !edge.source.belongs_to(base.graph_namespace_id)
                    || !edge.target.belongs_to(base.graph_namespace_id)
                {
                    return Err(GraphError::ForeignGraphNamespace);
                }
                if base.edge_was_ever_used(edge.key) || self.find_latest_entry(edge.key).is_some() {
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
        let additional_bytes = std::mem::size_of::<DeltaEntry>()
            .checked_add(std::mem::size_of::<(VertexKey, usize)>())
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(EdgeKey, usize)>()))
            .ok_or(GraphError::GenerationOverflow)?;
        let seals_full_tail = self.tail.records.len() >= DELTA_CHUNK_MAX_OPERATIONS;
        let chunk_header_bytes = if seals_full_tail {
            std::mem::size_of::<DeltaChunk>()
        } else {
            0
        };
        // Reserve the complete logical operation (including a possible chunk
        // rotation) before sealing the old tail or materializing the new entry.
        let next_bytes = self
            .estimated_bytes
            .checked_add(additional_bytes)
            .and_then(|bytes| bytes.checked_add(chunk_header_bytes))
            .ok_or(GraphError::GenerationOverflow)?;
        if next_bytes > self.budget.max_overlay_bytes {
            return Err(GraphError::DeltaOverlayBytesExceeded {
                max_bytes: self.budget.max_overlay_bytes,
            });
        }
        let next_digest = prefix_next_digest(
            self.prefix_digest,
            &self.prefix_id,
            base.graph_namespace_id,
            &base.base_identity,
            base.base_snapshot_digest,
            &self.journal_lineage_id,
            &self.branch.id,
            record.sequence,
            source,
            &record.mutation,
        );
        let (prefix_id, prefix_digest) = match replay_prefix {
            Some((prefix_id, prefix_digest)) => {
                if prefix_id == self.prefix_id || prefix_digest != next_digest {
                    return Err(GraphError::ReplayPrefixDigestMismatch);
                }
                (prefix_id, prefix_digest)
            }
            None => (JournalPrefixId::fresh()?, next_digest),
        };
        if seals_full_tail {
            self.seal_tail(base)?;
        }

        let key = match &record.mutation {
            DeltaMutation::Add(edge) => edge.key,
            DeltaMutation::Remove(key) => *key,
        };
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
            prefix_id: prefix_id.clone(),
            prefix_digest,
        });
        self.tail.estimated_bytes = self
            .tail
            .estimated_bytes
            .checked_add(additional_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        self.last_sequence = record.sequence;
        self.prefix_id = prefix_id;
        self.prefix_digest = prefix_digest;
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

/// Publication lifecycle of one immutable graph generation. This is intentionally
/// separate from BranchId/PrefixId: a branch may be a private draft, a published
/// head, or a detached snapshot without changing its immutable ancestry identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JournalHeadState {
    DetachedRoot,
    DetachedReplay,
    DraftCandidate,
    PublishedHead,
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
    /// Explicit draft/head lifecycle; never inferred from an empty journal or sequence 0.
    journal_head_state: JournalHeadState,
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
        let delta = DeltaOverlay::new(&base, delta_budget)?;
        Ok(Self {
            version,
            base,
            delta,
            generation_identity: HeadId::fresh(),
            publication_parent: None,
            store_identity: None,
            journal_head_state: JournalHeadState::DetachedRoot,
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
        if base.base_identity != journal.base_identity
            || base.base_snapshot_digest != journal.base_snapshot_digest
            || base.base_generation != journal.base_generation
        {
            return Err(GraphError::ReplayBaseMismatch);
        }

        let ordered_chunks = ordered_chunk_chain(journal.chunk_root.as_ref(), journal.chunk_count)?;
        if journal.operation_count > delta_budget.max_operations {
            return Err(GraphError::DeltaOverlayFull {
                capacity: delta_budget.max_operations,
            });
        }
        let branch_path = ordered_branch_path(&journal.branch)?;
        let root_branch = branch_path
            .first()
            .ok_or(GraphError::ReplayBranchMismatch)?;
        let expected_root_digest = prefix_root_digest(
            base.graph_namespace_id,
            &base.base_identity,
            &journal.root_prefix_id,
            base.base_snapshot_digest,
            base.base_generation,
            &journal.journal_lineage_id,
            &root_branch.id,
        );
        if expected_root_digest != journal.root_prefix_digest {
            return Err(GraphError::ReplayPrefixDigestMismatch);
        }
        let mut seen_prefix_tokens = BTreeSet::new();
        if !seen_prefix_tokens.insert(journal.root_prefix_id.0.get()) {
            return Err(GraphError::ReplayPrefixMismatch);
        }
        let mut delta = DeltaOverlay::new_with_identity(
            delta_budget,
            journal.journal_lineage_id.clone(),
            // Replay begins at the root of the branch DAG. It advances to child
            // branches only when the corresponding exact fork-anchor is reached.
            Arc::clone(root_branch),
            journal.root_prefix_id.clone(),
            journal.root_prefix_digest,
            branch_path.len(),
        )?;
        if delta.estimated_bytes > delta.budget.max_overlay_bytes {
            return Err(GraphError::DeltaOverlayBytesExceeded {
                max_bytes: delta.budget.max_overlay_bytes,
            });
        }
        let mut version = base.base_generation();
        let mut expected_sequence = 1_u64;
        let mut branch_index = 0_usize;
        let mut previous_chunk: Option<&DeltaChunk> = None;
        let mut added_ever = BTreeSet::<EdgeKey>::new();
        let mut added_active = BTreeMap::<EdgeKey, VertexKey>::new();
        let mut tombstoned_base = BTreeSet::<EdgeKey>::new();
        for chunk in ordered_chunks.iter().copied() {
            if chunk.graph_namespace_id != base.graph_namespace_id
                || chunk.base_identity != base.base_identity
                || chunk.base_snapshot_digest != base.base_snapshot_digest
                || chunk.journal_lineage_id != journal.journal_lineage_id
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
            let sealed_frontier = expected_sequence
                .checked_sub(1)
                .ok_or(GraphError::ReplayBranchMismatch)?;
            advance_branch_path(
                &mut delta.branch,
                &branch_path,
                &mut branch_index,
                &delta.prefix_id,
                delta.prefix_digest,
                sealed_frontier,
            )?;
            if chunk.branch_id != delta.branch.id
                || chunk.parent_prefix_id != delta.prefix_id
                || chunk.parent_prefix_digest != delta.prefix_digest
            {
                return Err(GraphError::ReplayPrefixMismatch);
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
                        if base.edge_was_ever_used(edge.key) || !added_ever.insert(edge.key) {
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
                        if let Some(base_source) = base.base_edge_source(*key) {
                            if base_source != entry.source {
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
                let expected_prefix_digest = prefix_next_digest(
                    delta.prefix_digest,
                    &delta.prefix_id,
                    base.graph_namespace_id,
                    &base.base_identity,
                    base.base_snapshot_digest,
                    &journal.journal_lineage_id,
                    &delta.branch.id,
                    entry.record.sequence,
                    entry.source,
                    &entry.record.mutation,
                );
                if entry.prefix_id == delta.prefix_id
                    || !seen_prefix_tokens.insert(entry.prefix_id.0.get())
                    || entry.prefix_digest != expected_prefix_digest
                {
                    return Err(GraphError::ReplayPrefixDigestMismatch);
                }
                delta.prefix_id = entry.prefix_id.clone();
                delta.prefix_digest = entry.prefix_digest;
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
            if chunk.result_prefix_id != delta.prefix_id
                || chunk.result_prefix_digest != delta.prefix_digest
            {
                return Err(GraphError::ReplayPrefixMismatch);
            }
            let estimated = chunk
                .records
                .len()
                .checked_mul(
                    std::mem::size_of::<DeltaEntry>()
                        + std::mem::size_of::<(VertexKey, usize)>()
                        + std::mem::size_of::<(EdgeKey, usize)>(),
                )
                .ok_or(GraphError::GenerationOverflow)?
                .checked_add(std::mem::size_of::<DeltaChunk>())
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
        // Reconstruct the sealed prefix's sequence frontier before replaying the
        // bounded tail. The chunks above have already passed sequence, semantic,
        // index and byte-accounting validation; leaving this at zero makes a
        // valid tail beginning at 33/65 look like a gap and makes sealed-only
        // journals fail the final frontier check.
        delta.last_sequence = expected_sequence
            .checked_sub(1)
            .ok_or(GraphError::ReplayPrefixMismatch)?;
        if journal.tail.records.len() > DELTA_CHUNK_MAX_OPERATIONS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_CHUNK_MAX_OPERATIONS,
            });
        }
        let tail_start_sequence = expected_sequence;
        let sealed_frontier = expected_sequence
            .checked_sub(1)
            .ok_or(GraphError::ReplayBranchMismatch)?;
        advance_branch_path(
            &mut delta.branch,
            &branch_path,
            &mut branch_index,
            &delta.prefix_id,
            delta.prefix_digest,
            sealed_frontier,
        )?;
        if delta.branch.id != journal.branch.id {
            return Err(GraphError::ReplayBranchMismatch);
        }
        for entry in &journal.tail.records {
            if entry.record.sequence != expected_sequence {
                return Err(GraphError::InvalidDeltaSequence {
                    expected: expected_sequence,
                    actual: entry.record.sequence,
                });
            }
            if !seen_prefix_tokens.insert(entry.prefix_id.0.get()) {
                return Err(GraphError::ReplayPrefixMismatch);
            }
            let before = delta.tail.records.len();
            let record = entry.record.clone();
            delta.append(
                &base,
                record,
                Some((entry.prefix_id.clone(), entry.prefix_digest)),
            )?;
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
            || journal.last_sequence
                != expected_sequence
                    .checked_sub(1)
                    .ok_or(GraphError::ReplayPrefixMismatch)?
            || journal.last_sequence != delta.last_sequence
            || journal.operation_count != delta.operation_count
            || journal.prefix_id != delta.prefix_id
            || journal.prefix_digest != delta.prefix_digest
            || journal.branch.id != delta.branch.id
            || branch_index + 1 != branch_path.len()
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
            journal_head_state: JournalHeadState::DetachedReplay,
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
        DeltaJournal {
            graph_namespace_id: self.base.graph_namespace_id,
            base_identity: self.base.base_identity.clone(),
            base_snapshot_digest: self.base.base_snapshot_digest,
            base_generation: self.base.base_generation,
            journal_lineage_id: self.delta.journal_lineage_id.clone(),
            branch: Arc::clone(&self.delta.branch),
            root_prefix_id: self.delta.root_prefix_id.clone(),
            root_prefix_digest: self.delta.root_prefix_digest,
            prefix_id: self.delta.prefix_id.clone(),
            prefix_digest: self.delta.prefix_digest,
            chunk_root: self.delta.chunk_root.clone(),
            chunk_count: self.delta.chunk_count,
            tail: self.delta.tail.clone(),
            last_sequence: self.delta.last_sequence,
            operation_count: self.delta.operation_count,
        }
    }

    fn fork_candidate_generation(&self) -> Result<Self, GraphError> {
        let mut delta = self.delta.clone();
        let chunk_header_bytes = if delta.tail.records.is_empty() {
            0
        } else {
            std::mem::size_of::<DeltaChunk>()
        };
        let fork_bytes = delta
            .estimated_bytes
            .checked_add(chunk_header_bytes)
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<JournalBranch>()))
            .ok_or(GraphError::GenerationOverflow)?;
        if fork_bytes > delta.budget.max_overlay_bytes {
            return Err(GraphError::DeltaOverlayBytesExceeded {
                max_bytes: delta.budget.max_overlay_bytes,
            });
        }
        // A fork anchor must name one immutable prefix, never a mutable tail.
        // The entire chunk+branch envelope is admitted before sealing allocates.
        delta.seal_tail(&self.base)?;
        let next_bytes = delta
            .estimated_bytes
            .checked_add(std::mem::size_of::<JournalBranch>())
            .ok_or(GraphError::GenerationOverflow)?;
        let parent_branch = Arc::clone(&delta.branch);
        delta.branch = JournalBranch::fork(
            parent_branch,
            delta.prefix_id.clone(),
            delta.prefix_digest,
            delta.last_sequence,
        )?;
        delta.estimated_bytes = next_bytes;
        let publication_parent = self
            .publication_parent
            .clone()
            .unwrap_or_else(|| self.generation_identity.clone());
        Ok(Self {
            version: self.version,
            base: Arc::clone(&self.base),
            delta,
            generation_identity: HeadId::fresh(),
            publication_parent: Some(publication_parent),
            store_identity: self.store_identity.clone(),
            journal_head_state: JournalHeadState::DraftCandidate,
        })
    }

    /// Create a new immutable successor with one ordered delta operation. Each call
    /// creates a distinct child branch, so independent clones cannot share a writable
    /// BranchId even when they start from the same unpublished candidate.
    pub fn with_delta(&self, record: DeltaRecord) -> Result<Self, GraphError> {
        if self.delta.operation_count >= self.delta.budget.max_operations {
            return Err(GraphError::DeltaOverlayFull {
                capacity: self.delta.budget.max_operations,
            });
        }
        let expected = self
            .delta
            .last_sequence
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        if record.sequence != expected {
            return Err(GraphError::InvalidDeltaSequence {
                expected,
                actual: record.sequence,
            });
        }
        let mut builder = self.fork_candidate()?;
        builder.append(record)?;
        Ok(builder.finish())
    }

    /// Begin one exclusive mutable writer scope on a fresh child branch. The builder
    /// itself is intentionally not Clone; independent writers must obtain distinct
    /// child branches through separate calls. Batch appends remain on this one branch.
    pub fn fork_candidate(&self) -> Result<GraphCandidateBuilder, GraphError> {
        let builder_lease = self
            .base
            .resource_governor
            .try_reserve(ResourceVector {
                retained_bytes: std::mem::size_of::<GraphCandidateBuilder>() as u64,
                active_builders: 1,
                ..ResourceVector::default()
            })?
            .commit()?;
        let candidate = self.fork_candidate_generation()?;
        Ok(GraphCandidateBuilder {
            candidate,
            _builder_lease: builder_lease,
        })
    }

    /// Alias emphasizing the exclusive batch-writer role of `fork_candidate()`.
    pub fn candidate_builder(&self) -> Result<GraphCandidateBuilder, GraphError> {
        self.fork_candidate()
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
        let mut ever_edge_keys = self
            .base
            .edge_catalog
            .entries
            .iter()
            .map(|entry| entry.key)
            .collect::<BTreeSet<_>>();
        let mut ever_edge_sources = self
            .base
            .edge_catalog
            .entries
            .iter()
            .filter_map(|entry| entry.source.map(|source| (entry.key, source)))
            .collect::<BTreeMap<_, _>>();
        let ordered_chunks =
            ordered_chunk_chain(self.delta.chunk_root.as_ref(), self.delta.chunk_count)?;
        for chunk in ordered_chunks {
            for entry in &chunk.records {
                if let DeltaMutation::Add(edge) = &entry.record.mutation {
                    ever_edge_keys.insert(edge.key);
                    ever_edge_sources.insert(edge.key, edge.source);
                }
            }
        }
        for entry in &self.delta.tail.records {
            if let DeltaMutation::Add(edge) = &entry.record.mutation {
                ever_edge_keys.insert(edge.key);
                ever_edge_sources.insert(edge.key, edge.source);
            }
        }
        let base = Arc::new(SegmentedCsr::from_scalar_graph_with_history(
            version,
            &scalar,
            self.base.segment_vertex_limit(),
            ever_edge_keys,
            ever_edge_sources,
            self.base.graph_namespace_id,
        )?);
        let delta = DeltaOverlay::new(&base, self.delta.budget)?;
        Ok(Self {
            version,
            base,
            delta,
            generation_identity: HeadId::fresh(),
            publication_parent: Some(publication_parent),
            store_identity: self.store_identity.clone(),
            journal_head_state: JournalHeadState::DraftCandidate,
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

/// Single-writer builder for one private journal branch. It owns the mutable tail
/// exclusively; it is intentionally non-Clone. To create a second writer, obtain
/// another builder from an immutable parent, which creates a distinct child branch.
#[derive(Debug)]
pub struct GraphCandidateBuilder {
    candidate: GraphGeneration,
    /// Active-writer slot held until finish/drop; shared process-wide admission.
    _builder_lease: ResourceLease,
}

impl GraphCandidateBuilder {
    /// Append one operation on this builder's unique branch.
    pub fn append(&mut self, record: DeltaRecord) -> Result<(), GraphError> {
        let next_version = self
            .candidate
            .version
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        self.candidate
            .delta
            .append(&self.candidate.base, record, None)?;
        self.candidate.version = next_version;
        self.candidate.generation_identity = HeadId::fresh();
        Ok(())
    }

    /// Compact the current private candidate, starting a fresh BaseId and journal lineage.
    pub fn compact(&mut self) -> Result<(), GraphError> {
        self.candidate = self.candidate.compact()?;
        Ok(())
    }

    /// Borrow the current immutable view without exposing mutable journal internals.
    pub fn candidate(&self) -> &GraphGeneration {
        &self.candidate
    }

    /// Finish the exclusive writer scope and return its immutable unpublished candidate.
    pub fn finish(self) -> GraphGeneration {
        self.candidate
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
        if initial.journal_head_state != JournalHeadState::DetachedRoot
            || initial.store_identity.is_some()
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
        initial.journal_head_state = JournalHeadState::PublishedHead;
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
        if candidate.journal_head_state != JournalHeadState::DraftCandidate {
            return Err(GraphError::CandidateNotBasedOnHead);
        }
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
        let Some(_parent) = parent else {
            return Err(GraphError::CandidateNotBasedOnHead);
        };

        // Seal the private bounded tail before the root swap. The published Head
        // therefore contains only immutable sealed chunks, never candidate memory.
        candidate.delta.seal_tail(&candidate.base)?;
        candidate.publication_parent = None;
        candidate.journal_head_state = JournalHeadState::PublishedHead;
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

    fn test_resource_limits() -> ResourceVector {
        ResourceVector {
            retained_bytes: 1_000,
            live_branches: 16,
            prefix_nodes: 128,
            active_builders: 4,
            live_bases: 4,
            replay_candidates: 2,
            sealed_chunks: 16,
        }
    }

    fn configured_governor(limits: ResourceVector) -> Arc<AmaiResourceGovernor> {
        let governor = AmaiResourceGovernor::unconfigured();
        governor
            .configure(ResourceBudgetRevision(1), limits)
            .expect("isolated governor configures once");
        governor
    }

    #[test]
    fn resource_governor_fails_closed_when_budget_is_unconfigured() {
        let governor = AmaiResourceGovernor::unconfigured();
        assert_eq!(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: 1,
                    ..ResourceVector::default()
                })
                .err(),
            Some(GraphError::ResourceGovernorUnavailable)
        );
        let snapshot = governor.snapshot().expect("unconfigured snapshot");
        assert_eq!(snapshot.budget_revision, None);
        assert_eq!(snapshot.used, ResourceVector::default());
        assert_eq!(snapshot.reserved, ResourceVector::default());
        assert_eq!(snapshot.available, None);
    }

    #[test]
    fn resource_governor_reservations_are_atomic_under_concurrency() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 100,
            active_builders: 1,
            ..ResourceVector::default()
        });
        let barrier = Arc::new(Barrier::new(3));
        let workers = (0..2)
            .map(|_| {
                let governor = Arc::clone(&governor);
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    governor.try_reserve(ResourceVector {
                        retained_bytes: 60,
                        active_builders: 1,
                        ..ResourceVector::default()
                    })
                })
            })
            .collect::<Vec<_>>();
        barrier.wait();
        let results = workers
            .into_iter()
            .map(|worker| worker.join().expect("reservation worker joins"))
            .collect::<Vec<_>>();
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        assert_eq!(results.iter().filter(|result| result.is_err()).count(), 1);
        let snapshot = governor.snapshot().expect("atomic reservation snapshot");
        assert_eq!(snapshot.reserved.retained_bytes, 60);
        assert_eq!(snapshot.reserved.active_builders, 1);
        assert_eq!(snapshot.used, ResourceVector::default());
        drop(results);
        let after_drop = governor.snapshot().expect("reservation rollback");
        assert_eq!(after_drop.reserved, ResourceVector::default());
        assert_eq!(after_drop.used, ResourceVector::default());
    }

    #[test]
    fn resource_reservation_commit_and_shared_arc_release_are_exactly_once() {
        let governor = configured_governor(test_resource_limits());
        let reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 123,
                live_bases: 1,
                ..ResourceVector::default()
            })
            .expect("base allocation reservation");
        let lease = Arc::new(reservation.commit().expect("reservation commits"));
        let snapshot = governor.snapshot().expect("committed allocation snapshot");
        assert_eq!(snapshot.used.retained_bytes, 123);
        assert_eq!(snapshot.used.live_bases, 1);
        assert_eq!(snapshot.reserved, ResourceVector::default());

        let second_reference = Arc::clone(&lease);
        drop(lease);
        assert_eq!(
            governor
                .snapshot()
                .expect("one shared reference remains")
                .used
                .retained_bytes,
            123,
            "sharing one allocation must not double-charge or release it early"
        );
        drop(second_reference);
        assert_eq!(
            governor.snapshot().expect("last owner released").used,
            ResourceVector::default()
        );
    }

    #[test]
    fn resource_lease_growth_is_admitted_before_usage_changes() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 100,
            live_branches: 1,
            ..ResourceVector::default()
        });
        let reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 60,
                ..ResourceVector::default()
            })
            .expect("initial reservation");
        let mut lease = reservation.commit().expect("initial allocation");
        assert_eq!(
            lease.grow(ResourceVector {
                retained_bytes: 41,
                ..ResourceVector::default()
            }),
            Err(GraphError::ResourceBudgetExceeded {
                resource: "retained_bytes",
                limit: 100
            })
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("failed grow snapshot")
                .used
                .retained_bytes,
            60
        );
        lease
            .grow(ResourceVector {
                retained_bytes: 40,
                live_branches: 1,
                ..ResourceVector::default()
            })
            .expect("exact remaining capacity fits");
        assert_eq!(
            governor
                .snapshot()
                .expect("full capacity snapshot")
                .used
                .retained_bytes,
            100
        );
    }

    #[test]
    fn resource_allocation_split_transfers_bytes_without_double_counting() {
        let governor = configured_governor(test_resource_limits());
        let parent = governor
            .try_reserve(ResourceVector {
                retained_bytes: 100,
                live_branches: 1,
                ..ResourceVector::default()
            })
            .expect("parent reservation")
            .commit()
            .expect("parent allocation");
        let mut parent = parent;
        parent
            .grow(ResourceVector {
                live_branches: 1,
                ..ResourceVector::default()
            })
            .expect("a new branch slot is separately admitted");
        let child = parent
            .split_off(ResourceVector {
                retained_bytes: 70,
                live_branches: 1,
                ..ResourceVector::default()
            })
            .expect("transfer shared-prefix allocation ownership");
        let snapshot = governor.snapshot().expect("split snapshot");
        assert_eq!(snapshot.used.retained_bytes, 100);
        assert_eq!(snapshot.used.live_branches, 2);
        parent
            .shrink(ResourceVector {
                retained_bytes: 10,
                ..ResourceVector::default()
            })
            .expect("parent releases its private delta");
        assert_eq!(
            governor
                .snapshot()
                .expect("shrink snapshot")
                .used
                .retained_bytes,
            90
        );
        drop(child);
        assert_eq!(
            governor
                .snapshot()
                .expect("child owner dropped")
                .used
                .retained_bytes,
            20
        );
    }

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

    fn edge_in(
        namespace: &GraphNamespace,
        key: u128,
        source: u128,
        target: u128,
        relation_code: u16,
    ) -> EdgeRecord {
        let mut provenance_digest = [0_u8; 32];
        provenance_digest[0..16].copy_from_slice(&key.to_be_bytes());
        EdgeRecord::new(
            namespace.edge_key(key),
            namespace.vertex_key(source),
            namespace.vertex_key(target),
            relation_code,
            provenance_digest,
        )
        .expect("test edge handles share one namespace")
    }

    fn fixture_in(namespace: GraphNamespace) -> ScalarGraph {
        let vertices = [1_u128, 2, 3, 4, 5].map(|value| namespace.vertex_key(value));
        let edges = [
            edge_in(&namespace, 10, 1, 2, 1),
            edge_in(&namespace, 11, 1, 2, 2),
            edge_in(&namespace, 12, 2, 3, 1),
            edge_in(&namespace, 13, 3, 4, 1),
            edge_in(&namespace, 14, 5, 4, 3),
        ];
        ScalarGraph::new(namespace, vertices, edges).expect("fixture must be valid")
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
    fn csr_slots_use_compact_local_edge_ids_with_one_catalog_owner_per_key() {
        let graph = fixture();
        let base = SegmentedCsr::from_scalar_graph(7, &graph, 2).expect("CSR builds");

        assert_eq!(std::mem::size_of::<LocalEdgeId>(), 4);
        assert!(std::mem::size_of::<EdgeKey>() > std::mem::size_of::<LocalEdgeId>());
        assert_eq!(base.edge_catalog.entries.len(), graph.edge_count());
        assert_eq!(base.local_to_catalog.len(), graph.edge_count());
        assert_eq!(base.catalog_to_local.len(), base.edge_catalog.entries.len());

        let canonical_keys = base
            .edge_catalog
            .entries
            .iter()
            .map(|entry| entry.key)
            .collect::<BTreeSet<_>>();
        assert_eq!(canonical_keys.len(), base.edge_catalog.entries.len());
        assert!(
            base.edge_catalog
                .entries
                .windows(2)
                .all(|pair| pair[0].key < pair[1].key)
        );

        let mut observed_local_ids = BTreeSet::new();
        for segment in &base.segments {
            assert_eq!(segment.edge_ids.len(), segment.target_ordinals.len());
            for local_id in &segment.edge_ids {
                assert!(observed_local_ids.insert(local_id.0));
                let catalog_entry_id = base.local_to_catalog[local_id.0 as usize];
                assert_eq!(
                    base.catalog_to_local[catalog_entry_id.0 as usize],
                    Some(*local_id)
                );
            }
        }
        assert_eq!(observed_local_ids.len(), graph.edge_count());
        assert_eq!(
            base.edge_catalog
                .entries
                .iter()
                .filter(|entry| entry.lifecycle == EdgeCatalogLifecycle::Live)
                .count(),
            graph.edge_count()
        );

        let handle = base
            .local_edge_id_for_key(edge_key(10))
            .expect("live edge resolves to a base-scoped local ID");
        assert_eq!(base.resolve_local_edge_id(handle), Ok(edge_key(10)));
        assert_eq!(handle.base_id, base.base_identity);
        assert_eq!(handle.catalog_id, base.edge_catalog.id);
    }

    #[test]
    fn stale_local_edge_handles_reject_after_compaction_even_when_ordinal_reuses() {
        let graph = fixture();
        let generation = generation(&graph, 2, 8);
        let old_handle = generation
            .base
            .local_edge_id_for_key(edge_key(10))
            .expect("old base local ID");
        let compacted = generation.compact().expect("build a new base/catalog");
        let new_handle = compacted
            .base
            .local_edge_id_for_key(edge_key(10))
            .expect("new base local ID");

        assert_eq!(
            old_handle.local_edge_id, new_handle.local_edge_id,
            "the compacted base may reuse the same numeric ordinal"
        );
        assert_ne!(old_handle.base_id, new_handle.base_id);
        assert_ne!(old_handle.catalog_id, new_handle.catalog_id);
        assert_eq!(
            compacted.base.resolve_local_edge_id(old_handle),
            Err(GraphError::StaleLocalEdgeId)
        );
        assert_eq!(
            compacted.base.resolve_local_edge_id(new_handle),
            Ok(edge_key(10))
        );

        let foreign_namespace = GraphNamespace::fresh().expect("foreign namespace");
        let foreign_key = foreign_namespace.edge_key(10);
        assert_eq!(
            compacted.base.local_edge_id_for_key(foreign_key),
            Err(GraphError::ForeignGraphNamespace)
        );
    }

    #[test]
    fn corrupt_base_to_catalog_mapping_fails_closed_before_key_resolution() {
        let graph = fixture();
        let base = SegmentedCsr::from_scalar_graph(7, &graph, 2).expect("CSR builds");
        let handle = base
            .local_edge_id_for_key(edge_key(10))
            .expect("local edge handle");
        let mut corrupted_mapping = base.local_to_catalog.clone();
        corrupted_mapping[handle.local_edge_id.0 as usize] = CatalogEntryId(u32::MAX);
        assert_eq!(
            base.resolve_local_edge_id_with_mapping(
                handle.local_edge_id,
                &corrupted_mapping,
                &base.catalog_to_local,
            ),
            Err(GraphError::CorruptEdgeCatalog)
        );
    }

    #[test]
    fn scalar_oracle_and_segmented_csr_have_identical_bounded_reachability() {
        let graph = fixture();
        let csr = SegmentedCsr::from_scalar_graph(1, &graph, 2).expect("CSR builds");
        let base = Arc::new(csr);
        let empty_journal = DeltaJournal::empty_for_base(&base).expect("empty journal IDs");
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
        assert_eq!(
            base.estimated_delta_bytes(),
            std::mem::size_of::<JournalBranch>()
        );
    }

    #[test]
    fn delta_add_payload_has_one_journal_owner_and_a_small_key_index() {
        let graph = fixture();
        let base = generation(&graph, 2, 8);
        let changed = base
            .with_delta(DeltaRecord::add(1, edge(20, 2, 5, 1)))
            .expect("delta add fits the byte budget");
        let expected = 2 * std::mem::size_of::<JournalBranch>()
            + std::mem::size_of::<DeltaEntry>()
            + std::mem::size_of::<(VertexKey, usize)>()
            + std::mem::size_of::<(EdgeKey, usize)>();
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
        let retired_base_entry = removed_base_edge
            .base
            .edge_catalog
            .entries
            .iter()
            .find(|entry| entry.key == edge_key(10))
            .expect("retired base key remains in the canonical catalog");
        assert_eq!(retired_base_entry.lifecycle, EdgeCatalogLifecycle::Retired);
        assert_eq!(retired_base_entry.source, Some(vertex(1)));
        assert!(removed_base_edge.base.edge_was_ever_used(edge_key(10)));
        assert_eq!(removed_base_edge.base.base_edge_source(edge_key(10)), None);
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
        let retired_added_entry = added_then_removed
            .base
            .edge_catalog
            .entries
            .iter()
            .find(|entry| entry.key == edge_key(20))
            .expect("retired delta key remains in the canonical catalog");
        assert_eq!(retired_added_entry.lifecycle, EdgeCatalogLifecycle::Retired);
        assert_eq!(retired_added_entry.source, Some(vertex(2)));
        assert!(added_then_removed.base.edge_was_ever_used(edge_key(20)));
        assert_eq!(added_then_removed.base.base_edge_source(edge_key(20)), None);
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

        let empty_journal = DeltaJournal::empty_for_base(&base).expect("empty journal IDs");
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
    fn replay_restores_sealed_prefix_and_preserves_lineage_after_publish() {
        let namespace = GraphNamespace::fresh().expect("fresh store namespace");
        let graph = fixture_in(namespace.clone());
        let store =
            GraphStore::new(generation(&graph, 2, 128)).expect("fresh graph namespace store");
        let root_pin = store.pin().expect("root reader pin");
        let mut builder = root_pin
            .generation()
            .fork_candidate()
            .expect("one exclusive writer branch");

        // The publish boundary seals the final full tail, producing two chunks.
        for sequence in 1..=64_u64 {
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge_in(&namespace, 1_000 + u128::from(sequence), 1, 5, 7),
                ))
                .expect("bounded append succeeds");
        }
        let candidate = builder.finish();
        let lineage_before_publish = candidate.delta.journal_lineage_id.clone();
        store
            .publish(root_pin.generation().version(), candidate)
            .expect("sealed-prefix candidate publishes");

        let published_pin = store.pin().expect("published reader pin");
        let journal = published_pin.generation().journal();
        assert_eq!(journal.len(), 64);
        assert_eq!(journal.last_sequence, 64);
        assert_eq!(journal.chunk_count, 2);
        assert!(journal.tail.records.is_empty());
        assert_eq!(journal.journal_lineage_id, lineage_before_publish);

        let exact_base = Arc::clone(&published_pin.generation().base);
        let recovered = GraphGeneration::replay(
            Arc::clone(&exact_base),
            &journal,
            DeltaBudget::new(128, 65_536),
        )
        .expect("sealed-prefix-only replay restores the sequence frontier");
        assert_eq!(recovered.delta.last_sequence, 64);
        assert_eq!(
            recovered.journal().journal_lineage_id,
            journal.journal_lineage_id
        );
        assert_eq!(
            recovered.to_scalar_graph().expect("recovered scalar"),
            published_pin
                .generation()
                .to_scalar_graph()
                .expect("published scalar")
        );

        let reexported = recovered.journal();
        let replayed_again = GraphGeneration::replay(
            Arc::clone(&exact_base),
            &reexported,
            DeltaBudget::new(128, 65_536),
        )
        .expect("replay-export-replay preserves journal lineage");
        assert_eq!(
            replayed_again.journal().journal_lineage_id,
            journal.journal_lineage_id
        );
        assert_eq!(
            replayed_again
                .to_scalar_graph()
                .expect("second replay scalar"),
            recovered.to_scalar_graph().expect("first replay scalar")
        );

        let compacted = recovered.compact().expect("compaction creates new base");
        let compacted_journal = compacted.journal();
        assert_ne!(
            compacted_journal.journal_lineage_id, journal.journal_lineage_id,
            "compaction starts a new base-anchored journal lineage"
        );
        assert!(compacted_journal.is_empty());
        assert_eq!(compacted_journal.last_sequence, 0);
        assert_eq!(
            GraphGeneration::replay(
                Arc::clone(&compacted.base),
                &journal,
                DeltaBudget::new(128, 65_536),
            ),
            Err(GraphError::ReplayBaseMismatch),
            "old-base journal cannot replay against the compacted base"
        );
        assert!(
            GraphGeneration::replay(
                Arc::clone(&compacted.base),
                &compacted_journal,
                DeltaBudget::new(128, 65_536),
            )
            .is_ok()
        );
    }

    #[test]
    fn replay_restores_sealed_prefix_before_replaying_nonempty_tail() {
        let graph = fixture();
        let root = generation(&graph, 2, 128);
        let mut builder = root.fork_candidate().expect("one exclusive writer branch");
        for sequence in 1..=65_u64 {
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge(2_000 + u128::from(sequence), 2, 5, 8),
                ))
                .expect("bounded append succeeds");
        }
        let online = builder.finish();
        assert_eq!(online.delta.chunk_count, 2);
        assert_eq!(online.delta.tail.records.len(), 1);
        assert_eq!(online.delta.last_sequence, 65);

        let base = Arc::clone(&online.base);
        let journal = online.journal();
        let recovered =
            GraphGeneration::replay(Arc::clone(&base), &journal, DeltaBudget::new(128, 65_536))
                .expect("tail is applied after the reconstructed sealed prefix");
        assert_eq!(recovered.delta.last_sequence, 65);
        assert_eq!(
            recovered.journal().journal_lineage_id,
            journal.journal_lineage_id
        );
        assert_eq!(
            recovered.to_scalar_graph().expect("recovered scalar"),
            online.to_scalar_graph().expect("online scalar")
        );
    }

    #[test]
    fn sibling_branches_have_distinct_prefixes_and_reject_cross_spliced_tails() {
        let graph = fixture();
        let root = generation(&graph, 2, 128);
        let base = Arc::clone(&root.base);
        let branch_a = root
            .with_delta(DeltaRecord::add(1, edge(4_000, 2, 5, 1)))
            .expect("branch A append");
        let branch_b = root
            .with_delta(DeltaRecord::add(1, edge(4_001, 2, 5, 1)))
            .expect("branch B append");

        let journal_a = branch_a.journal();
        let journal_b = branch_b.journal();
        assert_eq!(journal_a.journal_lineage_id, journal_b.journal_lineage_id);
        assert_ne!(journal_a.branch.id, journal_b.branch.id);
        assert_ne!(journal_a.prefix_id, journal_b.prefix_id);
        assert_ne!(journal_a.prefix_digest, journal_b.prefix_digest);

        let recovered_a =
            GraphGeneration::replay(Arc::clone(&base), &journal_a, DeltaBudget::new(128, 65_536))
                .expect("branch A replays on its exact root");
        let recovered_b =
            GraphGeneration::replay(Arc::clone(&base), &journal_b, DeltaBudget::new(128, 65_536))
                .expect("branch B replays on its exact root");
        assert_eq!(
            recovered_a.to_scalar_graph().expect("A scalar"),
            branch_a.to_scalar_graph().expect("A online")
        );
        assert_eq!(
            recovered_b.to_scalar_graph().expect("B scalar"),
            branch_b.to_scalar_graph().expect("B online")
        );

        let mut cross_spliced_tail = journal_a.clone();
        cross_spliced_tail.tail = journal_b.tail.clone();
        assert_eq!(
            GraphGeneration::replay(
                Arc::clone(&base),
                &cross_spliced_tail,
                DeltaBudget::new(128, 65_536),
            ),
            Err(GraphError::ReplayPrefixDigestMismatch),
            "same lineage and sequence cannot make a sibling tail interchangeable"
        );

        let mut tampered_tail = journal_a.clone();
        tampered_tail.tail.records[0].record.mutation = DeltaMutation::Add(edge(4_002, 2, 5, 1));
        assert_eq!(
            GraphGeneration::replay(
                Arc::clone(&base),
                &tampered_tail,
                DeltaBudget::new(128, 65_536),
            ),
            Err(GraphError::ReplayPrefixDigestMismatch),
            "changing the mutation while retaining the old prefix digest is rejected"
        );

        let mut wrong_fork_anchor = journal_a.clone();
        let mut child = (*journal_a.branch).clone();
        child.fork_parent_prefix_id = Some(JournalPrefixId::fresh().expect("unique prefix ID"));
        wrong_fork_anchor.branch = Arc::new(child);
        assert_eq!(
            GraphGeneration::replay(
                Arc::clone(&base),
                &wrong_fork_anchor,
                DeltaBudget::new(128, 65_536),
            ),
            Err(GraphError::ReplayBranchMismatch),
            "a fork must name the exact prefix of its parent"
        );
    }

    #[test]
    fn sibling_sealed_chunks_cannot_be_cross_spliced() {
        let graph = fixture();
        let root = generation(&graph, 2, 128);
        let base = Arc::clone(&root.base);
        let mut builder_a = root.fork_candidate().expect("exclusive branch A writer");
        let mut builder_b = root.fork_candidate().expect("exclusive branch B writer");
        for sequence in 1..=33_u64 {
            builder_a
                .append(DeltaRecord::add(
                    sequence,
                    edge(5_000 + u128::from(sequence), 2, 5, 2),
                ))
                .expect("branch A bounded append");
            builder_b
                .append(DeltaRecord::add(
                    sequence,
                    edge(6_000 + u128::from(sequence), 2, 5, 3),
                ))
                .expect("branch B bounded append");
        }
        let branch_a = builder_a.finish();
        let branch_b = builder_b.finish();

        let journal_a = branch_a.journal();
        let journal_b = branch_b.journal();
        assert_eq!(journal_a.chunk_count, 1);
        assert_eq!(journal_b.chunk_count, 1);
        assert_eq!(journal_a.last_sequence, 33);
        assert_eq!(journal_b.last_sequence, 33);
        assert_ne!(journal_a.branch.id, journal_b.branch.id);

        assert!(
            GraphGeneration::replay(Arc::clone(&base), &journal_a, DeltaBudget::new(128, 65_536),)
                .is_ok()
        );
        assert!(
            GraphGeneration::replay(Arc::clone(&base), &journal_b, DeltaBudget::new(128, 65_536),)
                .is_ok()
        );

        let mut cross_spliced_chunks = journal_a.clone();
        cross_spliced_chunks.chunk_root = journal_b.chunk_root.clone();
        assert_eq!(
            GraphGeneration::replay(
                Arc::clone(&base),
                &cross_spliced_chunks,
                DeltaBudget::new(128, 65_536),
            ),
            Err(GraphError::ReplayPrefixMismatch),
            "same base, lineage and sequence cannot cross-splice sibling chunks"
        );
    }

    #[test]
    fn explicit_fork_candidate_separates_siblings_of_an_unpublished_parent() {
        let graph = fixture();
        let root = generation(&graph, 2, 128);
        let base = Arc::clone(&root.base);
        let shared_parent = root
            .with_delta(DeltaRecord::add(1, edge(7_000, 2, 5, 1)))
            .expect("shared uncommitted parent");

        let mut builder_a = shared_parent
            .fork_candidate()
            .expect("exclusive branch A builder");
        builder_a
            .append(DeltaRecord::add(2, edge(7_001, 2, 5, 2)))
            .expect("branch A suffix");
        let candidate_a = builder_a.finish();
        let mut builder_b = shared_parent
            .fork_candidate()
            .expect("exclusive branch B builder");
        builder_b
            .append(DeltaRecord::add(2, edge(7_002, 2, 5, 3)))
            .expect("branch B suffix");
        let candidate_b = builder_b.finish();
        let journal_a = candidate_a.journal();
        let journal_b = candidate_b.journal();

        assert_eq!(journal_a.last_sequence, 2);
        assert_eq!(journal_b.last_sequence, 2);
        assert_eq!(journal_a.journal_lineage_id, journal_b.journal_lineage_id);
        assert_ne!(journal_a.branch.id, journal_b.branch.id);
        assert_ne!(journal_a.prefix_id, journal_b.prefix_id);

        for (journal, expected) in [
            (
                &journal_a,
                candidate_a.to_scalar_graph().expect("A expected"),
            ),
            (
                &journal_b,
                candidate_b.to_scalar_graph().expect("B expected"),
            ),
        ] {
            let recovered =
                GraphGeneration::replay(Arc::clone(&base), journal, DeltaBudget::new(128, 65_536))
                    .expect("forked candidate replays from exact parent prefix");
            assert_eq!(recovered.to_scalar_graph().expect("recovered"), expected);
        }

        let mut cross_spliced = journal_a.clone();
        cross_spliced.tail = journal_b.tail.clone();
        assert_eq!(
            GraphGeneration::replay(
                Arc::clone(&base),
                &cross_spliced,
                DeltaBudget::new(128, 65_536),
            ),
            Err(GraphError::ReplayPrefixDigestMismatch)
        );
    }

    #[test]
    fn independent_with_delta_calls_from_one_unpublished_parent_auto_fork() {
        let graph = fixture();
        let root = generation(&graph, 2, 128);
        let base = Arc::clone(&root.base);
        let parent = root
            .with_delta(DeltaRecord::add(1, edge(7_500, 2, 5, 1)))
            .expect("shared immutable parent candidate");

        let child_a = parent
            .with_delta(DeltaRecord::add(2, edge(7_501, 2, 5, 2)))
            .expect("independent writer A auto-forks");
        let child_b = parent
            .with_delta(DeltaRecord::add(2, edge(7_502, 2, 5, 3)))
            .expect("independent writer B auto-forks");

        let journal_a = child_a.journal();
        let journal_b = child_b.journal();
        assert_eq!(journal_a.last_sequence, 2);
        assert_eq!(journal_b.last_sequence, 2);
        assert_ne!(journal_a.branch.id, journal_b.branch.id);
        assert_eq!(journal_a.branch.fork_sequence, 1);
        assert_eq!(journal_b.branch.fork_sequence, 1);
        assert_eq!(
            journal_a.branch.fork_parent_prefix_id,
            Some(parent.journal().prefix_id)
        );
        assert_eq!(
            journal_b.branch.fork_parent_prefix_digest,
            Some(parent.journal().prefix_digest)
        );

        for (journal, expected) in [
            (&journal_a, child_a.to_scalar_graph().expect("A expected")),
            (&journal_b, child_b.to_scalar_graph().expect("B expected")),
        ] {
            let recovered =
                GraphGeneration::replay(Arc::clone(&base), journal, DeltaBudget::new(128, 65_536))
                    .expect("auto-forked immutable child replays");
            assert_eq!(recovered.to_scalar_graph().expect("recovered"), expected);
        }
    }

    #[test]
    fn base_snapshot_digest_binds_exact_csr_content_not_only_base_id_or_generation() {
        let namespace = GraphNamespace::fresh().expect("fresh content namespace");
        let graph_a = fixture_in(namespace.clone());
        let mut graph_b = graph_a.clone();
        graph_b
            .edges
            .get_mut(&namespace.edge_key(10))
            .expect("existing edge")
            .relation_code = 77;

        let base_a = SegmentedCsr::from_scalar_graph(10, &graph_a, 2).expect("base A");
        let base_a_copy = SegmentedCsr::from_scalar_graph(10, &graph_a, 2).expect("base A copy");
        let base_b = SegmentedCsr::from_scalar_graph(10, &graph_b, 2).expect("base B");

        assert_ne!(base_a.base_identity, base_a_copy.base_identity);
        assert_eq!(
            base_a.base_snapshot_digest,
            base_a_copy.base_snapshot_digest
        );
        assert_ne!(base_a.base_snapshot_digest, base_b.base_snapshot_digest);

        let different_generation = canonical_base_snapshot_digest(
            base_a.base_generation + 1,
            base_a.segment_vertex_limit,
            base_a.graph_namespace_id,
            &base_a.vertex_keys,
            &base_a
                .all_edges()
                .expect("base edges")
                .into_iter()
                .map(|edge| (base_a.vertex_ordinals[&edge.source], edge))
                .collect::<Vec<_>>(),
            &base_a.edge_catalog.entries,
        )
        .expect("generation-bound digest");
        assert_ne!(different_generation, base_a.base_snapshot_digest);

        let different_segment_layout = canonical_base_snapshot_digest(
            base_a.base_generation,
            base_a.segment_vertex_limit + 1,
            base_a.graph_namespace_id,
            &base_a.vertex_keys,
            &base_a
                .all_edges()
                .expect("base edges")
                .into_iter()
                .map(|edge| (base_a.vertex_ordinals[&edge.source], edge))
                .collect::<Vec<_>>(),
            &base_a.edge_catalog.entries,
        )
        .expect("layout-bound digest");
        assert_ne!(different_segment_layout, base_a.base_snapshot_digest);

        let mut extra_retired_key = base_a.edge_catalog.entries.clone();
        extra_retired_key.push(EdgeCatalogEntry {
            key: namespace.edge_key(0xfeed),
            source: None,
            lifecycle: EdgeCatalogLifecycle::Retired,
        });
        extra_retired_key.sort_by_key(|entry| entry.key);
        let different_retirement_history = canonical_base_snapshot_digest(
            base_a.base_generation,
            base_a.segment_vertex_limit,
            base_a.graph_namespace_id,
            &base_a.vertex_keys,
            &base_a
                .all_edges()
                .expect("base edges")
                .into_iter()
                .map(|edge| (base_a.vertex_ordinals[&edge.source], edge))
                .collect::<Vec<_>>(),
            &extra_retired_key,
        )
        .expect("retirement-history-bound digest");
        assert_ne!(different_retirement_history, base_a.base_snapshot_digest);

        let lineage = JournalLineageId::fresh().expect("lineage ID");
        let branch = JournalBranch::root().expect("root branch");
        let root_prefix_id = JournalPrefixId::fresh().expect("root prefix ID");
        let root_a = prefix_root_digest(
            base_a.graph_namespace_id,
            &base_a.base_identity,
            &root_prefix_id,
            base_a.base_snapshot_digest,
            base_a.base_generation,
            &lineage,
            &branch.id,
        );
        let root_b = prefix_root_digest(
            base_b.graph_namespace_id,
            &base_b.base_identity,
            &root_prefix_id,
            base_b.base_snapshot_digest,
            base_b.base_generation,
            &lineage,
            &branch.id,
        );
        assert_ne!(root_a, root_b);
        let another_root_prefix_id = JournalPrefixId::fresh().expect("another root prefix ID");
        let root_with_other_prefix = prefix_root_digest(
            base_a.graph_namespace_id,
            &base_a.base_identity,
            &another_root_prefix_id,
            base_a.base_snapshot_digest,
            base_a.base_generation,
            &lineage,
            &branch.id,
        );
        assert_ne!(root_a, root_with_other_prefix);
    }

    #[test]
    fn empty_fork_remains_draft_and_cannot_be_published_as_a_head() {
        let namespace = GraphNamespace::fresh().expect("fresh store namespace");
        let graph = fixture_in(namespace);
        let store = GraphStore::new(generation(&graph, 2, 8)).expect("fresh store");
        let pin = store.pin().expect("root pin");
        assert_eq!(
            pin.generation().journal_head_state,
            JournalHeadState::PublishedHead
        );

        let empty_builder = pin
            .generation()
            .fork_candidate()
            .expect("empty child branch is an explicit draft");
        assert_eq!(
            empty_builder.candidate().journal_head_state,
            JournalHeadState::DraftCandidate
        );
        assert_eq!(empty_builder.candidate().journal().len(), 0);
        assert_eq!(empty_builder.candidate().journal().last_sequence, 0);
        assert_ne!(
            empty_builder.candidate().delta.branch.id,
            pin.generation().delta.branch.id,
            "even an empty draft is not the committed parent branch"
        );
        let empty_journal = empty_builder.candidate().journal();
        let empty_replay = GraphGeneration::replay(
            Arc::clone(&empty_builder.candidate().base),
            &empty_journal,
            DeltaBudget::new(8, 4096),
        )
        .expect("empty child branch replays at its exact fork anchor");
        assert_eq!(empty_replay.delta_len(), 0);
        assert_eq!(empty_replay.delta.branch.id, empty_journal.branch.id);
        assert_eq!(
            empty_replay.journal_head_state,
            JournalHeadState::DetachedReplay
        );
        let empty_child = empty_builder.finish();

        assert_eq!(
            store.publish(pin.generation().version(), empty_child),
            Err(GraphError::InvalidCandidateGeneration {
                expected: 2,
                actual: 1,
            }),
            "an empty fork cannot masquerade as a new committed head"
        );
        assert_eq!(
            store
                .pin()
                .expect("unchanged root")
                .generation()
                .journal_head_state,
            JournalHeadState::PublishedHead
        );
        assert_eq!(
            store
                .pin()
                .expect("unchanged version")
                .generation()
                .version(),
            1
        );
    }

    #[test]
    fn fork_budget_is_reserved_before_sealing_or_allocating_a_child_branch() {
        let namespace = GraphNamespace::fresh().expect("fresh namespace");
        let graph = fixture_in(namespace.clone());
        let per_entry = std::mem::size_of::<DeltaEntry>()
            + std::mem::size_of::<(VertexKey, usize)>()
            + std::mem::size_of::<(EdgeKey, usize)>();
        let two_branches_and_tail = 2 * std::mem::size_of::<JournalBranch>() + 32 * per_entry;
        let max_bytes = two_branches_and_tail
            + std::mem::size_of::<DeltaChunk>()
            + std::mem::size_of::<JournalBranch>()
            - 1;
        let root =
            GraphGeneration::from_scalar_graph(1, &graph, 2, DeltaBudget::new(128, max_bytes))
                .expect("root with exact admission ceiling");
        let mut builder = root
            .fork_candidate()
            .expect("one exclusive branch for the batch");
        for sequence in 1..=32_u64 {
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge_in(&namespace, 8_000 + u128::from(sequence), 2, 5, 6),
                ))
                .expect("32-entry draft fits before a fork");
        }
        let candidate = builder.finish();
        assert_eq!(candidate.delta.chunk_count, 0);
        assert_eq!(candidate.delta.tail.records.len(), 32);
        let before = candidate.clone();
        assert!(
            matches!(
                candidate.fork_candidate(),
                Err(GraphError::DeltaOverlayBytesExceeded { max_bytes: actual })
                    if actual == max_bytes
            ),
            "the child branch and chunk header exceed the budget"
        );
        assert_eq!(
            candidate, before,
            "failed fork leaves parent byte/logically unchanged"
        );
        assert_eq!(
            candidate.delta.chunk_count, 0,
            "failed preflight must not seal the tail"
        );
        assert_eq!(candidate.delta.tail.records.len(), 32);
    }

    #[test]
    fn replay_rejects_duplicate_prefix_ids_even_when_sequence_is_contiguous() {
        let graph = fixture();
        let base = Arc::new(SegmentedCsr::from_scalar_graph(1, &graph, 2).expect("base"));
        let empty = DeltaJournal::empty_for_base(&base).expect("empty journal");
        let mut online =
            GraphGeneration::replay(Arc::clone(&base), &empty, DeltaBudget::new(8, 4096))
                .expect("empty replay");
        let mut builder = online.fork_candidate().expect("single writer branch");
        builder
            .append(DeltaRecord::add(1, edge(8_500, 2, 5, 1)))
            .expect("first append");
        builder
            .append(DeltaRecord::add(2, edge(8_501, 2, 5, 1)))
            .expect("second append");
        online = builder.finish();
        let mut journal = online.journal();
        journal.tail.records[1].prefix_id = journal.tail.records[0].prefix_id;

        assert_eq!(
            GraphGeneration::replay(Arc::clone(&base), &journal, DeltaBudget::new(8, 4096)),
            Err(GraphError::ReplayPrefixMismatch),
            "every prefix node must be unique within one branch"
        );
    }

    #[test]
    fn sequence_overflow_rejects_without_mutating_the_generation() {
        let graph = fixture();
        let mut generation = generation(&graph, 2, 8);
        generation.delta.last_sequence = u64::MAX;
        let before = generation.clone();
        assert_eq!(
            generation.with_delta(DeltaRecord::add(0, edge(8_600, 2, 5, 1))),
            Err(GraphError::GenerationOverflow)
        );
        assert_eq!(generation, before);
    }

    #[test]
    fn branch_depth_is_bounded_even_when_no_operations_are_appended() {
        let graph = fixture();
        let mut current = generation(&graph, 2, 1_000_000);
        for expected_depth in 2..=DELTA_MAX_BRANCH_DEPTH {
            let builder = current
                .fork_candidate()
                .expect("branch below configured depth limit");
            let candidate = builder.finish();
            assert_eq!(candidate.delta.branch.depth, expected_depth);
            current = candidate;
        }

        assert_eq!(
            current.fork_candidate().err(),
            Some(GraphError::DeltaBranchChainFull {
                max_branches: DELTA_MAX_BRANCH_DEPTH,
            }),
            "the next empty fork is rejected before creating another DAG node"
        );
        assert_eq!(current.delta.branch.depth, DELTA_MAX_BRANCH_DEPTH);
        assert_eq!(current.delta.last_sequence, 0);
    }

    #[test]
    fn replay_walks_multiple_empty_intermediate_branches_before_leaf_tail() {
        let graph = fixture();
        let root = generation(&graph, 2, 128);
        let base = Arc::clone(&root.base);
        let first = root
            .with_delta(DeltaRecord::add(1, edge(8_700, 2, 5, 1)))
            .expect("first branch operation");
        let empty_builder_a = first
            .fork_candidate()
            .expect("first empty intermediate branch");
        let empty_a = empty_builder_a.finish();
        let empty_builder_b = empty_a
            .fork_candidate()
            .expect("second empty intermediate branch");
        let mut leaf_builder = empty_builder_b
            .finish()
            .fork_candidate()
            .expect("leaf branch after two empty intermediates");
        leaf_builder
            .append(DeltaRecord::add(2, edge(8_701, 3, 5, 2)))
            .expect("leaf tail operation");
        let leaf = leaf_builder.finish();

        let branch_path = ordered_branch_path(&leaf.delta.branch).expect("complete branch path");
        assert_eq!(branch_path.len(), 5);
        assert_eq!(branch_path[1].fork_sequence, 0);
        assert_eq!(branch_path[2].fork_sequence, 1);
        assert_eq!(branch_path[3].fork_sequence, 1);
        assert_eq!(branch_path[4].fork_sequence, 1);

        let journal = leaf.journal();
        let recovered =
            GraphGeneration::replay(Arc::clone(&base), &journal, DeltaBudget::new(128, 65_536))
                .expect("replay traverses all empty forks in order");
        assert_eq!(recovered.delta.branch.id, leaf.delta.branch.id);
        assert_eq!(
            recovered.to_scalar_graph().expect("recovered scalar"),
            leaf.to_scalar_graph().expect("leaf scalar")
        );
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
        let namespace = GraphNamespace::fresh().expect("fresh store namespace");
        let graph = fixture_in(namespace.clone());
        let store = GraphStore::new(generation(&graph, 2, 8)).expect("fresh graph namespace store");
        let old_pin = store.pin().expect("old reader pin");
        let candidate = old_pin
            .generation()
            .with_delta(DeltaRecord::remove(1, namespace.edge_key(10)))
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
                .contains_edge(namespace.edge_key(10))
        );

        let new_pin = store.pin().expect("new reader pin");
        assert_eq!(new_pin.generation().version(), 3);
        assert!(
            !new_pin
                .generation()
                .to_scalar_graph()
                .expect("new graph")
                .contains_edge(namespace.edge_key(10))
        );

        let next_candidate = new_pin
            .generation()
            .with_delta(DeltaRecord::add(1, edge_in(&namespace, 30, 4, 5, 7)))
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
        let namespace = GraphNamespace::fresh().expect("fresh store namespace");
        let graph = fixture_in(namespace.clone());
        let store = Arc::new(
            GraphStore::new(generation(&graph, 2, 8)).expect("fresh graph namespace store"),
        );
        let barrier = Arc::new(Barrier::new(2));
        let mut workers = Vec::new();

        for edge_id in [30_u128, 31_u128] {
            let store = Arc::clone(&store);
            let barrier = Arc::clone(&barrier);
            let namespace = namespace.clone();
            workers.push(thread::spawn(move || {
                let pin = store.pin().expect("pin current head");
                let candidate = pin
                    .generation()
                    .with_delta(DeltaRecord::add(1, edge_in(&namespace, edge_id, 4, 5, 7)))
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
        let namespace = GraphNamespace::fresh().expect("fresh store namespace");
        let graph = fixture_in(namespace.clone());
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
            .with_delta(DeltaRecord::add(1, edge_in(&namespace, 100, 4, 5, 7)))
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
            .with_delta(DeltaRecord::add(1, edge_in(&namespace, 101, 4, 5, 7)))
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
        let journal = DeltaJournal::empty_for_base(&base_a).expect("empty journal IDs");

        let other_namespace = GraphNamespace::fresh().expect("second graph namespace");
        let other_graph = ScalarGraph::new(
            other_namespace.clone(),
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
                graph
                    .edges
                    .values()
                    .map(|edge| (edge.key, edge.source))
                    .collect(),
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
        let mut gap_journal = DeltaJournal::empty_for_base(&gap_base).expect("empty journal IDs");
        gap_journal.tail.records.push(DeltaEntry {
            record: DeltaRecord::add(2, edge(90, 2, 5, 1)),
            source: vertex(2),
            prefix_id: JournalPrefixId::fresh().expect("unique prefix ID"),
            prefix_digest: PrefixDigest([0; 32]),
        });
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
        let original_raw_keys = original
            .edge_catalog
            .entries
            .iter()
            .map(|entry| entry.key.as_u128())
            .collect::<BTreeSet<_>>();
        let imported_raw_keys = imported_again
            .edge_catalog
            .entries
            .iter()
            .map(|entry| entry.key.as_u128())
            .collect::<BTreeSet<_>>();
        assert_eq!(original_raw_keys, imported_raw_keys);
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
        let root = generation(&graph, 2, 128);
        let mut builder = root.fork_candidate().expect("one exclusive writer branch");
        let mut first_root = None;

        for sequence in 1_u64..=65 {
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge(100 + u128::from(sequence), 1, 5, sequence as u16),
                ))
                .expect("bounded append succeeds");
            if sequence == 33 {
                first_root = builder.candidate().delta.chunk_root.clone();
            }
        }
        let current = builder.finish();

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
        let root = generation(&graph, 2, 64);
        let mut builder = root.fork_candidate().expect("one exclusive writer branch");
        for sequence in 1_u64..=33 {
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge(100 + u128::from(sequence), 1, 5, sequence as u16),
                ))
                .expect("bounded append succeeds");
        }
        let current = builder.finish();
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
        let flow = changed
            .for_each_outgoing(vertex(1), &mut |edge| {
                streamed.push((edge.key, edge.target));
                ControlFlow::Continue(())
            })
            .expect("streamed row");
        assert_eq!(flow, ControlFlow::Continue(()));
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
            let empty_journal = DeltaJournal::empty_for_base(&base).expect("empty journal IDs");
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
