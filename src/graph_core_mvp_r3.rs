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
use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::num::NonZeroU64;
use std::ops::ControlFlow;
use std::ptr::NonNull;
use std::slice;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

// Each identity domain owns a process-local checked sequence. These IDs are
// process-incarnation-local and are never persisted by this in-memory candidate.
// Numeric values may overlap across domains; callers must preserve the Rust
// type/composite scope and must not infer cross-domain chronology. Any future durable
// journal must either restore every domain's high-water mark or include a non-repeating
// issuer/process-incarnation identity in its versioned wire contract; raw IDs alone
// are not restart-safe. Physical counter padding is deferred until target-equivalent
// profiling demonstrates a repeatable cross-domain false-sharing cost.
static NEXT_GRAPH_NAMESPACE_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_BASE_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_JOURNAL_LINEAGE_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_JOURNAL_BRANCH_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_JOURNAL_PREFIX_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_CHUNK_ID: AtomicU64 = AtomicU64::new(1);
static NEXT_CATALOG_ID: AtomicU64 = AtomicU64::new(1);

/// Consume one value from one checked monotonic ID stream.
///
/// Each typed graph identity owns a separate stream. Equal numeric values across
/// wrappers are valid and must never be treated as equal heterogeneous identities.
/// `u64::MAX` is deliberately reserved as the exhausted sentinel: issuing
/// `u64::MAX - 1` advances the counter to `u64::MAX`, after which every call
/// fails without wrapping to zero or reusing an earlier identity. The update
/// must remain one atomic read-modify-write; Relaxed ordering is sufficient
/// because this counter establishes uniqueness, not object publication order.
fn take_monotonic_id(next: &AtomicU64) -> Result<NonZeroU64, ()> {
    let value = next
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
            current.checked_add(1)
        })
        .map_err(|_| ())?;
    NonZeroU64::new(value).ok_or(())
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
    ($vis:vis $name:ident, $counter:ident) => {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        $vis struct $name(NonZeroU64);

        impl $name {
            /// Construct this exact typed wrapper from its own monotonic domain.
            /// Tests pass an isolated counter; production fresh() binds the dedicated static.
            fn from_counter(next: &AtomicU64) -> Result<Self, GraphError> {
                let value = take_monotonic_id(next)
                    .map_err(|_| GraphError::JournalIdentityExhausted)?;
                Ok(Self(value))
            }

            fn fresh() -> Result<Self, GraphError> {
                Self::from_counter(&$counter)
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "([opaque])"))
            }
        }
    };
}

monotonic_identity!(pub BaseId, NEXT_BASE_ID);
monotonic_identity!(JournalLineageId, NEXT_JOURNAL_LINEAGE_ID);
monotonic_identity!(JournalBranchId, NEXT_JOURNAL_BRANCH_ID);
monotonic_identity!(JournalPrefixId, NEXT_JOURNAL_PREFIX_ID);
monotonic_identity!(ChunkId, NEXT_CHUNK_ID);
monotonic_identity!(CatalogId, NEXT_CATALOG_ID);

/// Allocate the CSR base identity after admission but before CSR payload vectors are built.
/// The test hook models identity exhaustion without mutating the process-global ID
/// counter or interfering with parallel tests.
fn fresh_csr_base_id() -> Result<BaseId, GraphError> {
    #[cfg(test)]
    CSR_BASE_ID_REQUESTS.with(|count| count.set(count.get().saturating_add(1)));
    #[cfg(test)]
    if FAIL_NEXT_CSR_BASE_ID.with(|fail| fail.replace(false)) {
        return Err(GraphError::JournalIdentityExhausted);
    }
    BaseId::fresh()
}

/// Allocate the catalog identity after admission and before CSR payload construction.
fn fresh_csr_catalog_id() -> Result<CatalogId, GraphError> {
    #[cfg(test)]
    CSR_CATALOG_ID_REQUESTS.with(|count| count.set(count.get().saturating_add(1)));
    #[cfg(test)]
    if FAIL_NEXT_CSR_CATALOG_ID.with(|fail| fail.replace(false)) {
        return Err(GraphError::JournalIdentityExhausted);
    }
    CatalogId::fresh()
}

/// Process-local application admission dimensions.
///
/// retained_bytes is a requested/logically-accounted capacity measure: fixed
/// owner layouts plus collection capacity() * size_of::<T>() where available.
/// It is not allocator usable-size, committed/resident pages, RSS, swap, or
/// cgroup usage. Allocator metadata, fragmentation and size-class rounding can
/// make physical process consumption larger. A physical hard limit/telemetry
/// backend must be implemented and verified separately.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResourceVector {
    /// Application-accounted retained layout/capacity bytes; not physical RSS.
    pub retained_bytes: u64,
    pub live_branches: u64,
    pub prefix_nodes: u64,
    pub active_builders: u64,
    pub live_bases: u64,
    pub replay_candidates: u64,
    pub compaction_candidates: u64,
    pub sealed_chunks: u64,
    /// Number of live reservation/allocation registry handles maintained by the governor.
    /// This is a bounded control-plane count, not an exact allocator-byte estimate.
    pub ledger_records: u64,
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
            compaction_candidates: self
                .compaction_candidates
                .checked_add(rhs.compaction_candidates)?,
            sealed_chunks: self.sealed_chunks.checked_add(rhs.sealed_chunks)?,
            ledger_records: self.ledger_records.checked_add(rhs.ledger_records)?,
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
            compaction_candidates: self
                .compaction_candidates
                .checked_sub(rhs.compaction_candidates)?,
            sealed_chunks: self.sealed_chunks.checked_sub(rhs.sealed_chunks)?,
            ledger_records: self.ledger_records.checked_sub(rhs.ledger_records)?,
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
            (
                "compaction_candidates",
                self.compaction_candidates,
                limits.compaction_candidates,
            ),
            ("sealed_chunks", self.sealed_chunks, limits.sealed_chunks),
            ("ledger_records", self.ledger_records, limits.ledger_records),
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

/// Snapshot of one process-local governor. used/reserved retain the
/// ResourceVector accounting semantics and must not be interpreted as OS memory
/// measurements or as a multi-process/cgroup aggregate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceSnapshot {
    pub budget_revision: Option<ResourceBudgetRevision>,
    pub used: ResourceVector,
    pub reserved: ResourceVector,
    pub available: Option<ResourceVector>,
    pub poisoned: bool,
}

const RESOURCE_REGISTRY_KIND_BIT: u64 = 1_u64 << 63;
const RESOURCE_REGISTRY_ID_MASK: u64 = RESOURCE_REGISTRY_KIND_BIT - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResourceRegistryKind {
    Reservation,
    Allocation,
}

#[cfg(test)]
std::thread_local! {
    static FAIL_NEXT_RESOURCE_SLOTS_ALLOCATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_NEXT_RESOURCE_REGISTRY_PUBLICATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_NEXT_CSR_BASE_ID: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_NEXT_CSR_CATALOG_ID: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_NEXT_CSR_AFTER_PAYLOAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CSR_BASE_RESERVATION_ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CSR_BASE_ID_REQUESTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CSR_CATALOG_ID_REQUESTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CSR_PAYLOAD_BUILD_ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static COMPACTION_SCRATCH_DROP_PROBES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static RESOURCE_REGISTRY_PRE_ALLOCATION_HOOK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
    static RESOURCE_SLOTS_PRECHARGE_AFTER_DEALLOC: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
    static RESOURCE_SLOTS_ALLOCATOR_EVENTS: std::cell::RefCell<Vec<(&'static str, usize, usize, usize)>> = const { std::cell::RefCell::new(Vec::new()) };
    static RESOURCE_SLOTS_ALLOCATOR_EVENTS_INCOMPLETE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static RESOURCE_GOVERNOR_BENCHMARK_ENABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static RESOURCE_GOVERNOR_LOCK_SAMPLES: std::cell::RefCell<Vec<(u64, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
    static RESOURCE_GOVERNOR_PROBE_SAMPLES: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
    static RESOURCE_GOVERNOR_PENDING_PROBE_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static RESOURCE_GOVERNOR_LOCK_AGGREGATE: std::cell::Cell<(u64, u64, u64)> = const { std::cell::Cell::new((0, 0, 0)) };
}

#[cfg(test)]
fn resource_governor_benchmark_enabled() -> bool {
    RESOURCE_GOVERNOR_BENCHMARK_ENABLED
        .try_with(std::cell::Cell::get)
        .unwrap_or(false)
}

#[cfg(test)]
fn reset_resource_governor_benchmark_tls() {
    let _ = RESOURCE_GOVERNOR_BENCHMARK_ENABLED.try_with(|enabled| enabled.set(false));
    let _ = RESOURCE_GOVERNOR_PENDING_PROBE_COUNT.try_with(|pending| pending.set(0));
    let _ = RESOURCE_GOVERNOR_LOCK_AGGREGATE.try_with(|aggregate| aggregate.set((0, 0, 0)));
    let _ = RESOURCE_GOVERNOR_LOCK_SAMPLES.try_with(|samples| {
        if let Ok(mut samples) = samples.try_borrow_mut() {
            samples.clear();
        }
    });
    let _ = RESOURCE_GOVERNOR_PROBE_SAMPLES.try_with(|samples| {
        if let Ok(mut samples) = samples.try_borrow_mut() {
            samples.clear();
        }
    });
}

#[cfg(test)]
struct ResourceGovernorBenchmarkMetricsGuard {
    active: bool,
}

#[cfg(test)]
impl ResourceGovernorBenchmarkMetricsGuard {
    fn finish(mut self) -> ResourceGovernorBenchmarkMetrics {
        RESOURCE_GOVERNOR_BENCHMARK_ENABLED.with(|enabled| enabled.set(false));
        RESOURCE_GOVERNOR_PENDING_PROBE_COUNT.with(|pending| pending.set(0));
        let locks = RESOURCE_GOVERNOR_LOCK_SAMPLES
            .with(|samples| std::mem::take(&mut *samples.borrow_mut()));
        let probes = RESOURCE_GOVERNOR_PROBE_SAMPLES
            .with(|samples| std::mem::take(&mut *samples.borrow_mut()));
        let aggregate = take_resource_governor_lock_aggregate();
        self.active = false;
        (locks, probes, aggregate)
    }
}

#[cfg(test)]
impl Drop for ResourceGovernorBenchmarkMetricsGuard {
    fn drop(&mut self) {
        if self.active {
            reset_resource_governor_benchmark_tls();
            self.active = false;
        }
    }
}

#[cfg(test)]
fn begin_resource_governor_benchmark_metrics(
    lock_capacity: usize,
    probe_capacity: usize,
) -> ResourceGovernorBenchmarkMetricsGuard {
    assert!(
        !resource_governor_benchmark_enabled(),
        "resource governor benchmark metrics scopes must not nest"
    );
    reset_resource_governor_benchmark_tls();
    RESOURCE_GOVERNOR_LOCK_SAMPLES.with(|samples| {
        samples
            .borrow_mut()
            .try_reserve(lock_capacity)
            .expect("test-only governor lock metrics capacity");
    });
    RESOURCE_GOVERNOR_PROBE_SAMPLES.with(|samples| {
        samples
            .borrow_mut()
            .try_reserve(probe_capacity)
            .expect("test-only registry probe metrics capacity");
    });
    RESOURCE_GOVERNOR_BENCHMARK_ENABLED.with(|enabled| enabled.set(true));
    ResourceGovernorBenchmarkMetricsGuard { active: true }
}

#[cfg(test)]
fn record_resource_registry_probe_count(probes: usize) {
    if resource_governor_benchmark_enabled() {
        RESOURCE_GOVERNOR_PENDING_PROBE_COUNT.with(|pending| pending.set(probes));
    }
}

#[cfg(test)]
fn take_resource_registry_probe_count() -> Option<usize> {
    resource_governor_benchmark_enabled()
        .then(|| RESOURCE_GOVERNOR_PENDING_PROBE_COUNT.with(|pending| pending.replace(0)))
}

#[cfg(test)]
fn record_resource_governor_lock_aggregate(sample: (u64, u64)) {
    let _ = RESOURCE_GOVERNOR_LOCK_AGGREGATE.try_with(|aggregate| {
        let (wait_ns, hold_ns, count) = aggregate.get();
        aggregate.set((
            wait_ns.saturating_add(sample.0),
            hold_ns.saturating_add(sample.1),
            count.saturating_add(1),
        ));
    });
}

#[cfg(test)]
fn record_resource_governor_lock_sample(sample: (u64, u64)) {
    if resource_governor_benchmark_enabled() {
        RESOURCE_GOVERNOR_LOCK_SAMPLES.with(|samples| samples.borrow_mut().push(sample));
        record_resource_governor_lock_aggregate(sample);
    }
}

#[cfg(test)]
fn record_resource_governor_drop_lock_sample(sample: (u64, u64)) {
    if resource_governor_benchmark_enabled() {
        // Attribute timing to the thread that executes the mutex-protected Drop,
        // not to the thread that originally created or received the lease. Drop
        // must not allocate or borrow a RefCell; aggregate with Cell only.
        record_resource_governor_lock_aggregate(sample);
    }
}

#[cfg(test)]
type ResourceGovernorLockAggregate = (u64, u64, u64);

#[cfg(test)]
type ResourceGovernorBenchmarkMetrics =
    (Vec<(u64, u64)>, Vec<usize>, ResourceGovernorLockAggregate);

#[cfg(test)]
fn take_resource_governor_lock_aggregate() -> ResourceGovernorLockAggregate {
    RESOURCE_GOVERNOR_LOCK_AGGREGATE.with(|aggregate| aggregate.replace((0, 0, 0)))
}

#[cfg(test)]
fn record_resource_governor_probe_sample(sample: usize) {
    if resource_governor_benchmark_enabled() {
        RESOURCE_GOVERNOR_PROBE_SAMPLES.with(|samples| samples.borrow_mut().push(sample));
    }
}

#[cfg(test)]
fn run_resource_registry_pre_allocation_hook() {
    let hook = RESOURCE_REGISTRY_PRE_ALLOCATION_HOOK.with(|hook| hook.borrow_mut().take());
    if let Some(hook) = hook {
        hook();
    }
}

#[cfg(test)]
fn record_resource_slots_allocator_event(kind: &'static str, pointer: *mut u8, layout: Layout) {
    let recorded = RESOURCE_SLOTS_ALLOCATOR_EVENTS
        .try_with(|events| match events.try_borrow_mut() {
            Ok(mut events) => {
                if events.try_reserve(1).is_ok() {
                    events.push((kind, pointer as usize, layout.size(), layout.align()));
                    true
                } else {
                    false
                }
            }
            Err(_) => false,
        })
        .unwrap_or(false);
    if !recorded {
        let _ = RESOURCE_SLOTS_ALLOCATOR_EVENTS_INCOMPLETE.try_with(|incomplete| {
            incomplete.set(true);
        });
    }
}

#[cfg(test)]
fn assert_resource_slots_allocator_recording_complete() {
    assert!(
        !RESOURCE_SLOTS_ALLOCATOR_EVENTS_INCOMPLETE.with(std::cell::Cell::get),
        "test-only allocator event recorder lost an event"
    );
}

/// Fixed-layout zeroed storage for the ticket table.
///
/// Unlike Vec, this owner has no spare logical capacity: its length and allocation
/// Layout are exactly the slot count admitted by the governor. Allocator metadata,
/// size-class rounding and physical page commitment remain outside ResourceVector.
///
/// Safety invariant: the allocation extent is derived only from its immutable
/// `Layout::array::<u64>`; it is never the number of occupied slots. The enum makes
/// the only valid states explicit: `Empty` owns no allocation; `Allocated` owns one
/// base pointer and its exact `Layout`. Occupancy is separate and bounded by extent.
#[derive(Debug, Default)]
enum ResourceSlots {
    #[default]
    Empty,
    Allocated {
        pointer: NonNull<u64>,
        layout: Layout,
    },
}

// Safety: the allocation is uniquely owned, moved only with the registry, and
// every access through the governor is serialized by ResourceGovernorState's Mutex.
unsafe impl Send for ResourceSlots {}

impl ResourceSlots {
    fn try_new(len: usize) -> Result<Self, GraphError> {
        if len == 0 {
            return Ok(Self::default());
        }
        let layout = Layout::array::<u64>(len).map_err(|_| GraphError::GenerationOverflow)?;
        // One exact requested Layout avoids Vec's implementation-defined extra
        // capacity. alloc_zeroed is fallible; the returned block is owned by this
        // RAII value and is freed with the identical Layout in Drop.
        #[cfg(test)]
        let raw = FAIL_NEXT_RESOURCE_SLOTS_ALLOCATION.with(|fail_next| {
            if fail_next.replace(false) {
                std::ptr::null_mut()
            } else {
                unsafe { alloc_zeroed(layout) }
            }
        });
        #[cfg(not(test))]
        let raw = unsafe { alloc_zeroed(layout) };
        let pointer = NonNull::new(raw.cast::<u64>()).ok_or(GraphError::AllocationFailed)?;
        // Establish the RAII owner before any test-only instrumentation can run.
        let slots = Self::Allocated { pointer, layout };
        #[cfg(test)]
        record_resource_slots_allocator_event("alloc", pointer.as_ptr().cast::<u8>(), layout);
        Ok(slots)
    }

    fn len(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Allocated { layout, .. } => layout.size() / std::mem::size_of::<u64>(),
        }
    }

    fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    fn requested_bytes(&self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Allocated { layout, .. } => layout.size(),
        }
    }

    fn as_slice(&self) -> &[u64] {
        match self {
            Self::Empty => {
                // Safety: a dangling, aligned non-null pointer is valid for a
                // zero-length slice and is never dereferenced.
                unsafe { slice::from_raw_parts(NonNull::<u64>::dangling().as_ptr(), 0) }
            }
            Self::Allocated { pointer, layout } => {
                // Safety: pointer is the live allocation base; this Layout was
                // produced by Layout::array::<u64>, so size/element-size is exact.
                let len = layout.size() / std::mem::size_of::<u64>();
                unsafe { slice::from_raw_parts(pointer.as_ptr(), len) }
            }
        }
    }

    fn as_mut_slice(&mut self) -> &mut [u64] {
        match self {
            Self::Empty => {
                // Safety: a dangling, aligned non-null pointer is valid for a
                // zero-length mutable slice and is never dereferenced.
                unsafe { slice::from_raw_parts_mut(NonNull::<u64>::dangling().as_ptr(), 0) }
            }
            Self::Allocated { pointer, layout } => {
                // Safety: &mut self gives unique access; this array Layout defines
                // the exact element extent of the uniquely owned allocation.
                let len = layout.size() / std::mem::size_of::<u64>();
                unsafe { slice::from_raw_parts_mut(pointer.as_ptr(), len) }
            }
        }
    }
}

impl Drop for ResourceSlots {
    fn drop(&mut self) {
        if let Self::Allocated {
            pointer, layout, ..
        } = self
        {
            #[cfg(test)]
            record_resource_slots_allocator_event(
                "dealloc",
                pointer.as_ptr().cast::<u8>(),
                *layout,
            );
            // Safety: this pointer came from alloc_zeroed(layout), has not been
            // moved/freed elsewhere, and ResourceSlots is not Clone.
            unsafe { dealloc(pointer.as_ptr().cast::<u8>(), *layout) };
        }
    }
}

impl std::ops::Deref for ResourceSlots {
    type Target = [u64];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl std::ops::DerefMut for ResourceSlots {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

/// A prepared fixed-table publication borrows the exact vacant slot and live
/// record counter. Its lifetime is tied to the registry's exclusive borrow, so it
/// cannot escape the governor-state mutex guard, be reused, or target another owner.
struct PreparedResourceRegistryInsert<'a> {
    slot: &'a mut u64,
    live_records: &'a mut u64,
    encoded: u64,
    next_live_records: u64,
    #[cfg(test)]
    probe_count: usize,
}

impl PreparedResourceRegistryInsert<'_> {
    /// Infallible fixed-memory commit. The referenced slot and counter remain
    /// exclusively borrowed from the same registry from preflight through here.
    fn commit(self) {
        *self.slot = self.encoded;
        *self.live_records = self.next_live_records;
    }
}

#[derive(Debug, Default)]
struct ResourceTicketRegistry {
    /// Fixed after governor configuration. This compact table stores identity/kind
    /// only; the exact ResourceVector charge is owned by the corresponding non-Clone
    /// ResourceReservation/ResourceLease and is not duplicated per slot. Private
    /// owner fields and the governor mutex make that amount authoritative; duplicating
    /// a nine-dimensional vector per slot would multiply the fixed registry footprint.
    /// Zero is empty; the high bit encodes Allocation, while a clear high bit encodes
    /// Reservation. Deletion uses backward-shift compaction, so no tombstone or
    /// per-ticket allocation remains.
    slots: ResourceSlots,
    max_records: u64,
    live_records: u64,
}

impl ResourceTicketRegistry {
    fn slot_count(max_records: u64) -> Result<usize, GraphError> {
        if max_records == 0 {
            return Ok(0);
        }
        let records = usize::try_from(max_records).map_err(|_| GraphError::GenerationOverflow)?;
        records
            .checked_mul(2)
            .and_then(usize::checked_next_power_of_two)
            .ok_or(GraphError::GenerationOverflow)
    }

    fn minimum_bytes(max_records: u64) -> Result<usize, GraphError> {
        Self::slot_count(max_records)?
            .checked_mul(std::mem::size_of::<u64>())
            .ok_or(GraphError::GenerationOverflow)
    }

    /// Build only the canonical bounded shape returned by `slot_count`.
    /// Since slot_count is at least 2 * max_records (rounded up to a power of
    /// two), every valid registry always has an empty slot even at its maximum
    /// admitted live-record count. Backward-shift deletion relies on that spare
    /// slot to bound its preflight and compaction walk; a physically full table is
    /// therefore a corrupted state, never a valid configured state.
    fn from_slots(slots: ResourceSlots, max_records: u64) -> Result<Self, GraphError> {
        let expected_slots = Self::slot_count(max_records)?;
        if slots.len() != expected_slots || slots.as_slice().iter().any(|word| *word != 0) {
            return Err(GraphError::InvalidResourceReservation);
        }
        Ok(Self {
            slots,
            max_records,
            live_records: 0,
        })
    }

    fn hash_id(id: u64) -> u64 {
        // The probe home is derived only from the stable monotonic ID, never from
        // the Reservation/Allocation high-bit tag. In-place type transitions
        // therefore preserve the exact same probe chain and slot reachability.
        // SplitMix64 is cheap, deterministic and well distributed for the
        // monotonic ticket IDs issued by one process-local governor.
        let mut value = id;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }

    fn encoded(id: u64, kind: ResourceRegistryKind) -> Result<u64, GraphError> {
        if id == 0 || id >= RESOURCE_REGISTRY_KIND_BIT {
            return Err(GraphError::ResourceIdentityExhausted);
        }
        Ok(match kind {
            ResourceRegistryKind::Reservation => id,
            ResourceRegistryKind::Allocation => id | RESOURCE_REGISTRY_KIND_BIT,
        })
    }

    fn kind_of_word(word: u64) -> Option<ResourceRegistryKind> {
        if word == 0 {
            None
        } else if word & RESOURCE_REGISTRY_KIND_BIT == 0 {
            Some(ResourceRegistryKind::Reservation)
        } else {
            Some(ResourceRegistryKind::Allocation)
        }
    }

    fn find_index(&self, id: u64) -> Option<usize> {
        if id == 0 || self.slots.is_empty() {
            return None;
        }
        let slots = self.slots.as_slice();
        let mask = slots.len() - 1;
        let mut index = Self::hash_id(id) as usize & mask;
        for _ in 0..slots.len() {
            let word = slots[index];
            if word == 0 {
                return None;
            }
            if word & RESOURCE_REGISTRY_ID_MASK == id {
                return Some(index);
            }
            index = (index + 1) & mask;
        }
        None
    }

    fn kind(&self, id: u64) -> Option<ResourceRegistryKind> {
        self.find_index(id)
            .and_then(|index| Self::kind_of_word(self.slots[index]))
    }

    fn prepare_insert(
        &mut self,
        id: u64,
        kind: ResourceRegistryKind,
    ) -> Result<PreparedResourceRegistryInsert<'_>, GraphError> {
        let encoded = Self::encoded(id, kind)?;
        if self.live_records >= self.max_records || self.slots.is_empty() {
            return Err(GraphError::ResourceBudgetExceeded {
                resource: "ledger_records",
                limit: self.max_records,
            });
        }
        let live_records = self
            .live_records
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let slot_count = self.slots.as_slice().len();
        let mask = slot_count - 1;
        let mut slot = Self::hash_id(id) as usize & mask;
        for probe_count in 1..=slot_count {
            let _ = probe_count;
            let word = self.slots.as_slice()[slot];
            if word == 0 {
                let slot_ref = self
                    .slots
                    .as_mut_slice()
                    .get_mut(slot)
                    .ok_or(GraphError::ResourceReservationLost)?;
                return Ok(PreparedResourceRegistryInsert {
                    slot: slot_ref,
                    live_records: &mut self.live_records,
                    encoded,
                    next_live_records: live_records,
                    #[cfg(test)]
                    probe_count,
                });
            }
            if word & RESOURCE_REGISTRY_ID_MASK == id {
                return Err(GraphError::ResourceReservationLost);
            }
            slot = (slot + 1) & mask;
        }
        Err(GraphError::ResourceBudgetExceeded {
            resource: "ledger_records",
            limit: self.max_records,
        })
    }

    #[cfg(test)]
    fn insert(&mut self, id: u64, kind: ResourceRegistryKind) -> Result<(), GraphError> {
        self.prepare_insert(id, kind)?.commit();
        Ok(())
    }

    fn transition(
        &mut self,
        id: u64,
        expected: ResourceRegistryKind,
        next: ResourceRegistryKind,
    ) -> Result<(), GraphError> {
        let index = self
            .find_index(id)
            .ok_or(GraphError::ResourceReservationLost)?;
        if Self::kind_of_word(self.slots[index]) != Some(expected) {
            return Err(GraphError::ResourceReservationLost);
        }
        self.slots.as_mut_slice()[index] = Self::encoded(id, next)?;
        Ok(())
    }

    fn remove(&mut self, id: u64, expected: ResourceRegistryKind) -> Result<(), GraphError> {
        let mut hole = self
            .find_index(id)
            .ok_or(GraphError::ResourceReservationLost)?;
        if Self::kind_of_word(self.slots[hole]) != Some(expected) {
            return Err(GraphError::ResourceReservationLost);
        }

        let live_next = self
            .live_records
            .checked_sub(1)
            .ok_or(GraphError::ResourceReservationLost)?;
        let mask = self.slots.len() - 1;

        // Find the first pre-existing empty slot before changing the table. A
        // corrupted/full table must fail closed instead of looping forever or
        // partially deleting the requested handle.
        let slots = self.slots.as_slice();
        let mut first_empty = (hole + 1) & mask;
        let mut scanned = 0_usize;
        while slots[first_empty] != 0 {
            scanned = scanned
                .checked_add(1)
                .ok_or(GraphError::GenerationOverflow)?;
            if scanned >= slots.len() {
                return Err(GraphError::ResourceReservationLost);
            }
            first_empty = (first_empty + 1) & mask;
        }

        let slots = self.slots.as_mut_slice();
        slots[hole] = 0;
        let mut scan = (hole + 1) & mask;
        while scan != first_empty {
            let scanned_id = slots[scan] & RESOURCE_REGISTRY_ID_MASK;
            let home = Self::hash_id(scanned_id) as usize & mask;
            let distance_to_scan = scan.wrapping_sub(home) & mask;
            let distance_to_hole = hole.wrapping_sub(home) & mask;
            if distance_to_hole < distance_to_scan {
                slots[hole] = slots[scan];
                slots[scan] = 0;
                hole = scan;
            }
            scan = (scan + 1) & mask;
        }
        self.live_records = live_next;
        Ok(())
    }
}

struct ResourceGovernorState {
    /// Per-governor ticket identity sequence. It is protected by this same mutex
    /// as admission, registry publication and refunds; no separate atomic is needed.
    next_id: u64,
    budget_revision: Option<ResourceBudgetRevision>,
    limits: Option<ResourceVector>,
    used: ResourceVector,
    reserved: ResourceVector,
    /// Fixed-capacity ticket table. Its full Vec capacity is charged once at
    /// configure and remains charged until the governor itself is destroyed.
    registry: ResourceTicketRegistry,
    /// An accounting invariant failure permanently closes admission for this governor.
    poisoned: bool,
}

/// One process-wide, process-local admission owner. None limits are not treated
/// as infinity: until a versioned budget is installed, admission is unavailable.
/// This primitive does not enforce a host-wide, multi-process or cgroup memory
/// ceiling and does not report allocator/RSS usage.
pub struct AmaiResourceGovernor {
    state: Mutex<ResourceGovernorState>,
}

impl ResourceGovernorState {
    /// Preflight and commit one owner-local identity while the caller holds this
    /// governor's state mutex. The registry token borrows the exact vacant slot and
    /// record counter, so it cannot escape this method or survive its lock guard.
    /// Every capacity/slot check precedes sequence advancement; the post-increment
    /// tail contains only infallible fixed-reference/scalar assignments.
    fn next_allocation_id(&mut self, kind: ResourceRegistryKind) -> Result<u64, GraphError> {
        let id = self.next_id;
        if id == 0 || id >= RESOURCE_REGISTRY_KIND_BIT - 1 {
            return Err(GraphError::ResourceIdentityExhausted);
        }
        let registry_insert = match self.registry.prepare_insert(id, kind) {
            Ok(prepared) => prepared,
            Err(error) => {
                self.poisoned = true;
                return Err(error);
            }
        };

        // The token exclusively borrows only self.registry's slot/count. The
        // sequence is a disjoint scalar field; commit consumes the token here.
        #[cfg(test)]
        record_resource_registry_probe_count(registry_insert.probe_count);
        debug_assert_eq!(self.next_id, id);
        self.next_id = id + 1;
        registry_insert.commit();
        Ok(id)
    }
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
            state: Mutex::new(ResourceGovernorState {
                next_id: 1,
                budget_revision: None,
                limits: None,
                used: ResourceVector::default(),
                reserved: ResourceVector::default(),
                registry: ResourceTicketRegistry::default(),
                poisoned: false,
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
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
        if state.limits.is_some()
            || !state.used.is_zero()
            || !state.reserved.is_zero()
            || state.registry.live_records != 0
            || !state.registry.slots.is_empty()
        {
            return Err(GraphError::ResourceBudgetAlreadyConfigured);
        }

        // The ticket table is part of the governor's retained working set. Admit
        // its minimum fixed layout before asking the allocator for any table bytes.
        // The mutex remains held through precharge and successful publication. If
        // an allocated-but-unpublished owner must be discarded, release the mutex
        // while its precharge remains held, drop the allocation, then reacquire it
        // to roll back the precharge exactly once.
        let slot_count = ResourceTicketRegistry::slot_count(limits.ledger_records)?;
        let minimum_registry_bytes = ResourceTicketRegistry::minimum_bytes(limits.ledger_records)?;
        let minimum_charge = ResourceVector {
            retained_bytes: u64::try_from(minimum_registry_bytes)
                .map_err(|_| GraphError::GenerationOverflow)?,
            ..ResourceVector::default()
        };
        let minimum_projected = state
            .used
            .checked_add(state.reserved)
            .and_then(|current| current.checked_add(minimum_charge))
            .ok_or(GraphError::GenerationOverflow)?;
        if let Some((resource, limit)) = minimum_projected.first_exceeded(limits) {
            return Err(GraphError::ResourceBudgetExceeded { resource, limit });
        }
        let reserved_precharge = state
            .reserved
            .checked_add(minimum_charge)
            .ok_or(GraphError::GenerationOverflow)?;
        let used_next = state
            .used
            .checked_add(minimum_charge)
            .ok_or(GraphError::GenerationOverflow)?;
        let reserved_after_commit = state.reserved;
        state.reserved = reserved_precharge;

        // ResourceSlots owns one exact Layout::array allocation, so its logical
        // slot count has no Vec spare capacity. The exact requested layout remains
        // precharged while the mutex is released for allocation. Competing configure
        // calls see the non-zero reservation and fail closed; try_reserve sees no
        // published limits. Allocator work therefore never runs under the governor lock.
        drop(state);
        #[cfg(test)]
        run_resource_registry_pre_allocation_hook();
        let slots = match ResourceSlots::try_new(slot_count) {
            Ok(slots) => slots,
            Err(error) => {
                self.rollback_unpublished_registry_precharge(minimum_charge)?;
                return Err(error);
            }
        };
        if slots.requested_bytes() != minimum_registry_bytes {
            drop(slots);
            self.rollback_unpublished_registry_precharge(minimum_charge)?;
            return Err(GraphError::ResourceReservationLost);
        }

        // The failure hook exercises the successful-allocation/unpublished-owner
        // rollback boundary. Drop the RAII owner outside the mutex while the exact
        // precharge is still visible; only then reacquire and release that charge.
        // Production builds contain no such branch.
        #[cfg(test)]
        if FAIL_NEXT_RESOURCE_REGISTRY_PUBLICATION.with(|fail_next| fail_next.replace(false)) {
            drop(slots);
            let observed_reserved = self
                .snapshot()
                .map(|snapshot| snapshot.reserved.retained_bytes)
                .unwrap_or(u64::MAX);
            let _ = RESOURCE_SLOTS_PRECHARGE_AFTER_DEALLOC.try_with(|observed| {
                observed.set(Some(observed_reserved));
            });
            self.rollback_unpublished_registry_precharge(minimum_charge)?;
            return Err(GraphError::ResourceReservationLost);
        }

        // Publication is the commit point. Revalidate the exact reservation after
        // allocation; no caller may publish/consume a partial governor meanwhile.
        let mut state = self
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
        if state.limits.is_some()
            || !state.used.is_zero()
            || state.reserved != reserved_precharge
            || state.registry.live_records != 0
            || !state.registry.slots.is_empty()
        {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        }
        state.used = used_next;
        state.reserved = reserved_after_commit;
        state.registry = ResourceTicketRegistry::from_slots(slots, limits.ledger_records)?;
        state.limits = Some(limits);
        state.budget_revision = Some(revision);
        Ok(())
    }

    fn rollback_unpublished_registry_precharge(
        &self,
        minimum_charge: ResourceVector,
    ) -> Result<(), GraphError> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
        if state.limits.is_some()
            || !state.used.is_zero()
            || state.reserved != minimum_charge
            || state.registry.live_records != 0
            || !state.registry.slots.is_empty()
        {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        }
        state.reserved = ResourceVector::default();
        Ok(())
    }

    pub fn snapshot(&self) -> Result<ResourceSnapshot, GraphError> {
        let state = self
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        let available = (!state.poisoned).then_some(()).and_then(|_| {
            state.limits.and_then(|limits| {
                state
                    .used
                    .checked_add(state.reserved)
                    .and_then(|committed| limits.checked_sub(committed))
            })
        });
        Ok(ResourceSnapshot {
            budget_revision: state.budget_revision,
            used: state.used,
            reserved: state.reserved,
            available,
            poisoned: state.poisoned,
        })
    }

    pub fn try_reserve(
        self: &Arc<Self>,
        request: ResourceVector,
    ) -> Result<ResourceReservation, GraphError> {
        if request.is_zero() || request.ledger_records != 0 {
            return Err(GraphError::InvalidResourceReservation);
        }
        // Each live reservation/allocation has one governor registry record. It is
        // admitted automatically and cannot be supplied or suppressed by callers.
        let request = request
            .checked_add(ResourceVector {
                ledger_records: 1,
                ..ResourceVector::default()
            })
            .ok_or(GraphError::GenerationOverflow)?;
        // Clone the owner before ticket publication; the post-ID tail is only
        // precomputed state assignments and construction of the ready handle.
        let reservation_governor = Arc::clone(self);
        #[cfg(test)]
        let benchmark_wait_started =
            resource_governor_benchmark_enabled().then(std::time::Instant::now);
        let mut state = self
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        #[cfg(test)]
        let benchmark_acquired_at = benchmark_wait_started.map(|_| std::time::Instant::now());
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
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
        let reserved_next = state
            .reserved
            .checked_add(request)
            .ok_or(GraphError::GenerationOverflow)?;
        // The state method holds the exact registry slot borrow through ID+slot commit.
        let id = state.next_allocation_id(ResourceRegistryKind::Reservation)?;
        #[cfg(test)]
        let probe_sample = take_resource_registry_probe_count();
        state.reserved = reserved_next;
        let reservation = ResourceReservation {
            governor: reservation_governor,
            id,
            request,
            active: true,
        };
        #[cfg(test)]
        let lock_sample = match (benchmark_wait_started, benchmark_acquired_at) {
            (Some(wait_started), Some(acquired_at)) => Some((
                acquired_at.duration_since(wait_started).as_nanos() as u64,
                acquired_at.elapsed().as_nanos() as u64,
            )),
            _ => None,
        };
        drop(state);
        #[cfg(test)]
        {
            if let Some(sample) = lock_sample {
                record_resource_governor_lock_sample(sample);
            }
            if let Some(sample) = probe_sample {
                record_resource_governor_probe_sample(sample);
            }
        }
        Ok(reservation)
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
        Ok(Arc::clone(TEST_GOVERNOR.get_or_init(|| {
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
                        compaction_candidates: 1 << 12,
                        sealed_chunks: 1 << 20,
                        ledger_records: 1 << 20,
                    },
                )
                .expect("test-only resource budget configures");
            governor
        })))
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
        #[cfg(test)]
        let benchmark_wait_started =
            resource_governor_benchmark_enabled().then(std::time::Instant::now);
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        #[cfg(test)]
        let benchmark_acquired_at = benchmark_wait_started.map(|_| std::time::Instant::now());
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
        if state.registry.kind(self.id) != Some(ResourceRegistryKind::Reservation) {
            state.poisoned = true;
            self.active = false;
            return Err(GraphError::ResourceReservationLost);
        }
        let request = self.request;
        let Some(reserved_next) = state.reserved.checked_sub(request) else {
            state.poisoned = true;
            self.active = false;
            return Err(GraphError::ResourceReservationLost);
        };
        let Some(used_next) = state.used.checked_add(request) else {
            state.poisoned = true;
            self.active = false;
            return Err(GraphError::GenerationOverflow);
        };
        // All arithmetic and identity checks complete before the one-slot
        // Reservation->Allocation state transition under this same mutex.
        if state
            .registry
            .transition(
                self.id,
                ResourceRegistryKind::Reservation,
                ResourceRegistryKind::Allocation,
            )
            .is_err()
        {
            state.poisoned = true;
            self.active = false;
            return Err(GraphError::ResourceReservationLost);
        }
        state.reserved = reserved_next;
        state.used = used_next;
        self.active = false;
        let lease = ResourceLease {
            governor: Arc::clone(&self.governor),
            id: self.id,
            amount: request,
            active: true,
        };
        #[cfg(test)]
        let lock_sample = match (benchmark_wait_started, benchmark_acquired_at) {
            (Some(wait_started), Some(acquired_at)) => Some((
                acquired_at.duration_since(wait_started).as_nanos() as u64,
                acquired_at.elapsed().as_nanos() as u64,
            )),
            _ => None,
        };
        drop(state);
        #[cfg(test)]
        if let Some(sample) = lock_sample {
            record_resource_governor_lock_sample(sample);
        }
        Ok(lease)
    }
}

impl Drop for ResourceReservation {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        if let Ok(mut state) = self.governor.state.lock() {
            if state.poisoned {
                self.active = false;
                return;
            }
            if state.registry.kind(self.id) != Some(ResourceRegistryKind::Reservation) {
                state.poisoned = true;
                self.active = false;
                return;
            }
            let request = self.request;
            let Some(reserved_next) = state.reserved.checked_sub(request) else {
                state.poisoned = true;
                self.active = false;
                return;
            };
            if state
                .registry
                .remove(self.id, ResourceRegistryKind::Reservation)
                .is_err()
            {
                state.poisoned = true;
                self.active = false;
                return;
            }
            state.reserved = reserved_next;
        }
        // A poisoned std::sync::Mutex already makes all future admission fail closed.
        self.active = false;
    }
}

/// Unique owner of one admitted ResourceVector charge. `amount` is authoritative
/// per-handle accounting: every adjustment is checked against aggregate usage under
/// the same governor mutex before either side is updated. The registry independently
/// verifies this owner ID and Allocation kind, but intentionally stores no second
/// copy of the amount.
pub struct ResourceLease {
    governor: Arc<AmaiResourceGovernor>,
    id: u64,
    amount: ResourceVector,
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
        if additional.is_zero() || additional.ledger_records != 0 {
            return Err(GraphError::InvalidResourceReservation);
        }
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
        if state.registry.kind(self.id) != Some(ResourceRegistryKind::Allocation) {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        }
        let allocation_next = self
            .amount
            .checked_add(additional)
            .ok_or(GraphError::GenerationOverflow)?;
        let used_next = state
            .used
            .checked_add(additional)
            .ok_or(GraphError::GenerationOverflow)?;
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

        self.amount = allocation_next;
        state.used = used_next;
        Ok(())
    }

    /// Release charge only after the backing allocation/capacity has already been
    /// destroyed or replaced and its remaining capacity has been observed.
    fn shrink_after_release(&mut self, amount: ResourceVector) -> Result<(), GraphError> {
        if amount.is_zero() || amount.ledger_records != 0 {
            return Err(GraphError::InvalidResourceReservation);
        }
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
        if state.registry.kind(self.id) != Some(ResourceRegistryKind::Allocation) {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        }
        let Some(allocation_next) = self.amount.checked_sub(amount) else {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        };
        let Some(used_next) = state.used.checked_sub(amount) else {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        };

        self.amount = allocation_next;
        state.used = used_next;
        Ok(())
    }

    /// Cancel a precharge for an allocation that was never materialized.
    fn cancel_unmaterialized(&mut self, amount: ResourceVector) -> Result<(), GraphError> {
        self.shrink_after_release(amount)
    }

    /// Transfer an already charged unique allocation subset to a new owner without
    /// changing aggregate usage. The transfer is one mutex-protected ledger transition.
    pub fn split_off(&mut self, amount: ResourceVector) -> Result<ResourceLease, GraphError> {
        if amount.is_zero() || amount.ledger_records != 0 {
            return Err(GraphError::InvalidResourceReservation);
        }
        let child_amount = amount
            .checked_add(ResourceVector {
                ledger_records: 1,
                ..ResourceVector::default()
            })
            .ok_or(GraphError::GenerationOverflow)?;
        #[cfg(test)]
        let benchmark_wait_started =
            resource_governor_benchmark_enabled().then(std::time::Instant::now);
        let mut state = self
            .governor
            .state
            .lock()
            .map_err(|_| GraphError::ResourceGovernorPoisoned)?;
        #[cfg(test)]
        let benchmark_acquired_at = benchmark_wait_started.map(|_| std::time::Instant::now());
        if state.poisoned {
            return Err(GraphError::ResourceGovernorPoisoned);
        }
        if state.registry.kind(self.id) != Some(ResourceRegistryKind::Allocation) {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        }
        let Some(remainder) = self.amount.checked_sub(amount) else {
            state.poisoned = true;
            return Err(GraphError::ResourceReservationLost);
        };
        let Some(used_next) = state.used.checked_add(ResourceVector {
            ledger_records: 1,
            ..ResourceVector::default()
        }) else {
            state.poisoned = true;
            return Err(GraphError::GenerationOverflow);
        };
        let projected = used_next
            .checked_add(state.reserved)
            .ok_or(GraphError::GenerationOverflow)?;
        let limits = state
            .limits
            .ok_or(GraphError::ResourceGovernorUnavailable)?;
        if let Some((resource, limit)) = projected.first_exceeded(limits) {
            return Err(GraphError::ResourceBudgetExceeded { resource, limit });
        }
        // Clone the child owner before ticket publication; no ownership work remains
        // after the sequence/registry commit.
        let child_governor = Arc::clone(&self.governor);
        // Split identity is committed only after owner, amount and budget checks.
        let new_id = state.next_allocation_id(ResourceRegistryKind::Allocation)?;
        #[cfg(test)]
        let probe_sample = take_resource_registry_probe_count();
        self.amount = remainder;
        state.used = used_next;
        let child = ResourceLease {
            governor: child_governor,
            id: new_id,
            amount: child_amount,
            active: true,
        };
        #[cfg(test)]
        let lock_sample = match (benchmark_wait_started, benchmark_acquired_at) {
            (Some(wait_started), Some(acquired_at)) => Some((
                acquired_at.duration_since(wait_started).as_nanos() as u64,
                acquired_at.elapsed().as_nanos() as u64,
            )),
            _ => None,
        };
        drop(state);
        #[cfg(test)]
        {
            if let Some(sample) = lock_sample {
                record_resource_governor_lock_sample(sample);
            }
            if let Some(sample) = probe_sample {
                record_resource_governor_probe_sample(sample);
            }
        }
        Ok(child)
    }
}

impl ResourceLease {
    #[cfg(test)]
    fn duplicate_for_test(&self) -> Result<Self, GraphError> {
        let mut amount = self.amount;
        amount.ledger_records = 0;
        self.governor.try_reserve(amount)?.commit()
    }
}

impl Drop for ResourceLease {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        #[cfg(test)]
        let benchmark_wait_started =
            resource_governor_benchmark_enabled().then(std::time::Instant::now);
        if let Ok(mut state) = self.governor.state.lock() {
            #[cfg(test)]
            let benchmark_acquired_at = benchmark_wait_started.map(|_| std::time::Instant::now());
            if !state.poisoned {
                if state.registry.kind(self.id) != Some(ResourceRegistryKind::Allocation) {
                    state.poisoned = true;
                } else if let Some(used_next) = state.used.checked_sub(self.amount) {
                    if state
                        .registry
                        .remove(self.id, ResourceRegistryKind::Allocation)
                        .is_err()
                    {
                        state.poisoned = true;
                    } else {
                        state.used = used_next;
                    }
                } else {
                    state.poisoned = true;
                }
            }
            #[cfg(test)]
            let lock_sample = match (benchmark_wait_started, benchmark_acquired_at) {
                (Some(wait_started), Some(acquired_at)) => Some((
                    acquired_at.duration_since(wait_started).as_nanos() as u64,
                    acquired_at.elapsed().as_nanos() as u64,
                )),
                _ => None,
            };
            drop(state);
            #[cfg(test)]
            if let Some(sample) = lock_sample {
                record_resource_governor_drop_lock_sample(sample);
            }
        }
        self.active = false;
    }
}

#[cfg(test)]
#[derive(Debug, Clone)]
struct AllocationChargeDropProbe {
    governor: Arc<AmaiResourceGovernor>,
    allocation_id: u64,
    owner: &'static str,
}

#[cfg(test)]
impl AllocationChargeDropProbe {
    fn new(lease: &ResourceLease, owner: &'static str) -> Self {
        Self {
            governor: Arc::clone(&lease.governor),
            allocation_id: lease.id,
            owner,
        }
    }
}

/// Runs after an owner's payload fields but before its final ResourceLease.
/// If field order is changed incorrectly, this witness sees the early release.
#[cfg(test)]
impl Drop for AllocationChargeDropProbe {
    fn drop(&mut self) {
        let state = match self.governor.state.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        };
        assert_eq!(
            state.registry.kind(self.allocation_id),
            Some(ResourceRegistryKind::Allocation),
            "{} payload must be destroyed before its ResourceLease is released",
            self.owner,
        );
        if self.owner == "GraphGeneration compaction scratch locals" {
            COMPACTION_SCRATCH_DROP_PROBES.with(|count| {
                count.set(count.get().saturating_add(1));
            });
        }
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
#[derive(Debug)]
struct JournalBranch {
    id: JournalBranchId,
    parent: Option<Arc<JournalBranch>>,
    depth: usize,
    fork_parent_prefix_id: Option<JournalPrefixId>,
    fork_parent_prefix_digest: Option<PrefixDigest>,
    fork_sequence: u64,
    // Parent Arc and metadata must drop while this branch's charge is still held.
    #[cfg(test)]
    _drop_probe: AllocationChargeDropProbe,
    /// One unique allocation ticket; Arc clones share this ticket with the node.
    /// MUST REMAIN LAST: this charge is released only after the parent/payload fields.
    _allocation_lease: Arc<ResourceLease>,
}

#[cfg(test)]
impl Clone for JournalBranch {
    fn clone(&self) -> Self {
        let allocation_lease = Arc::new(
            self._allocation_lease
                .as_ref()
                .duplicate_for_test()
                .expect("test-only detached branch corruption copy is charged"),
        );
        Self {
            id: self.id,
            parent: self.parent.clone(),
            depth: self.depth,
            fork_parent_prefix_id: self.fork_parent_prefix_id,
            fork_parent_prefix_digest: self.fork_parent_prefix_digest,
            fork_sequence: self.fork_sequence,
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "JournalBranch"),
            _allocation_lease: allocation_lease,
        }
    }
}

impl JournalBranch {
    fn root(governor: &Arc<AmaiResourceGovernor>) -> Result<Arc<Self>, GraphError> {
        let allocation_lease = Arc::new(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: std::mem::size_of::<JournalBranch>() as u64,
                    live_branches: 1,
                    prefix_nodes: 1,
                    ..ResourceVector::default()
                })?
                .commit()?,
        );
        Ok(Arc::new(Self {
            id: JournalBranchId::fresh()?,
            parent: None,
            depth: 1,
            fork_parent_prefix_id: None,
            fork_parent_prefix_digest: None,
            fork_sequence: 0,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "JournalBranch"),
            _allocation_lease: allocation_lease,
        }))
    }

    fn fork(
        parent: Arc<Self>,
        prefix_id: JournalPrefixId,
        prefix_digest: PrefixDigest,
        sequence: u64,
        governor: &Arc<AmaiResourceGovernor>,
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
        let allocation_lease = Arc::new(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: std::mem::size_of::<JournalBranch>() as u64,
                    live_branches: 1,
                    prefix_nodes: 1,
                    ..ResourceVector::default()
                })?
                .commit()?,
        );
        Ok(Arc::new(Self {
            id: JournalBranchId::fresh()?,
            parent: Some(parent),
            depth,
            fork_parent_prefix_id: Some(prefix_id),
            fork_parent_prefix_digest: Some(prefix_digest),
            fork_sequence: sequence,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "JournalBranch"),
            _allocation_lease: allocation_lease,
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
        let value = take_monotonic_id(&NEXT_GRAPH_NAMESPACE_ID)
            .map_err(|_| GraphError::NamespaceIdExhausted)?;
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
    /// The resource governor mutex or accounting invariants were poisoned; admission fails closed.
    ResourceGovernorPoisoned,
    /// A mutation was attempted through a shared immutable tail without an explicit fork copy.
    SharedDeltaTailMutation,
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
            Self::ResourceGovernorPoisoned => f.write_str("process-wide Amai resource governor is unavailable after accounting or lock poisoning"),
            Self::SharedDeltaTailMutation => f.write_str("shared immutable delta tail must be privately forked before mutation"),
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
    // Vec/map/catalog payloads must be destroyed before this allocation can be released.
    #[cfg(test)]
    _drop_probe: AllocationChargeDropProbe,
    /// Unique base allocation; shared by Arc pins and released only with the base.
    /// MUST REMAIN LAST: this charge follows the full immutable CSR payload lifetime.
    _allocation_lease: Arc<ResourceLease>,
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
        vertex_count / segment_vertex_limit
            + usize::from(!vertex_count.is_multiple_of(segment_vertex_limit))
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
        // The builder derives fresh key/source history after admitting its
        // retained and scratch envelope. Do not allocate caller-side history
        // collections before the governor reservation.
        Self::from_scalar_graph_with_history(
            base_generation,
            graph,
            segment_vertex_limit,
            BTreeSet::new(),
            BTreeMap::new(),
            graph.graph_namespace_id,
        )
    }

    fn from_scalar_graph_with_history(
        base_generation: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
        ever_edge_keys: BTreeSet<EdgeKey>,
        ever_edge_sources: BTreeMap<EdgeKey, VertexKey>,
        graph_namespace_id: GraphNamespaceId,
    ) -> Result<Self, GraphError> {
        Self::from_scalar_graph_with_history_using_governor(
            base_generation,
            graph,
            segment_vertex_limit,
            ever_edge_keys,
            ever_edge_sources,
            graph_namespace_id,
            process_resource_governor()?,
        )
    }

    fn from_scalar_graph_with_history_using_governor(
        base_generation: u64,
        graph: &ScalarGraph,
        segment_vertex_limit: usize,
        ever_edge_keys: BTreeSet<EdgeKey>,
        ever_edge_sources: BTreeMap<EdgeKey, VertexKey>,
        graph_namespace_id: GraphNamespaceId,
        governor: Arc<AmaiResourceGovernor>,
    ) -> Result<Self, GraphError> {
        if segment_vertex_limit == 0 {
            return Err(GraphError::InvalidSegmentVertexLimit);
        }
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
        #[cfg(test)]
        CSR_BASE_RESERVATION_ATTEMPTS.with(|count| count.set(count.get().saturating_add(1)));
        let mut allocation_lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: reservation_bytes,
                live_bases: 1,
                ..ResourceVector::default()
            })?
            .commit()?;
        // Declared after the lease but before every payload local: on any later
        // constructor error, payload locals must drop first, then this witness
        // verifies the exact allocation ticket is still live, and only then may
        // the lease local refund it. The witness owns no payload/lease reference.
        #[cfg(test)]
        let _construction_drop_probe =
            AllocationChargeDropProbe::new(&allocation_lease, "SegmentedCsr construction locals");
        // Function parameters are dropped after every local (Rust Reference). Move
        // potentially allocated history inputs into locals now, so their backing
        // trees are destroyed before the probe and before this lease on every error
        // path. Compaction callers retain their independent precharged scratch lease.
        let mut ever_edge_keys = ever_edge_keys;
        let mut ever_edge_sources = ever_edge_sources;
        // Identity is admitted only after the resource reservation succeeds, so
        // rejected quota requests do not burn monotonic IDs. This is still before
        // every new CSR backing allocation; on failure, history locals unwind before
        // the probe and the final ResourceLease.
        let base_identity = fresh_csr_base_id()?;
        let catalog_id = fresh_csr_catalog_id()?;
        #[cfg(test)]
        CSR_PAYLOAD_BUILD_ATTEMPTS.with(|count| count.set(count.get().saturating_add(1)));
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
            .map(|edge| {
                let source = edge.source;
                vertex_ordinals
                    .get(&source)
                    .copied()
                    .map(|source_ordinal| (source_ordinal, edge.clone()))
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
            id: catalog_id,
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

        #[cfg(test)]
        if FAIL_NEXT_CSR_AFTER_PAYLOAD.with(|fail| fail.replace(false)) {
            return Err(GraphError::AllocationFailed);
        }

        // Scratch must be physically dropped before its charge is released. The
        // governor mutex is otherwise free to admit a successor while these
        // temporary Vec/BTreeMap allocations are still alive.
        drop(ordered_edges);
        drop(ever_edge_keys);
        drop(ever_edge_sources);
        allocation_lease.shrink_after_release(ResourceVector {
            retained_bytes: scratch_bytes,
            ..ResourceVector::default()
        })?;
        let allocation_lease = Arc::new(allocation_lease);
        Ok(Self {
            resource_governor: governor,
            base_generation,
            segment_vertex_limit,
            graph_namespace_id,
            namespace_authority: Arc::clone(&graph.namespace_authority),
            base_identity,
            base_snapshot_digest,
            vertex_keys,
            vertex_ordinals,
            edge_catalog,
            local_to_catalog,
            catalog_to_local,
            segments,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "SegmentedCsr"),
            _allocation_lease: allocation_lease,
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

/// Root-prefix commitment v3 includes exactly the typed semantic fields below:
/// GraphNamespaceId, BaseId, JournalPrefixId, base-content digest/generation,
/// JournalLineageId and JournalBranchId. StoreId (publication CAS authority),
/// CatalogId (base-scoped handle owner) and ChunkId (chunk ancestry link) are
/// deliberately not inputs to this digest; their typed ownership/chain checks are
/// enforced independently. Any future serialized journal must encode those fields
/// with their own versioned domain tags rather than treating this digest as covering them.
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

struct PrefixDigestInput<'a> {
    parent_digest: PrefixDigest,
    parent_prefix_id: JournalPrefixId,
    namespace: GraphNamespaceId,
    base_identity: BaseId,
    base_snapshot_digest: BaseSnapshotDigest,
    lineage: JournalLineageId,
    branch: JournalBranchId,
    sequence: u64,
    source: VertexKey,
    mutation: &'a DeltaMutation,
}

/// Entry-prefix commitment v3 extends the root commitment with the exact parent
/// prefix/digest, namespace/base snapshot, lineage/branch, contiguous sequence and
/// canonical mutation payload. StoreId/CatalogId/ChunkId remain separate typed
/// ownership/ancestry metadata and are validated outside this semantic content digest.
fn prefix_next_digest(input: PrefixDigestInput<'_>) -> PrefixDigest {
    let PrefixDigestInput {
        parent_digest,
        parent_prefix_id,
        namespace,
        base_identity,
        base_snapshot_digest,
        lineage,
        branch,
        sequence,
        source,
        mutation,
    } = input;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct DeltaSourceIndex {
    source: VertexKey,
    record_index: usize,
}

fn delta_tail_capacity_bytes() -> Result<usize, GraphError> {
    DELTA_CHUNK_MAX_OPERATIONS
        .checked_mul(
            std::mem::size_of::<DeltaEntry>()
                .checked_add(std::mem::size_of::<DeltaSourceIndex>())
                .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(EdgeKey, usize)>()))
                .ok_or(GraphError::GenerationOverflow)?,
        )
        .ok_or(GraphError::GenerationOverflow)
}

#[derive(Debug, PartialEq, Eq)]
struct DeltaTail {
    records: Vec<DeltaEntry>,
    /// Flat source->record index sorted by (source, record_index). One index
    /// item per operation avoids nested per-source Vec growth.
    by_source: Vec<DeltaSourceIndex>,
    /// Sorted by EdgeKey; exactly one item per operation.
    by_key: Vec<(EdgeKey, usize)>,
    estimated_bytes: usize,
}

impl DeltaTail {
    /// Reserve all three backing buffers for the strict per-chunk maximum before
    /// the first append. Appends within this tail never grow a Vec allocation.
    fn new() -> Result<Self, GraphError> {
        let mut records = Vec::new();
        records
            .try_reserve_exact(DELTA_CHUNK_MAX_OPERATIONS)
            .map_err(|_| GraphError::AllocationFailed)?;
        let mut by_source = Vec::new();
        by_source
            .try_reserve_exact(DELTA_CHUNK_MAX_OPERATIONS)
            .map_err(|_| GraphError::AllocationFailed)?;
        let mut by_key = Vec::new();
        by_key
            .try_reserve_exact(DELTA_CHUNK_MAX_OPERATIONS)
            .map_err(|_| GraphError::AllocationFailed)?;
        Ok(Self {
            records,
            by_source,
            by_key,
            estimated_bytes: 0,
        })
    }

    fn source_indices(&self, source: VertexKey) -> &[DeltaSourceIndex] {
        let start = self
            .by_source
            .partition_point(|entry| entry.source < source);
        let end = self
            .by_source
            .partition_point(|entry| entry.source <= source);
        &self.by_source[start..end]
    }

    fn retained_capacity_bytes(&self) -> Result<usize, GraphError> {
        self.records
            .capacity()
            .checked_mul(std::mem::size_of::<DeltaEntry>())
            .and_then(|bytes| {
                self.by_source
                    .capacity()
                    .checked_mul(std::mem::size_of::<DeltaSourceIndex>())
                    .and_then(|source_bytes| bytes.checked_add(source_bytes))
            })
            .and_then(|bytes| {
                self.by_key
                    .capacity()
                    .checked_mul(std::mem::size_of::<(EdgeKey, usize)>())
                    .and_then(|key_bytes| bytes.checked_add(key_bytes))
            })
            .ok_or(GraphError::GenerationOverflow)
    }

    fn key_index(&self, key: EdgeKey) -> Option<usize> {
        self.by_key
            .binary_search_by_key(&key, |(candidate, _)| *candidate)
            .ok()
            .map(|index| self.by_key[index].1)
    }

    fn try_clone(&self) -> Result<Self, GraphError> {
        if self.records.len() > DELTA_CHUNK_MAX_OPERATIONS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_CHUNK_MAX_OPERATIONS,
            });
        }
        let mut cloned = Self::new()?;
        cloned.records.extend(self.records.iter().cloned());
        cloned.by_source.extend(self.by_source.iter().copied());
        cloned.by_key.extend(self.by_key.iter().copied());
        cloned.estimated_bytes = self.estimated_bytes;
        Ok(cloned)
    }
}

/// The payload and its accounting ticket have one lifetime and one clone identity.
/// No API can retain the tail without retaining its charge.
#[derive(Debug)]
struct ChargedDeltaTail {
    tail: DeltaTail,
    /// Conservative retained payload charge; it may exceed semantic bytes after
    /// a failed append whose container capacity remains allocated.
    retained_payload_bytes: usize,
    #[cfg(test)]
    _drop_probe: AllocationChargeDropProbe,
    /// Keep the charge last so all backing tail Vecs are freed before admission reopens.
    allocation_lease: ResourceLease,
}

impl std::ops::Deref for ChargedDeltaTail {
    type Target = DeltaTail;

    fn deref(&self) -> &Self::Target {
        &self.tail
    }
}

impl std::ops::DerefMut for ChargedDeltaTail {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.tail
    }
}

impl ChargedDeltaTail {
    fn fixed_owner_bytes() -> Result<usize, GraphError> {
        std::mem::size_of::<ChargedDeltaTail>()
            .checked_add(std::mem::size_of::<DeltaTail>())
            .and_then(|bytes| bytes.checked_add(delta_tail_capacity_bytes().ok()?))
            .ok_or(GraphError::GenerationOverflow)
    }

    fn reconcile_capacity_charge(
        allocation_lease: &mut ResourceLease,
        minimum_payload_bytes: usize,
        actual_payload_bytes: usize,
    ) -> Result<(), GraphError> {
        let extra = actual_payload_bytes
            .checked_sub(minimum_payload_bytes)
            .ok_or(GraphError::ResourceReservationLost)?;
        if extra != 0 {
            allocation_lease.grow(ResourceVector {
                retained_bytes: u64::try_from(extra).map_err(|_| GraphError::GenerationOverflow)?,
                ..ResourceVector::default()
            })?;
        }
        Ok(())
    }

    fn empty(governor: &Arc<AmaiResourceGovernor>) -> Result<Self, GraphError> {
        let minimum_payload_bytes = delta_tail_capacity_bytes()?;
        let owner_bytes = Self::fixed_owner_bytes()?;
        let minimum_total = owner_bytes
            .checked_add(minimum_payload_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        // Precharge before constructing any backing Vec. If a Vec allocator
        // rejects, its partially materialized buffers drop before this ticket.
        let mut allocation_lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: u64::try_from(minimum_total)
                    .map_err(|_| GraphError::GenerationOverflow)?,
                ..ResourceVector::default()
            })?
            .commit()?;
        let tail = DeltaTail::new()?;
        let actual_payload_bytes = tail.retained_capacity_bytes()?;
        Self::reconcile_capacity_charge(
            &mut allocation_lease,
            minimum_payload_bytes,
            actual_payload_bytes,
        )?;
        Ok(Self {
            tail,
            retained_payload_bytes: actual_payload_bytes,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(&allocation_lease, "ChargedDeltaTail"),
            allocation_lease,
        })
    }

    fn with_one_entry(
        governor: &Arc<AmaiResourceGovernor>,
        additional_bytes: usize,
        record: DeltaRecord,
        source: VertexKey,
        key: EdgeKey,
        prefix_id: JournalPrefixId,
        prefix_digest: PrefixDigest,
    ) -> Result<Self, GraphError> {
        let mut charged = Self::empty(governor)?;
        charged.allocation_lease.grow(ResourceVector {
            prefix_nodes: 1,
            ..ResourceVector::default()
        })?;
        if charged.tail.records.capacity() < 1
            || charged.tail.by_source.capacity() < 1
            || charged.tail.by_key.capacity() < 1
        {
            return Err(GraphError::CorruptDeltaIndex);
        }
        charged.tail.by_source.push(DeltaSourceIndex {
            source,
            record_index: 0,
        });
        charged.tail.by_key.push((key, 0));
        charged.tail.records.push(DeltaEntry {
            record,
            source,
            prefix_id,
            prefix_digest,
        });
        charged.tail.estimated_bytes = additional_bytes;
        Ok(charged)
    }

    fn fork_copy(source: &Self, governor: &Arc<AmaiResourceGovernor>) -> Result<Self, GraphError> {
        let minimum_payload_bytes = delta_tail_capacity_bytes()?;
        let owner_bytes = Self::fixed_owner_bytes()?;
        let minimum_total = owner_bytes
            .checked_add(minimum_payload_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        // Charge before allocating the private COW buffers. Prefix nodes are
        // independently admitted; all three Vec capacities are fixed at 32.
        let mut allocation_lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: u64::try_from(minimum_total)
                    .map_err(|_| GraphError::GenerationOverflow)?,
                prefix_nodes: u64::try_from(source.tail.records.len())
                    .map_err(|_| GraphError::GenerationOverflow)?,
                ..ResourceVector::default()
            })?
            .commit()?;
        let tail = source.tail.try_clone()?;
        let actual_payload_bytes = tail.retained_capacity_bytes()?;
        Self::reconcile_capacity_charge(
            &mut allocation_lease,
            minimum_payload_bytes,
            actual_payload_bytes,
        )?;
        Ok(Self {
            tail,
            retained_payload_bytes: actual_payload_bytes,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(&allocation_lease, "ChargedDeltaTail"),
            allocation_lease,
        })
    }
}

impl PartialEq for ChargedDeltaTail {
    fn eq(&self, other: &Self) -> bool {
        self.tail == other.tail && self.retained_payload_bytes == other.retained_payload_bytes
    }
}

impl Eq for ChargedDeltaTail {}

#[cfg(test)]
impl Clone for ChargedDeltaTail {
    fn clone(&self) -> Self {
        let allocation_lease = self
            .allocation_lease
            .duplicate_for_test()
            .expect("test-only detached journal corruption copy is charged");
        Self {
            tail: self
                .tail
                .try_clone()
                .expect("test-only detached journal corruption copy allocates fallibly"),
            retained_payload_bytes: self.retained_payload_bytes,
            _drop_probe: AllocationChargeDropProbe::new(&allocation_lease, "ChargedDeltaTail"),
            allocation_lease,
        }
    }
}

/// Immutable sealed chunk. The previous prefix is shared by Arc; indexes are
/// source-keyed and local to this bounded chunk.
#[derive(Debug)]
struct DeltaChunk {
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
    by_source: Vec<DeltaSourceIndex>,
    by_key: Vec<(EdgeKey, usize)>,
    /// Semantic replay size, independent from retained/capacity charge.
    estimated_bytes: usize,
    /// Application-accounted retained owner bytes transferred with the chunk.
    retained_bytes: usize,
    // Parent Arc and all immutable record/index Vecs drop before the lease.
    #[cfg(test)]
    _drop_probe: AllocationChargeDropProbe,
    /// Unique chunk payload allocation; Arc clones share this exact ticket.
    /// MUST REMAIN LAST so retained bytes stay charged through physical drop.
    _allocation_lease: Arc<ResourceLease>,
}

struct DeltaChunkSeal {
    chunk_id: ChunkId,
    parent_chunk: Option<Arc<DeltaChunk>>,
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
    semantic_bytes: usize,
    retained_bytes: usize,
}

impl DeltaChunk {
    fn source_indices(&self, source: VertexKey) -> &[DeltaSourceIndex] {
        let start = self
            .by_source
            .partition_point(|entry| entry.source < source);
        let end = self
            .by_source
            .partition_point(|entry| entry.source <= source);
        &self.by_source[start..end]
    }

    fn key_index(&self, key: EdgeKey) -> Option<usize> {
        self.by_key
            .binary_search_by_key(&key, |(candidate, _)| *candidate)
            .ok()
            .map(|index| self.by_key[index].1)
    }

    /// Move an already-admitted private tail into one immutable chunk.
    ///
    /// All arithmetic, ID allocation and resource-ledger transfer happen before
    /// this function. Named metadata prevents positional field-order mistakes.
    fn seal(
        tail: &mut DeltaTail,
        allocation_lease: Arc<ResourceLease>,
        metadata: DeltaChunkSeal,
    ) -> Arc<Self> {
        debug_assert!(!tail.records.is_empty());
        debug_assert_eq!(
            tail.estimated_bytes + std::mem::size_of::<DeltaChunk>(),
            metadata.semantic_bytes
        );
        std::mem::take(&mut tail.estimated_bytes);
        Arc::new(Self {
            chunk_id: metadata.chunk_id,
            parent_chunk_id: metadata.parent_chunk.as_ref().map(|chunk| chunk.chunk_id),
            parent: metadata.parent_chunk,
            graph_namespace_id: metadata.graph_namespace_id,
            base_identity: metadata.base_identity,
            base_snapshot_digest: metadata.base_snapshot_digest,
            journal_lineage_id: metadata.journal_lineage_id,
            branch_id: metadata.branch_id,
            parent_prefix_id: metadata.parent_prefix_id,
            parent_prefix_digest: metadata.parent_prefix_digest,
            result_prefix_id: metadata.result_prefix_id,
            result_prefix_digest: metadata.result_prefix_digest,
            sequence_start: metadata.sequence_start,
            sequence_end_exclusive: metadata.sequence_end_exclusive,
            records: std::mem::take(&mut tail.records),
            by_source: std::mem::take(&mut tail.by_source),
            by_key: std::mem::take(&mut tail.by_key),
            estimated_bytes: metadata.semantic_bytes,
            retained_bytes: metadata.retained_bytes,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "DeltaChunk"),
            _allocation_lease: allocation_lease,
        })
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
            && self.retained_bytes == other.retained_bytes
    }
}

impl Eq for DeltaChunk {}

#[cfg(test)]
impl Clone for DeltaChunk {
    fn clone(&self) -> Self {
        let allocation_lease = Arc::new(
            self._allocation_lease
                .as_ref()
                .duplicate_for_test()
                .expect("test-only detached chunk corruption copy is charged"),
        );
        Self {
            chunk_id: self.chunk_id,
            parent_chunk_id: self.parent_chunk_id,
            parent: self.parent.clone(),
            graph_namespace_id: self.graph_namespace_id,
            base_identity: self.base_identity,
            base_snapshot_digest: self.base_snapshot_digest,
            journal_lineage_id: self.journal_lineage_id,
            branch_id: self.branch_id,
            parent_prefix_id: self.parent_prefix_id,
            parent_prefix_digest: self.parent_prefix_digest,
            result_prefix_id: self.result_prefix_id,
            result_prefix_digest: self.result_prefix_digest,
            sequence_start: self.sequence_start,
            sequence_end_exclusive: self.sequence_end_exclusive,
            records: self.records.clone(),
            by_source: self.by_source.clone(),
            by_key: self.by_key.clone(),
            estimated_bytes: self.estimated_bytes,
            retained_bytes: self.retained_bytes,
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "DeltaChunk"),
            _allocation_lease: allocation_lease,
        }
    }
}

/// Materialize a short, bounded oldest-first view for replay/compaction only.
/// Candidate creation and ordinary publication retain just the persistent Arc root.
fn ordered_chunk_chain(
    root: Option<&Arc<DeltaChunk>>,
    expected_count: usize,
) -> Result<Vec<&DeltaChunk>, GraphError> {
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
    tail: Arc<ChargedDeltaTail>,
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
        let branch = JournalBranch::root(&base.resource_governor)?;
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
            base_identity: base.base_identity,
            base_snapshot_digest: base.base_snapshot_digest,
            base_generation: base.base_generation,
            journal_lineage_id,
            branch,
            root_prefix_id,
            root_prefix_digest,
            prefix_id: root_prefix_id,
            prefix_digest: root_prefix_digest,
            chunk_root: None,
            chunk_count: 0,
            tail: Arc::new(ChargedDeltaTail::empty(&base.resource_governor)?),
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

#[derive(Debug, Clone)]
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
    /// Shared by immutable GraphGeneration/DeltaJournal clones; only fork_copy creates a writer-owned tail.
    tail: Arc<ChargedDeltaTail>,
    last_sequence: u64,
    operation_count: usize,
    estimated_bytes: usize,
    #[cfg(test)]
    _drop_probe: AllocationChargeDropProbe,
    /// Shared overlay metadata ticket. Tail payload+ticket live in ChargedDeltaTail.
    /// MUST REMAIN LAST so all overlay-owned metadata drops before this charge.
    _allocation_lease: Arc<ResourceLease>,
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
        let branch = JournalBranch::root(&base.resource_governor)?;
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
        let allocation_lease = Arc::new(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: std::mem::size_of::<DeltaOverlay>() as u64,
                    ..ResourceVector::default()
                })?
                .commit()?,
        );
        let tail = Arc::new(ChargedDeltaTail::empty(&governor)?);
        Ok(Self {
            budget,
            journal_lineage_id,
            branch,
            root_prefix_id,
            root_prefix_digest,
            prefix_id: root_prefix_id,
            prefix_digest: root_prefix_digest,
            chunk_root: None,
            chunk_count: 0,
            tail,
            last_sequence: 0,
            operation_count: 0,
            estimated_bytes,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "DeltaOverlay"),
            _allocation_lease: allocation_lease,
        })
    }

    fn fork_copy(&self, base: &SegmentedCsr) -> Result<Self, GraphError> {
        let allocation_lease = Arc::new(
            base.resource_governor
                .try_reserve(ResourceVector {
                    retained_bytes: std::mem::size_of::<DeltaOverlay>() as u64,
                    ..ResourceVector::default()
                })?
                .commit()?,
        );
        let private_tail = Arc::new(ChargedDeltaTail::fork_copy(
            &self.tail,
            &base.resource_governor,
        )?);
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
            tail: private_tail,
            last_sequence: self.last_sequence,
            operation_count: self.operation_count,
            estimated_bytes: self.estimated_bytes,
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(allocation_lease.as_ref(), "DeltaOverlay"),
            _allocation_lease: allocation_lease,
        })
    }

    fn find_latest_entry(&self, key: EdgeKey) -> Option<&DeltaEntry> {
        if let Some(index) = self.tail.key_index(key) {
            return self.tail.records.get(index);
        }
        let mut chunk = self.chunk_root.as_deref();
        while let Some(current) = chunk {
            if let Some(index) = current.key_index(key) {
                return current.records.get(index);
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
        if Arc::get_mut(&mut self.tail).is_none() {
            return Err(GraphError::SharedDeltaTailMutation);
        }
        if self.chunk_count >= DELTA_MAX_SEALED_CHUNKS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_MAX_SEALED_CHUNKS,
            });
        }

        let owner = Arc::get_mut(&mut self.tail).ok_or(GraphError::SharedDeltaTailMutation)?;
        let tail = &mut owner.tail;
        let sequence_start = tail
            .records
            .first()
            .expect("non-empty tail")
            .record
            .sequence;
        let sequence_end_exclusive = tail
            .records
            .last()
            .expect("non-empty tail")
            .record
            .sequence
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let tail_retained_bytes = owner.retained_payload_bytes;
        let tail_semantic_bytes = tail.estimated_bytes;
        let chunk_header_bytes = std::mem::size_of::<DeltaChunk>();
        let retained_transfer_bytes = tail_retained_bytes
            .checked_add(chunk_header_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        let semantic_chunk_bytes = tail_semantic_bytes
            .checked_add(chunk_header_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        let next_bytes = self
            .estimated_bytes
            .checked_add(chunk_header_bytes)
            .ok_or(GraphError::GenerationOverflow)?;
        let next_chunk_count = self
            .chunk_count
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        if next_bytes > self.budget.max_overlay_bytes {
            return Err(GraphError::DeltaOverlayBytesExceeded {
                max_bytes: self.budget.max_overlay_bytes,
            });
        }

        // Prepare every fallible identity/value before changing the charged owner.
        let chunk_id = ChunkId::fresh()?;
        let (parent_prefix_id, parent_prefix_digest) = self
            .chunk_root
            .as_ref()
            .map(|chunk| (chunk.result_prefix_id, chunk.result_prefix_digest))
            .unwrap_or((self.root_prefix_id, self.root_prefix_digest));
        let seal_metadata = DeltaChunkSeal {
            chunk_id,
            parent_chunk: self.chunk_root.clone(),
            graph_namespace_id: base.graph_namespace_id,
            base_identity: base.base_identity,
            base_snapshot_digest: base.base_snapshot_digest,
            journal_lineage_id: self.journal_lineage_id,
            branch_id: self.branch.id,
            parent_prefix_id,
            parent_prefix_digest,
            result_prefix_id: self.prefix_id,
            result_prefix_digest: self.prefix_digest,
            sequence_start,
            sequence_end_exclusive,
            semantic_bytes: semantic_chunk_bytes,
            retained_bytes: retained_transfer_bytes,
        };
        let header_charge = ResourceVector {
            retained_bytes: u64::try_from(chunk_header_bytes)
                .map_err(|_| GraphError::GenerationOverflow)?,
            sealed_chunks: 1,
            ..ResourceVector::default()
        };
        let chunk_charge = ResourceVector {
            retained_bytes: u64::try_from(retained_transfer_bytes)
                .map_err(|_| GraphError::GenerationOverflow)?,
            prefix_nodes: u64::try_from(tail.records.len())
                .map_err(|_| GraphError::GenerationOverflow)?,
            sealed_chunks: 1,
            ..ResourceVector::default()
        };

        // Payload and lease are one owner: the split transfers the old tail's
        // retained backing storage plus the new immutable chunk header/count.
        owner.allocation_lease.grow(header_charge)?;
        let chunk_lease = match owner.allocation_lease.split_off(chunk_charge) {
            Ok(lease) => Arc::new(lease),
            Err(error) => {
                let _ = owner.allocation_lease.cancel_unmaterialized(header_charge);
                return Err(error);
            }
        };

        let chunk = DeltaChunk::seal(tail, chunk_lease, seal_metadata);
        owner.retained_payload_bytes = 0;
        self.chunk_root = Some(chunk);
        self.chunk_count = next_chunk_count;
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
            .checked_add(std::mem::size_of::<DeltaSourceIndex>())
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
        let next_digest = prefix_next_digest(PrefixDigestInput {
            parent_digest: self.prefix_digest,
            parent_prefix_id: self.prefix_id,
            namespace: base.graph_namespace_id,
            base_identity: base.base_identity,
            base_snapshot_digest: base.base_snapshot_digest,
            lineage: self.journal_lineage_id,
            branch: self.branch.id,
            sequence: record.sequence,
            source,
            mutation: &record.mutation,
        });
        let (prefix_id, prefix_digest) = match replay_prefix {
            Some((prefix_id, prefix_digest)) => {
                if prefix_id == self.prefix_id || prefix_digest != next_digest {
                    return Err(GraphError::ReplayPrefixDigestMismatch);
                }
                (prefix_id, prefix_digest)
            }
            None => (JournalPrefixId::fresh()?, next_digest),
        };
        let key = match &record.mutation {
            DeltaMutation::Add(edge) => edge.key,
            DeltaMutation::Remove(key) => *key,
        };
        let next_operation_count = self
            .operation_count
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let next_tail_bytes = self
            .tail
            .estimated_bytes
            .checked_add(additional_bytes)
            .ok_or(GraphError::GenerationOverflow)?;

        if seals_full_tail {
            // Build the successor tail under its own charged owner first. If this
            // fails, the current tail and journal remain untouched.
            let prepared_tail = ChargedDeltaTail::with_one_entry(
                &base.resource_governor,
                additional_bytes,
                record,
                source,
                key,
                prefix_id,
                prefix_digest,
            )?;

            // The old tail charge is transferred to its chunk in seal_tail. The
            // prepared new tail has a separate owner and cannot be accidentally
            // included in that transfer.
            self.seal_tail(base)?;
            self.tail = Arc::new(prepared_tail);
        } else {
            // The charged tail preallocated all three Vec capacities for the
            // strict 32-operation maximum. No reserve/allocator call is permitted
            // after this point: append is a bounded in-place sorted insertion.
            let owner = Arc::get_mut(&mut self.tail).ok_or(GraphError::SharedDeltaTailMutation)?;
            let tail = &owner.tail;
            if tail.records.len() >= DELTA_CHUNK_MAX_OPERATIONS
                || tail.records.capacity() < DELTA_CHUNK_MAX_OPERATIONS
                || tail.by_source.capacity() < DELTA_CHUNK_MAX_OPERATIONS
                || tail.by_key.capacity() < DELTA_CHUNK_MAX_OPERATIONS
            {
                return Err(GraphError::CorruptDeltaIndex);
            }

            let record_index = tail.records.len();
            let source_entry = DeltaSourceIndex {
                source,
                record_index,
            };
            let source_position = match tail.by_source.binary_search(&source_entry) {
                Ok(_) => return Err(GraphError::CorruptDeltaIndex),
                Err(position) => position,
            };
            let key_position = match tail
                .by_key
                .binary_search_by_key(&key, |(candidate, _)| *candidate)
            {
                Ok(_) => return Err(GraphError::CorruptDeltaIndex),
                Err(position) => position,
            };

            // The only resource delta for an append inside this fixed-capacity
            // owner is one prefix node. Admission precedes all three in-place
            // inserts; no nested index Vec exists to retain capacity on failure.
            owner.allocation_lease.grow(ResourceVector {
                prefix_nodes: 1,
                ..ResourceVector::default()
            })?;
            let tail = &mut owner.tail;
            tail.by_source.insert(source_position, source_entry);
            tail.by_key.insert(key_position, (key, record_index));
            tail.records.push(DeltaEntry {
                record,
                source,
                prefix_id,
                prefix_digest,
            });
            tail.estimated_bytes = next_tail_bytes;
        }

        self.last_sequence = expected;
        self.prefix_id = prefix_id;
        self.prefix_digest = prefix_digest;
        self.operation_count = next_operation_count;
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
        let mut row_indexes: Vec<(&[DeltaEntry], &[DeltaSourceIndex])> = Vec::new();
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
            let indices = chunk.source_indices(source);
            if !indices.is_empty() {
                count = count
                    .checked_add(indices.len())
                    .ok_or(GraphError::GenerationOverflow)?;
                row_indexes.push((chunk.records.as_slice(), indices));
            }
            current = chunk.parent.as_deref();
        }

        charge_physical_work(stats, budget, 1)?;
        stats.delta_index_probes = stats
            .delta_index_probes
            .checked_add(1)
            .ok_or(GraphError::GenerationOverflow)?;
        let tail_indices = self.tail.source_indices(source);
        if !tail_indices.is_empty() {
            count = count
                .checked_add(tail_indices.len())
                .ok_or(GraphError::GenerationOverflow)?;
            row_indexes.push((self.tail.records.as_slice(), tail_indices));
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
            for source_index in indices {
                let entry = records
                    .get(source_index.record_index)
                    .ok_or(GraphError::CorruptDeltaIndex)?;
                if entry.source != source_index.source {
                    return Err(GraphError::CorruptDeltaIndex);
                }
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
        if journal.operation_count > delta_budget.max_operations {
            return Err(GraphError::DeltaOverlayFull {
                capacity: delta_budget.max_operations,
            });
        }
        if journal.chunk_count > DELTA_MAX_SEALED_CHUNKS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_MAX_SEALED_CHUNKS,
            });
        }
        if journal.branch.depth == 0 || journal.branch.depth > DELTA_MAX_BRANCH_DEPTH {
            return Err(GraphError::ReplayBranchMismatch);
        }
        if journal.tail.records.len() > DELTA_CHUNK_MAX_OPERATIONS {
            return Err(GraphError::DeltaChunkChainFull {
                max_chunks: DELTA_CHUNK_MAX_OPERATIONS,
            });
        }

        // Reserve validation/index/scratch before constructing Vec/BTreeMap/Set
        // working state. This is a conservative application-accounted model, not
        // a claim about allocator usable bytes or process RSS. Existing immutable
        // journal chunks remain Arc-shared and are not charged a second time.
        let per_operation_scratch = std::mem::size_of::<DeltaEntry>()
            .checked_add(std::mem::size_of::<(VertexKey, usize)>())
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(EdgeKey, usize)>()))
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(EdgeKey, VertexKey)>()))
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<u64>()))
            .ok_or(GraphError::GenerationOverflow)?;
        let operation_scratch = journal
            .operation_count
            .checked_mul(per_operation_scratch)
            .ok_or(GraphError::GenerationOverflow)?;
        let chunk_scratch = journal
            .chunk_count
            .checked_mul(std::mem::size_of::<&DeltaChunk>())
            .ok_or(GraphError::GenerationOverflow)?;
        let branch_scratch = journal
            .branch
            .depth
            .checked_mul(std::mem::size_of::<Arc<JournalBranch>>())
            .ok_or(GraphError::GenerationOverflow)?;
        let replay_scratch_bytes = operation_scratch
            .checked_add(chunk_scratch)
            .and_then(|bytes| bytes.checked_add(branch_scratch))
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<GraphGeneration>()))
            .ok_or(GraphError::GenerationOverflow)?;
        let _replay_lease = base
            .resource_governor
            .try_reserve(ResourceVector {
                retained_bytes: u64::try_from(replay_scratch_bytes)
                    .map_err(|_| GraphError::GenerationOverflow)?,
                replay_candidates: 1,
                ..ResourceVector::default()
            })?
            .commit()?;

        let ordered_chunks = ordered_chunk_chain(journal.chunk_root.as_ref(), journal.chunk_count)?;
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
            journal.journal_lineage_id,
            // Replay begins at the root of the branch DAG. It advances to child
            // branches only when the corresponding exact fork-anchor is reached.
            Arc::clone(root_branch),
            journal.root_prefix_id,
            journal.root_prefix_digest,
            branch_path.len(),
            Arc::clone(&base.resource_governor),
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
                || chunk.parent_chunk_id != previous_chunk.as_ref().map(|parent| parent.chunk_id)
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
            let mut observed_by_source = Vec::new();
            observed_by_source
                .try_reserve_exact(chunk.records.len())
                .map_err(|_| GraphError::AllocationFailed)?;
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
                let expected_prefix_digest = prefix_next_digest(PrefixDigestInput {
                    parent_digest: delta.prefix_digest,
                    parent_prefix_id: delta.prefix_id,
                    namespace: base.graph_namespace_id,
                    base_identity: base.base_identity,
                    base_snapshot_digest: base.base_snapshot_digest,
                    lineage: journal.journal_lineage_id,
                    branch: delta.branch.id,
                    sequence: entry.record.sequence,
                    source: entry.source,
                    mutation: &entry.record.mutation,
                });
                if entry.prefix_id == delta.prefix_id
                    || !seen_prefix_tokens.insert(entry.prefix_id.0.get())
                    || entry.prefix_digest != expected_prefix_digest
                {
                    return Err(GraphError::ReplayPrefixDigestMismatch);
                }
                delta.prefix_id = entry.prefix_id;
                delta.prefix_digest = entry.prefix_digest;
                observed_by_source.push(DeltaSourceIndex {
                    source: entry.source,
                    record_index: index,
                });
                observed_by_key.insert(key, index);
                expected_sequence = expected_sequence
                    .checked_add(1)
                    .ok_or(GraphError::GenerationOverflow)?;
                version = version
                    .checked_add(1)
                    .ok_or(GraphError::GenerationOverflow)?;
            }
            observed_by_source.sort_unstable();
            if observed_by_source != chunk.by_source
                || observed_by_key.into_iter().collect::<Vec<_>>() != chunk.by_key
            {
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
                        + std::mem::size_of::<DeltaSourceIndex>()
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
            delta.append(&base, record, Some((entry.prefix_id, entry.prefix_digest)))?;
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
            base_identity: self.base.base_identity,
            base_snapshot_digest: self.base.base_snapshot_digest,
            base_generation: self.base.base_generation,
            journal_lineage_id: self.delta.journal_lineage_id,
            branch: Arc::clone(&self.delta.branch),
            root_prefix_id: self.delta.root_prefix_id,
            root_prefix_digest: self.delta.root_prefix_digest,
            prefix_id: self.delta.prefix_id,
            prefix_digest: self.delta.prefix_digest,
            chunk_root: self.delta.chunk_root.clone(),
            chunk_count: self.delta.chunk_count,
            tail: Arc::clone(&self.delta.tail),
            last_sequence: self.delta.last_sequence,
            operation_count: self.delta.operation_count,
        }
    }

    fn fork_candidate_generation(&self) -> Result<Self, GraphError> {
        // GraphGeneration::clone is a cheap immutable handle. A writer must
        // explicitly reserve and copy its private mutable tail before appending.
        let mut delta = self.delta.fork_copy(&self.base)?;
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
        // Sealing transfers the old tail's three Vec allocations into the chunk
        // and leaves its ChargedDeltaTail empty. Reserve the successor writer's
        // fixed-capacity owner before that transfer; also repair a previously
        // sealed/empty owner whose capacities are zero.
        let needs_replacement_tail = delta.tail.records.capacity() < DELTA_CHUNK_MAX_OPERATIONS
            || delta.tail.by_source.capacity() < DELTA_CHUNK_MAX_OPERATIONS
            || delta.tail.by_key.capacity() < DELTA_CHUNK_MAX_OPERATIONS;
        if !delta.tail.records.is_empty() || needs_replacement_tail {
            let replacement_tail = Arc::new(ChargedDeltaTail::empty(&self.base.resource_governor)?);
            if !delta.tail.records.is_empty() {
                delta.seal_tail(&self.base)?;
            }
            delta.tail = replacement_tail;
        }
        let next_bytes = delta
            .estimated_bytes
            .checked_add(std::mem::size_of::<JournalBranch>())
            .ok_or(GraphError::GenerationOverflow)?;
        let parent_branch = Arc::clone(&delta.branch);
        delta.branch = JournalBranch::fork(
            parent_branch,
            delta.prefix_id,
            delta.prefix_digest,
            delta.last_sequence,
            &self.base.resource_governor,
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
            #[cfg(test)]
            _drop_probe: AllocationChargeDropProbe::new(&builder_lease, "GraphCandidateBuilder"),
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

        // Admit the materialization/identity-history working set before
        // to_scalar_graph(), ordered-chunk collection or BTreeMap/Set creation.
        // The replacement CSR reserves its own retained output and constructor
        // scratch before allocating; this lease covers the distinct compaction
        // working set while the old base (and any reader pins) remains charged.
        let vertex_count = self.base.vertex_count();
        let edge_count_upper = self
            .base
            .edge_catalog
            .entries
            .len()
            .checked_add(self.delta.operation_count)
            .ok_or(GraphError::GenerationOverflow)?;
        let history_count_upper = edge_count_upper;
        let vertex_unit = std::mem::size_of::<VertexKey>()
            .checked_mul(3)
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(VertexKey, u32)>()))
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<u32>()))
            .ok_or(GraphError::GenerationOverflow)?;
        let edge_unit = std::mem::size_of::<EdgeRecord>()
            .checked_mul(3)
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(EdgeKey, EdgeRecord)>() * 2))
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<(EdgeKey, VertexKey)>() * 2))
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<EdgeKey>() * 2))
            .and_then(|bytes| bytes.checked_add(std::mem::size_of::<usize>() * 8))
            .ok_or(GraphError::GenerationOverflow)?;
        let vertex_scratch = vertex_count
            .checked_mul(vertex_unit)
            .ok_or(GraphError::GenerationOverflow)?;
        let edge_scratch = edge_count_upper
            .checked_mul(edge_unit)
            .ok_or(GraphError::GenerationOverflow)?;
        let history_scratch = history_count_upper
            .checked_mul(
                std::mem::size_of::<EdgeKey>()
                    + std::mem::size_of::<(EdgeKey, VertexKey)>()
                    + std::mem::size_of::<usize>() * 6,
            )
            .ok_or(GraphError::GenerationOverflow)?;
        let chunk_scratch = self
            .delta
            .chunk_count
            .checked_mul(std::mem::size_of::<&DeltaChunk>())
            .ok_or(GraphError::GenerationOverflow)?;
        let compaction_scratch_bytes = vertex_scratch
            .checked_add(edge_scratch)
            .and_then(|bytes| bytes.checked_add(history_scratch))
            .and_then(|bytes| bytes.checked_add(chunk_scratch))
            .ok_or(GraphError::GenerationOverflow)?;
        let _compaction_lease = self
            .base
            .resource_governor
            .try_reserve(ResourceVector {
                retained_bytes: u64::try_from(compaction_scratch_bytes)
                    .map_err(|_| GraphError::GenerationOverflow)?,
                compaction_candidates: 1,
                ..ResourceVector::default()
            })?
            .commit()?;
        // Declared before every compaction payload local: reverse local-drop order
        // must destroy the scalar graph and history buffers before this probe, while
        // the committed scratch lease is still an Allocation. The lease itself drops
        // after the probe and releases the scratch capacity only then.
        #[cfg(test)]
        let _compaction_scratch_drop_probe = AllocationChargeDropProbe::new(
            &_compaction_lease,
            "GraphGeneration compaction scratch locals",
        );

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
        let base = Arc::new(SegmentedCsr::from_scalar_graph_with_history_using_governor(
            version,
            &scalar,
            self.base.segment_vertex_limit(),
            ever_edge_keys,
            ever_edge_sources,
            self.base.graph_namespace_id,
            Arc::clone(&self.base.resource_governor),
        )?);
        let delta = DeltaOverlay::new(&base, self.delta.budget)?;
        // The returned CSR owns copies of ScalarGraph's vertex/edge payloads and only
        // shares the pre-existing namespace authority Arc. Drop the temporary
        // BTreeSet/BTreeMap backing while the compaction scratch lease remains live.
        drop(scalar);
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

            if let Some(edge) = next
                && let ControlFlow::Break(error) = visitor(edge)
            {
                return Ok(ControlFlow::Break(error));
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
    #[cfg(test)]
    _drop_probe: AllocationChargeDropProbe,
    /// Active-writer slot held until finish/drop; shared process-wide admission.
    /// MUST REMAIN LAST so the candidate's owner handles are dropped first.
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

        // Publication consumes one immutable candidate handle. It must not try
        // to mutate a tail shared with stale candidate clones/readers; make one
        // explicitly admitted private copy first, preserving the exact branch and
        // prefix identity, then seal that copy before the root swap.
        candidate.delta = candidate.delta.fork_copy(&candidate.base)?;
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

    #[test]
    fn each_journal_id_type_has_its_own_checked_counter_under_concurrency() {
        // Exercise one isolated copy per production typed counter. Never mutate
        // process-global statics, so tests remain independent under parallel execution.
        macro_rules! assert_domain {
            ($id_type:ident) => {{
                let next = Arc::new(AtomicU64::new(u64::MAX - 3));
                let barrier = Arc::new(Barrier::new(13));
                let workers = (0..12)
                    .map(|_| {
                        let next = Arc::clone(&next);
                        let barrier = Arc::clone(&barrier);
                        thread::spawn(move || {
                            barrier.wait();
                            $id_type::from_counter(next.as_ref())
                        })
                    })
                    .collect::<Vec<_>>();
                barrier.wait();
                let outcomes = workers
                    .into_iter()
                    .map(|worker| {
                        worker
                            .join()
                            .expect("typed ID issuer thread does not panic")
                    })
                    .collect::<Vec<_>>();
                let issued = outcomes
                    .iter()
                    .filter_map(|outcome| outcome.as_ref().ok().map(|id| id.0.get()))
                    .collect::<BTreeSet<_>>();
                assert_eq!(
                    issued,
                    [u64::MAX - 3, u64::MAX - 2, u64::MAX - 1]
                        .into_iter()
                        .collect()
                );
                assert_eq!(
                    outcomes.iter().filter(|outcome| outcome.is_err()).count(),
                    9
                );
                assert_eq!(next.load(Ordering::Relaxed), u64::MAX);
                assert_eq!(take_monotonic_id(next.as_ref()), Err(()));
                assert_eq!(next.load(Ordering::Relaxed), u64::MAX);
            }};
        }

        assert_domain!(BaseId);
        assert_domain!(JournalLineageId);
        assert_domain!(JournalBranchId);
        assert_domain!(JournalPrefixId);
        assert_domain!(ChunkId);
        assert_domain!(CatalogId);
    }

    #[test]
    fn journal_id_domains_allow_equal_raw_values_and_exhaust_independently() {
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        enum TypedJournalId {
            Base(BaseId),
            Lineage(JournalLineageId),
            Branch(JournalBranchId),
            Prefix(JournalPrefixId),
            Chunk(ChunkId),
            Catalog(CatalogId),
        }
        let raw = NonZeroU64::new(7).expect("nonzero fixture");
        let ids = [
            TypedJournalId::Base(BaseId(raw)),
            TypedJournalId::Lineage(JournalLineageId(raw)),
            TypedJournalId::Branch(JournalBranchId(raw)),
            TypedJournalId::Prefix(JournalPrefixId(raw)),
            TypedJournalId::Chunk(ChunkId(raw)),
            TypedJournalId::Catalog(CatalogId(raw)),
        ];
        assert_eq!(
            ids.into_iter().collect::<BTreeSet<_>>().len(),
            6,
            "equal numeric payloads remain six distinct typed identities"
        );

        // Exhausting BaseId cannot consume any of the other five typed streams.
        let exhausted_base = AtomicU64::new(u64::MAX);
        assert_eq!(take_monotonic_id(&exhausted_base), Err(()));
        assert_eq!(exhausted_base.load(Ordering::Relaxed), u64::MAX);
        let other_domains = [
            take_monotonic_id(&AtomicU64::new(1)).expect("lineage stream remains live"),
            take_monotonic_id(&AtomicU64::new(1)).expect("branch stream remains live"),
            take_monotonic_id(&AtomicU64::new(1)).expect("prefix stream remains live"),
            take_monotonic_id(&AtomicU64::new(1)).expect("chunk stream remains live"),
            take_monotonic_id(&AtomicU64::new(1)).expect("catalog stream remains live"),
        ];
        assert!(other_domains.iter().all(|value| value.get() == 1));
    }

    #[test]
    fn prefix_root_digest_domain_separates_equal_numeric_typed_ids() {
        let namespace = GraphNamespaceId(NonZeroU64::new(1).expect("namespace ID"));
        let digest = BaseSnapshotDigest([0x5a; 32]);
        let base_one = BaseId(NonZeroU64::new(1).expect("base ID"));
        let base_two = BaseId(NonZeroU64::new(2).expect("base ID"));
        let prefix_one = JournalPrefixId(NonZeroU64::new(1).expect("prefix ID"));
        let prefix_two = JournalPrefixId(NonZeroU64::new(2).expect("prefix ID"));
        let lineage = JournalLineageId(NonZeroU64::new(1).expect("lineage ID"));
        let branch = JournalBranchId(NonZeroU64::new(1).expect("branch ID"));

        let first = prefix_root_digest(
            namespace,
            &base_one,
            &prefix_two,
            digest,
            1,
            &lineage,
            &branch,
        );
        let swapped = prefix_root_digest(
            namespace,
            &base_two,
            &prefix_one,
            digest,
            1,
            &lineage,
            &branch,
        );
        assert_ne!(
            first, swapped,
            "BaseId and JournalPrefixId occupy distinct tagged fields even when their raw values overlap"
        );
        assert_eq!(
            first,
            prefix_root_digest(
                namespace,
                &base_one,
                &prefix_two,
                digest,
                1,
                &lineage,
                &branch,
            ),
            "identical typed tuple input produces a stable root digest"
        );

        let lineage_two = JournalLineageId(NonZeroU64::new(2).expect("lineage ID"));
        let branch_two = JournalBranchId(NonZeroU64::new(2).expect("branch ID"));
        let changed_lineage = prefix_root_digest(
            namespace,
            &base_one,
            &prefix_two,
            digest,
            1,
            &lineage_two,
            &branch,
        );
        let changed_branch = prefix_root_digest(
            namespace,
            &base_one,
            &prefix_two,
            digest,
            1,
            &lineage,
            &branch_two,
        );
        assert_ne!(
            first, changed_lineage,
            "JournalLineageId is a distinct tagged tuple field"
        );
        assert_ne!(
            first, changed_branch,
            "JournalBranchId is a distinct tagged tuple field"
        );

        // The same pair of raw values assigned to BaseId and JournalLineageId
        // in opposite positions must not collapse to the same tuple commitment.
        let base_lineage_forward = prefix_root_digest(
            namespace,
            &base_one,
            &prefix_one,
            digest,
            1,
            &lineage_two,
            &branch,
        );
        let base_lineage_reversed = prefix_root_digest(
            namespace,
            &base_two,
            &prefix_one,
            digest,
            1,
            &lineage,
            &branch,
        );
        assert_ne!(
            base_lineage_forward, base_lineage_reversed,
            "BaseId/JournalLineageId permutation changes the canonical typed tuple digest"
        );

        let lineage_branch_forward = prefix_root_digest(
            namespace,
            &base_one,
            &prefix_one,
            digest,
            1,
            &lineage_two,
            &branch,
        );
        let lineage_branch_reversed = prefix_root_digest(
            namespace,
            &base_one,
            &prefix_one,
            digest,
            1,
            &lineage,
            &branch_two,
        );
        assert_ne!(
            lineage_branch_forward, lineage_branch_reversed,
            "JournalLineageId/JournalBranchId permutation changes the canonical typed tuple digest"
        );
    }

    #[test]
    fn typed_replay_accepts_overlapping_base_lineage_branch_and_prefix_numbers() {
        let graph = fixture();
        let governor = isolated_governor();
        let generation =
            generation_with_governor(&graph, 2, DeltaBudget::new(8, 4096), Arc::clone(&governor));
        let base = Arc::clone(&generation.base);
        drop(generation);

        // Deliberately reuse BaseId's raw payload in three different typed domains.
        // Replay must bind the named fields and their digest tags, not infer uniqueness
        // or ordering from the underlying u64 values.
        let shared_raw = base.base_identity.0;
        let lineage_id = JournalLineageId(shared_raw);
        let branch_id = JournalBranchId(shared_raw);
        let prefix_id = JournalPrefixId(shared_raw);
        assert_eq!(lineage_id.0, shared_raw);
        assert_eq!(branch_id.0, shared_raw);
        assert_eq!(prefix_id.0, shared_raw);

        let branch_lease = Arc::new(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: std::mem::size_of::<JournalBranch>() as u64,
                    live_branches: 1,
                    prefix_nodes: 1,
                    ..ResourceVector::default()
                })
                .expect("overlapping-ID root branch is admitted")
                .commit()
                .expect("overlapping-ID root branch commits"),
        );
        let branch = Arc::new(JournalBranch {
            id: branch_id,
            parent: None,
            depth: 1,
            fork_parent_prefix_id: None,
            fork_parent_prefix_digest: None,
            fork_sequence: 0,
            _drop_probe: AllocationChargeDropProbe::new(
                branch_lease.as_ref(),
                "JournalBranch overlapping-ID replay fixture",
            ),
            _allocation_lease: branch_lease,
        });
        let root_prefix_digest = prefix_root_digest(
            base.graph_namespace_id,
            &base.base_identity,
            &prefix_id,
            base.base_snapshot_digest,
            base.base_generation,
            &lineage_id,
            &branch_id,
        );
        let journal = DeltaJournal {
            graph_namespace_id: base.graph_namespace_id,
            base_identity: base.base_identity,
            base_snapshot_digest: base.base_snapshot_digest,
            base_generation: base.base_generation,
            journal_lineage_id: lineage_id,
            branch,
            root_prefix_id: prefix_id,
            root_prefix_digest,
            prefix_id,
            prefix_digest: root_prefix_digest,
            chunk_root: None,
            chunk_count: 0,
            tail: Arc::new(ChargedDeltaTail::empty(&governor).expect("empty replay tail")),
            last_sequence: 0,
            operation_count: 0,
        };

        let replayed =
            GraphGeneration::replay(Arc::clone(&base), &journal, DeltaBudget::new(8, 4096))
                .expect("typed replay accepts equal raw values in distinct identity domains");
        let replayed_journal = replayed.journal();
        assert_eq!(replayed_journal.base_identity, base.base_identity);
        assert_eq!(replayed_journal.journal_lineage_id, lineage_id);
        assert_eq!(replayed_journal.branch.id, branch_id);
        assert_eq!(replayed_journal.root_prefix_id, prefix_id);
        assert_eq!(replayed_journal.prefix_id, prefix_id);
        assert_eq!(replayed_journal.prefix_digest, root_prefix_digest);
        assert_eq!(replayed.delta_len(), 0);
        assert_eq!(replayed.version(), base.base_generation());

        let other_raw = NonZeroU64::new(shared_raw.get() + 1).expect("adjacent typed ID");
        let mut wrong_lineage = journal.clone();
        wrong_lineage.journal_lineage_id = JournalLineageId(other_raw);
        assert!(matches!(
            GraphGeneration::replay(Arc::clone(&base), &wrong_lineage, DeltaBudget::new(8, 4096)),
            Err(GraphError::ReplayPrefixDigestMismatch)
        ));

        let mut wrong_branch = journal.clone();
        Arc::make_mut(&mut wrong_branch.branch).id = JournalBranchId(other_raw);
        assert!(matches!(
            GraphGeneration::replay(Arc::clone(&base), &wrong_branch, DeltaBudget::new(8, 4096)),
            Err(GraphError::ReplayPrefixDigestMismatch)
        ));

        let mut wrong_prefix = journal.clone();
        wrong_prefix.root_prefix_id = JournalPrefixId(other_raw);
        wrong_prefix.prefix_id = JournalPrefixId(other_raw);
        assert!(matches!(
            GraphGeneration::replay(Arc::clone(&base), &wrong_prefix, DeltaBudget::new(8, 4096)),
            Err(GraphError::ReplayPrefixDigestMismatch)
        ));
    }

    #[test]
    fn catalog_and_chunk_owners_preserve_typed_identity_when_raw_values_overlap() {
        let graph = fixture();
        let mut base = SegmentedCsr::from_scalar_graph(1, &graph, 2).expect("base fixture builds");
        let shared_raw = base.base_identity.0;
        Arc::get_mut(&mut base.edge_catalog)
            .expect("new base exclusively owns its catalog")
            .id = CatalogId(shared_raw);

        // The public local-edge capability carries two distinct newtypes even
        // when their raw numeric payloads are deliberately identical.
        let handle = base
            .local_edge_id_for_key(edge_key(10))
            .expect("live key resolves into base-scoped catalog handle");
        assert_eq!(handle.base_id.0, shared_raw);
        assert_eq!(handle.catalog_id.0, shared_raw);
        assert_eq!(
            base.resolve_local_edge_id(handle),
            Ok(edge_key(10)),
            "equal BaseId/CatalogId numbers remain valid distinct typed fields"
        );
        let mut wrong_catalog = handle;
        wrong_catalog.catalog_id = CatalogId(
            NonZeroU64::new(shared_raw.get() + 1).expect("adjacent catalog fixture is nonzero"),
        );
        assert_eq!(
            base.resolve_local_edge_id(wrong_catalog),
            Err(GraphError::StaleLocalEdgeId),
            "catalog-domain substitution is rejected despite a matching BaseId"
        );

        let base = Arc::new(base);
        let delta =
            DeltaOverlay::new(&base, DeltaBudget::new(128, 65_536)).expect("charged delta overlay");
        let root = GraphGeneration {
            version: base.base_generation(),
            base: Arc::clone(&base),
            delta,
            generation_identity: HeadId::fresh(),
            publication_parent: None,
            store_identity: None,
            journal_head_state: JournalHeadState::DetachedRoot,
        };
        let mut builder = root.fork_candidate().expect("exclusive writer branch");
        for sequence in 1..=33_u64 {
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge(50_000 + u128::from(sequence), 1, 5, 7),
                ))
                .expect("33 bounded records seal one immutable chunk and retain one tail entry");
        }
        let online = builder.finish();
        let expected_graph = online.to_scalar_graph().expect("online graph");
        let mut journal = online.journal();
        assert_eq!(journal.chunk_count, 1);
        assert_eq!(journal.tail.records.len(), 1);
        drop(online);

        // One real sealed chunk is now the sole Arc owner. Assign it the same raw
        // number as BaseId; ChunkId remains its own newtype and the chain is still
        // valid because this root chunk has no parent_chunk_id.
        {
            let chunk = Arc::get_mut(
                journal
                    .chunk_root
                    .as_mut()
                    .expect("one sealed chunk root exists"),
            )
            .expect("journal is sole owner of the sealed chunk root");
            chunk.chunk_id = ChunkId(shared_raw);
            assert_eq!(chunk.chunk_id.0, shared_raw);
        }

        // A wrong parent-chunk reference is rejected; the valid typed root ID then
        // replays with the same base/catalog/chunk owners and canonical graph state.
        Arc::get_mut(
            journal
                .chunk_root
                .as_mut()
                .expect("one sealed chunk root remains owned by the journal"),
        )
        .expect("sole journal chunk owner before malformed replay")
        .parent_chunk_id = Some(ChunkId(
            NonZeroU64::new(shared_raw.get().saturating_add(1))
                .expect("wrong parent chunk ID is nonzero"),
        ));
        assert_eq!(
            GraphGeneration::replay(Arc::clone(&base), &journal, DeltaBudget::new(128, 65_536),),
            Err(GraphError::ReplayBaseMismatch),
            "a root chunk cannot claim a parent just because the raw ID overlaps BaseId"
        );
        Arc::get_mut(
            journal
                .chunk_root
                .as_mut()
                .expect("one sealed chunk root remains owned by the journal"),
        )
        .expect("failed replay retained no chunk Arc clones")
        .parent_chunk_id = None;

        let replayed =
            GraphGeneration::replay(Arc::clone(&base), &journal, DeltaBudget::new(128, 65_536))
                .expect("typed Base/Catalog/Chunk owners replay with overlapping raw values");
        let replayed_journal = replayed.journal();
        assert_eq!(replayed_journal.base_identity.0, shared_raw);
        assert_eq!(
            replayed_journal
                .chunk_root
                .as_ref()
                .expect("replayed chunk root")
                .chunk_id
                .0,
            shared_raw
        );
        assert_eq!(
            replayed.base.edge_catalog.id.0, shared_raw,
            "the exact BaseId/CatalogId overlap survives the owner-bound replay"
        );
        assert_eq!(
            replayed.to_scalar_graph().expect("replayed graph"),
            expected_graph
        );
    }

    #[test]
    fn graph_namespace_id_domain_has_independent_max_sentinel_under_concurrent_issuance() {
        let next = Arc::new(AtomicU64::new(u64::MAX - 3));
        let barrier = Arc::new(Barrier::new(9));
        let mut workers = Vec::new();
        for _ in 0..8 {
            let next = Arc::clone(&next);
            let barrier = Arc::clone(&barrier);
            workers.push(thread::spawn(move || {
                barrier.wait();
                take_monotonic_id(next.as_ref()).map(GraphNamespaceId)
            }));
        }
        barrier.wait();

        let outcomes = workers
            .into_iter()
            .map(|worker| {
                worker
                    .join()
                    .expect("namespace issuer thread does not panic")
            })
            .collect::<Vec<_>>();
        let issued = outcomes
            .iter()
            .filter_map(|outcome| outcome.as_ref().ok().map(|id| id.0.get()))
            .collect::<BTreeSet<_>>();
        assert_eq!(
            issued,
            [u64::MAX - 3, u64::MAX - 2, u64::MAX - 1]
                .into_iter()
                .collect()
        );
        assert_eq!(
            outcomes.iter().filter(|outcome| outcome.is_err()).count(),
            5
        );
        assert_eq!(next.load(Ordering::Relaxed), u64::MAX);
    }

    fn test_resource_limits() -> ResourceVector {
        ResourceVector {
            // Fixed registry table for 2^16 live handles consumes 1 MiB at
            // configuration and stays charged for the entire governor lifetime.
            retained_bytes: 4 * 1024 * 1024,
            live_branches: 16,
            prefix_nodes: 128,
            active_builders: 4,
            live_bases: 4,
            replay_candidates: 2,
            compaction_candidates: 2,
            sealed_chunks: 16,
            ledger_records: 1 << 16,
        }
    }

    fn configured_governor(limits: ResourceVector) -> Arc<AmaiResourceGovernor> {
        let governor = AmaiResourceGovernor::unconfigured();
        governor
            .configure(ResourceBudgetRevision(1), limits)
            .expect("isolated governor configures once");
        governor
    }

    fn registry_baseline(governor: &Arc<AmaiResourceGovernor>) -> ResourceVector {
        governor
            .snapshot()
            .expect("configured registry baseline")
            .used
    }

    fn governor_next_id(governor: &Arc<AmaiResourceGovernor>) -> u64 {
        governor
            .state
            .lock()
            .expect("governor ticket sequence")
            .next_id
    }

    fn percentile_u128(samples: &[u128], percentile: usize) -> u128 {
        if samples.is_empty() {
            return 0;
        }
        let mut ordered = samples.to_vec();
        ordered.sort_unstable();
        let rank = (ordered.len() * percentile).div_ceil(100).max(1);
        ordered[rank - 1]
    }

    fn benchmark_resource_shape(index: usize) -> (ResourceVector, u64, u64) {
        let parent = match index % 4 {
            0 => ResourceVector {
                retained_bytes: 256,
                ..ResourceVector::default()
            },
            1 => ResourceVector {
                live_branches: 8,
                prefix_nodes: 16,
                ..ResourceVector::default()
            },
            2 => ResourceVector {
                active_builders: 8,
                live_bases: 4,
                sealed_chunks: 8,
                ..ResourceVector::default()
            },
            _ => ResourceVector {
                retained_bytes: 128,
                replay_candidates: 8,
                compaction_candidates: 4,
                ..ResourceVector::default()
            },
        };
        let (numerator, denominator) = match (index / 4) % 3 {
            0 => (1, 4),
            1 => (1, 2),
            _ => (3, 4),
        };
        (parent, numerator, denominator)
    }

    fn benchmark_split_amount(
        parent: ResourceVector,
        numerator: u64,
        denominator: u64,
    ) -> ResourceVector {
        ResourceVector {
            retained_bytes: parent.retained_bytes / denominator * numerator,
            live_branches: parent.live_branches / denominator * numerator,
            prefix_nodes: parent.prefix_nodes / denominator * numerator,
            active_builders: parent.active_builders / denominator * numerator,
            live_bases: parent.live_bases / denominator * numerator,
            replay_candidates: parent.replay_candidates / denominator * numerator,
            compaction_candidates: parent.compaction_candidates / denominator * numerator,
            sealed_chunks: parent.sealed_chunks / denominator * numerator,
            ..ResourceVector::default()
        }
    }

    fn run_resource_governor_benchmark_operation(
        governor: &Arc<AmaiResourceGovernor>,
        operation_index: usize,
    ) {
        let (parent_amount, numerator, denominator) = benchmark_resource_shape(operation_index);
        let split_amount = benchmark_split_amount(parent_amount, numerator, denominator);
        let mut parent = governor
            .try_reserve(parent_amount)
            .expect("mixed-churn parent admission")
            .commit()
            .expect("mixed-churn parent commit");
        let child = parent
            .split_off(split_amount)
            .expect("mixed-churn child split");
        drop(child);
        drop(parent);
    }

    fn report_benchmark_distribution(label: &str, samples: &[u128], unit: &str) {
        eprintln!(
            "{label}: n={} p50={}{} p95={}{} p99={}{} max={}{}",
            samples.len(),
            percentile_u128(samples, 50),
            unit,
            percentile_u128(samples, 95),
            unit,
            percentile_u128(samples, 99),
            unit,
            samples.iter().copied().max().unwrap_or_default(),
            unit,
        );
    }

    #[test]
    fn resource_governor_benchmark_metrics_guard_is_thread_local_and_unwind_safe() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let unwind = catch_unwind(AssertUnwindSafe(|| {
            let _guard = begin_resource_governor_benchmark_metrics(4, 4);
            assert!(resource_governor_benchmark_enabled());
            record_resource_registry_probe_count(91);
            record_resource_governor_lock_sample((7, 11));
            let unrelated = thread::spawn(|| {
                assert!(
                    !resource_governor_benchmark_enabled(),
                    "benchmark TLS is not inherited by an unrelated worker"
                );
                record_resource_registry_probe_count(123);
                assert_eq!(take_resource_registry_probe_count(), None);
            });
            unrelated
                .join()
                .expect("unrelated thread does not share benchmark TLS");
            panic!("exercise RAII metrics cleanup during unwind");
        }));
        assert!(unwind.is_err());
        assert!(
            !resource_governor_benchmark_enabled(),
            "unwind always disables the same-thread metrics scope"
        );
        assert_eq!(take_resource_registry_probe_count(), None);

        let guard = begin_resource_governor_benchmark_metrics(4, 4);
        assert!(resource_governor_benchmark_enabled());
        record_resource_registry_probe_count(3);
        assert_eq!(take_resource_registry_probe_count(), Some(3));
        record_resource_governor_probe_sample(3);
        record_resource_governor_lock_sample((5, 9));
        let metrics = guard.finish();
        assert_eq!(metrics.0, vec![(5, 9)]);
        assert_eq!(metrics.1, vec![3]);
        assert_eq!(metrics.2, (5, 9, 1));
        assert!(
            !resource_governor_benchmark_enabled(),
            "sequential scopes do not inherit stale enable state"
        );
    }

    #[test]
    fn resource_ticket_registry_zero_is_the_only_encoded_vacant_sentinel() {
        assert_eq!(
            ResourceTicketRegistry::kind_of_word(0),
            None,
            "zero is the vacant-slot sentinel"
        );
        for id in [1_u64, 2, 0x1234_5678, RESOURCE_REGISTRY_KIND_BIT - 2] {
            for kind in [
                ResourceRegistryKind::Reservation,
                ResourceRegistryKind::Allocation,
            ] {
                let word = ResourceTicketRegistry::encoded(id, kind)
                    .expect("every in-domain nonzero ID has a valid tagged encoding");
                assert_ne!(
                    word, 0,
                    "occupied encoding never aliases the vacant sentinel"
                );
                assert_eq!(
                    word & RESOURCE_REGISTRY_ID_MASK,
                    id,
                    "the low bits preserve the exact ticket identity"
                );
                assert_eq!(
                    ResourceTicketRegistry::kind_of_word(word),
                    Some(kind),
                    "the high bit round-trips the reservation/allocation kind"
                );
            }
        }
        assert_eq!(
            ResourceTicketRegistry::encoded(0, ResourceRegistryKind::Reservation),
            Err(GraphError::ResourceIdentityExhausted),
            "zero cannot be encoded as a live Reservation"
        );
        assert_eq!(
            ResourceTicketRegistry::encoded(0, ResourceRegistryKind::Allocation),
            Err(GraphError::ResourceIdentityExhausted),
            "zero cannot be encoded as a live Allocation"
        );
        assert_eq!(
            ResourceTicketRegistry::encoded(
                RESOURCE_REGISTRY_KIND_BIT,
                ResourceRegistryKind::Reservation,
            ),
            Err(GraphError::ResourceIdentityExhausted),
            "IDs cannot overlap the Allocation tag bit"
        );
        assert_eq!(
            ResourceTicketRegistry::encoded(
                RESOURCE_REGISTRY_KIND_BIT,
                ResourceRegistryKind::Allocation,
            ),
            Err(GraphError::ResourceIdentityExhausted),
            "IDs cannot overlap the Allocation tag bit"
        );
    }

    #[test]
    fn resource_ticket_registry_constructor_enforces_canonical_spare_slot_shape() {
        assert!(matches!(
            ResourceTicketRegistry::from_slots(
                ResourceSlots::try_new(4).expect("undersized physical table allocates"),
                4,
            ),
            Err(GraphError::InvalidResourceReservation),
        ));
        assert!(matches!(
            ResourceTicketRegistry::from_slots(
                ResourceSlots::try_new(16).expect("oversized physical table allocates"),
                4,
            ),
            Err(GraphError::InvalidResourceReservation),
        ));
        assert!(matches!(
            ResourceTicketRegistry::from_slots(ResourceSlots::default(), 1),
            Err(GraphError::InvalidResourceReservation),
        ));
        assert!(matches!(
            ResourceTicketRegistry::from_slots(
                ResourceSlots::try_new(2).expect("nonempty zero-capacity table"),
                0,
            ),
            Err(GraphError::InvalidResourceReservation),
        ));
        let mut prepopulated = ResourceSlots::try_new(8).expect("canonical extent");
        prepopulated.as_mut_slice()[3] =
            ResourceTicketRegistry::encoded(77, ResourceRegistryKind::Reservation)
                .expect("synthetic nonzero prepopulation");
        assert!(matches!(
            ResourceTicketRegistry::from_slots(prepopulated, 4),
            Err(GraphError::InvalidResourceReservation),
        ));

        let empty = ResourceTicketRegistry::from_slots(ResourceSlots::default(), 0)
            .expect("zero capacity has exactly zero slots");
        assert_eq!(empty.max_records, 0);
        assert_eq!(empty.live_records, 0);
        assert!(empty.slots.is_empty());

        let bounded = ResourceTicketRegistry::from_slots(
            ResourceSlots::try_new(8).expect("canonical four-record table"),
            4,
        )
        .expect("canonical table shape is accepted");
        assert_eq!(bounded.max_records, 4);
        assert_eq!(bounded.slots.len(), 8);
        assert!(bounded.slots.len() > bounded.max_records as usize);
    }

    #[test]
    fn resource_governor_benchmark_metrics_worker_reuse_after_unwind_drops_without_sampling() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 8,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
        let worker_governor = Arc::clone(&governor);
        thread::spawn(move || {
            let unwind = catch_unwind(AssertUnwindSafe(|| {
                let _metrics_guard = begin_resource_governor_benchmark_metrics(4, 4);
                assert!(resource_governor_benchmark_enabled());
                record_resource_registry_probe_count(17);
                let lease = worker_governor
                    .try_reserve(ResourceVector {
                        retained_bytes: 13,
                        ..ResourceVector::default()
                    })
                    .expect("lease admitted inside the temporary metrics scope")
                    .commit()
                    .expect("lease committed inside the temporary metrics scope");
                drop(lease);
                assert_ne!(
                    take_resource_governor_lock_aggregate(),
                    (0, 0, 0),
                    "the active scope records the first lease Drop"
                );
                panic!("reuse this same worker after metrics-scope unwind");
            }));
            assert!(unwind.is_err());
            assert!(
                !resource_governor_benchmark_enabled(),
                "worker reuse begins with metrics disabled after unwind"
            );
            assert_eq!(
                take_resource_registry_probe_count(),
                None,
                "unwind cleanup clears the old pending probe count"
            );
            assert_eq!(
                take_resource_governor_lock_aggregate(),
                (0, 0, 0),
                "unwind cleanup clears aggregate timing from the previous scope"
            );

            let unmeasured = worker_governor
                .try_reserve(ResourceVector {
                    retained_bytes: 19,
                    ..ResourceVector::default()
                })
                .expect("a later operation remains admissible without metrics")
                .commit()
                .expect("later allocation commits without metrics");
            drop(unmeasured);
            assert!(
                !resource_governor_benchmark_enabled(),
                "an unscoped Drop cannot reactivate benchmark metrics"
            );
            assert_eq!(
                take_resource_governor_lock_aggregate(),
                (0, 0, 0),
                "a lease Drop without an active scope produces no timing sample"
            );
            assert_eq!(
                take_resource_registry_probe_count(),
                None,
                "a lease Drop without an active scope publishes no insert probe"
            );
        })
        .join()
        .expect("worker remains reusable after caught metrics-scope unwind");

        assert_eq!(
            governor
                .snapshot()
                .expect("post-unwind worker snapshot")
                .used,
            baseline,
            "both measured and unmeasured leases refund exactly to the baseline"
        );
    }

    #[test]
    fn resource_lease_drop_metrics_are_attributed_to_executor_thread() {
        fn assert_send<T: Send>() {}
        assert_send::<ResourceLease>();

        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 8,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
        let lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 13,
                ..ResourceVector::default()
            })
            .expect("origin-thread reservation")
            .commit()
            .expect("origin-thread allocation");
        assert!(
            !resource_governor_benchmark_enabled(),
            "the lease creator has no active metrics scope"
        );

        let (executor_metrics_enabled_after_drop, lock_aggregate, lock_samples, probe_samples) =
            thread::spawn(move || {
                assert!(
                    !resource_governor_benchmark_enabled(),
                    "new worker starts with independent disabled TLS"
                );
                let metrics_guard = begin_resource_governor_benchmark_metrics(1, 0);
                assert!(resource_governor_benchmark_enabled());
                drop(lease);
                let metrics = metrics_guard.finish();
                (
                    resource_governor_benchmark_enabled(),
                    metrics.2,
                    metrics.0,
                    metrics.1,
                )
            })
            .join()
            .expect("cross-thread lease drop does not panic");

        assert!(
            !executor_metrics_enabled_after_drop,
            "the executor-thread RAII scope is closed after Drop"
        );
        assert_eq!(
            lock_aggregate.2, 1,
            "Drop contributes exactly one lock sample"
        );
        assert!(
            lock_samples.is_empty(),
            "Drop does not allocate a Vec sample"
        );
        assert!(
            probe_samples.is_empty(),
            "Drop does not publish an insert probe"
        );
        assert!(
            !resource_governor_benchmark_enabled(),
            "the origin thread TLS remains independent and disabled"
        );
        assert_eq!(
            governor.snapshot().expect("cross-thread final refund").used,
            baseline,
            "the moved lease is refunded by its actual Drop executor"
        );
    }

    #[test]
    fn resource_slots_empty_state_is_aligned_and_slice_safe() {
        fn assert_send<T: Send>() {}
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send::<ResourceSlots>();
        assert_send::<ResourceGovernorState>();
        assert_send_sync::<Mutex<ResourceGovernorState>>();
        assert_send_sync::<AmaiResourceGovernor>();
        assert_send_sync::<Arc<AmaiResourceGovernor>>();

        let mut slots = ResourceSlots::default();
        assert_eq!(slots.len(), 0);
        assert!(slots.is_empty());
        assert_eq!(slots.requested_bytes(), 0);
        assert!(matches!(&slots, ResourceSlots::Empty));
        assert_eq!(
            (NonNull::<u64>::dangling().as_ptr() as usize) % std::mem::align_of::<u64>(),
            0
        );
        assert!(slots.as_slice().is_empty());
        assert!(slots.as_mut_slice().is_empty());
    }

    #[test]
    fn resource_slots_nonzero_extent_is_exact_and_zero_initialized() {
        let mut slots = ResourceSlots::try_new(3).expect("three slots allocate");
        let expected_layout = Layout::array::<u64>(3).expect("small fixed layout is valid");
        assert_eq!(slots.len(), 3);
        assert!(!slots.is_empty());
        assert!(matches!(
            &slots,
            ResourceSlots::Allocated { layout, .. } if *layout == expected_layout
        ));
        assert_eq!(slots.requested_bytes(), 3 * std::mem::size_of::<u64>());
        assert_eq!(slots.as_slice(), &[0, 0, 0]);

        slots.as_mut_slice().copy_from_slice(&[11, 22, 33]);
        assert_eq!(slots.as_slice(), &[11, 22, 33]);
        assert_eq!(
            slots.len(),
            3,
            "slice writes must not change allocation extent"
        );
        assert!(matches!(
            &slots,
            ResourceSlots::Allocated { layout, .. } if *layout == expected_layout
        ));
    }

    #[test]
    fn resource_registry_precharge_is_visible_during_unlocked_allocation() {
        use std::sync::mpsc;
        use std::time::Duration;

        let governor = Arc::new(AmaiResourceGovernor::unconfigured());
        let registry_bytes =
            ResourceTicketRegistry::minimum_bytes(4).expect("fixed registry minimum is known");
        let limits = ResourceVector {
            retained_bytes: registry_bytes as u64,
            ledger_records: 4,
            ..ResourceVector::default()
        };
        let (allocation_window_tx, allocation_window_rx) = mpsc::channel();
        let (resume_allocation_tx, resume_allocation_rx) = mpsc::channel();
        let worker_governor = Arc::clone(&governor);
        let hook_governor = Arc::clone(&worker_governor);
        let configure_worker = std::thread::spawn(move || {
            RESOURCE_REGISTRY_PRE_ALLOCATION_HOOK.with(|hook| {
                *hook.borrow_mut() = Some(Box::new(move || {
                    let state = hook_governor
                        .state
                        .try_lock()
                        .expect("governor mutex must be released before allocation begins");
                    assert_eq!(state.reserved.retained_bytes, registry_bytes as u64);
                    assert!(state.limits.is_none());
                    drop(state);
                    allocation_window_tx
                        .send(())
                        .expect("test observer remains connected");
                    resume_allocation_rx
                        .recv()
                        .expect("test observer releases allocation window");
                }));
            });
            let configured = worker_governor.configure(ResourceBudgetRevision(1), limits);
            let events = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().clone());
            let incomplete = RESOURCE_SLOTS_ALLOCATOR_EVENTS_INCOMPLETE.with(std::cell::Cell::get);
            (configured, events, incomplete, worker_governor)
        });

        let allocation_window = allocation_window_rx.recv_timeout(Duration::from_secs(2));
        if allocation_window.is_err() {
            let _ = resume_allocation_tx.send(());
            let worker_result = configure_worker.join();
            assert!(
                allocation_window.is_ok(),
                "configure must release the governor mutex before entering allocation"
            );
            let _ = worker_result.expect("configure worker terminates after a failed hook");
            unreachable!("allocation-window assertion above must fail");
        }

        let in_flight_snapshot = governor
            .snapshot()
            .expect("governor remains readable while allocation is paused");
        let second_configure = governor.configure(ResourceBudgetRevision(2), limits);
        let second_reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            })
            .err();
        let _ = resume_allocation_tx.send(());

        let (configured, worker_events, worker_incomplete, configured_governor) = configure_worker
            .join()
            .expect("configure worker completes without panic");
        assert_eq!(in_flight_snapshot.budget_revision, None);
        assert_eq!(in_flight_snapshot.used, ResourceVector::default());
        assert_eq!(
            in_flight_snapshot.reserved.retained_bytes,
            registry_bytes as u64
        );
        assert_eq!(in_flight_snapshot.reserved.ledger_records, 0);
        assert_eq!(
            second_configure,
            Err(GraphError::ResourceBudgetAlreadyConfigured),
            "the exact in-flight precharge excludes a second configure"
        );
        assert_eq!(
            second_reservation,
            Some(GraphError::ResourceGovernorUnavailable),
            "reservation admission remains closed until publication"
        );
        assert!(
            configured.is_ok(),
            "original configure publishes after allocation resumes"
        );
        assert!(
            !worker_incomplete,
            "allocation worker event recorder remains complete"
        );
        assert_eq!(worker_events.len(), 1);
        assert_eq!(worker_events[0].0, "alloc");
        assert_eq!(worker_events[0].2, registry_bytes);

        let published = configured_governor
            .snapshot()
            .expect("published governor snapshot");
        assert_eq!(published.budget_revision, Some(ResourceBudgetRevision(1)));
        assert_eq!(published.used.retained_bytes, registry_bytes as u64);
        assert_eq!(published.reserved, ResourceVector::default());
        drop(configured_governor);
        assert_resource_slots_allocator_recording_complete();
    }

    #[test]
    fn resource_registry_allocation_failure_rolls_back_precharge_and_is_retryable() {
        assert_resource_slots_allocator_recording_complete();
        let event_count_before =
            RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len());
        let governor = AmaiResourceGovernor::unconfigured();
        let minimum_bytes =
            ResourceTicketRegistry::minimum_bytes(4).expect("fixed registry minimum is known");
        FAIL_NEXT_RESOURCE_SLOTS_ALLOCATION.with(|fail_next| fail_next.set(true));

        assert_eq!(
            governor.configure(
                ResourceBudgetRevision(1),
                ResourceVector {
                    retained_bytes: minimum_bytes as u64,
                    ledger_records: 4,
                    ..ResourceVector::default()
                }
            ),
            Err(GraphError::AllocationFailed)
        );
        let failed = governor
            .snapshot()
            .expect("allocation failure rolls precharge back without poisoning");
        assert_eq!(failed.budget_revision, None);
        assert_eq!(failed.used, ResourceVector::default());
        assert_eq!(failed.reserved, ResourceVector::default());
        assert_resource_slots_allocator_recording_complete();
        assert_eq!(
            RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len()),
            event_count_before,
            "a null allocation result must not publish an owner or a deallocation event"
        );
        {
            let state = governor
                .state
                .lock()
                .expect("allocation failure leaves governor lock healthy");
            assert!(state.registry.slots.is_empty());
            assert_eq!(state.registry.live_records, 0);
        }

        governor
            .configure(
                ResourceBudgetRevision(2),
                ResourceVector {
                    retained_bytes: minimum_bytes as u64,
                    ledger_records: 4,
                    ..ResourceVector::default()
                },
            )
            .expect("same budget can be retried after allocation failure");
        let recovered = governor.snapshot().expect("retry publishes the registry");
        assert_eq!(recovered.used.retained_bytes, minimum_bytes as u64);
        assert_eq!(recovered.reserved, ResourceVector::default());
        assert_resource_slots_allocator_recording_complete();
    }

    #[test]
    fn resource_registry_publication_failure_after_allocation_deallocates_and_retries() {
        assert_resource_slots_allocator_recording_complete();
        let event_start = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len());
        let expected_registry_bytes =
            ResourceTicketRegistry::minimum_bytes(4).expect("fixed registry minimum is known");
        let governor = AmaiResourceGovernor::unconfigured();
        let limits = ResourceVector {
            retained_bytes: expected_registry_bytes as u64,
            ledger_records: 4,
            ..ResourceVector::default()
        };
        RESOURCE_SLOTS_PRECHARGE_AFTER_DEALLOC.with(|observed| observed.set(None));

        FAIL_NEXT_RESOURCE_REGISTRY_PUBLICATION.with(|fail_next| fail_next.set(true));
        assert_eq!(
            governor.configure(ResourceBudgetRevision(1), limits),
            Err(GraphError::ResourceReservationLost)
        );
        assert_eq!(
            RESOURCE_SLOTS_PRECHARGE_AFTER_DEALLOC.with(std::cell::Cell::get),
            Some(expected_registry_bytes as u64),
            "the exact allocation must be deallocated while its retained-byte precharge is still held"
        );
        let failed = governor
            .snapshot()
            .expect("post-allocation publication failure rolls back cleanly");
        assert_eq!(failed.budget_revision, None);
        assert_eq!(failed.used, ResourceVector::default());
        assert_eq!(failed.reserved, ResourceVector::default());
        {
            let state = governor
                .state
                .lock()
                .expect("publication failure leaves mutex healthy");
            assert!(state.registry.slots.is_empty());
            assert_eq!(state.registry.live_records, 0);
        }
        assert_resource_slots_allocator_recording_complete();

        let after_failure = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().clone());
        assert_eq!(after_failure.len(), event_start + 2);
        let failed_allocation = after_failure[event_start];
        let failed_deallocation = after_failure[event_start + 1];
        assert_eq!(failed_allocation.0, "alloc");
        assert_eq!(failed_deallocation.0, "dealloc");
        assert_ne!(failed_allocation.1, 0);
        assert_eq!(failed_allocation.2, expected_registry_bytes);
        assert_eq!(failed_allocation.3, std::mem::align_of::<u64>());
        assert_eq!(
            (
                failed_deallocation.1,
                failed_deallocation.2,
                failed_deallocation.3
            ),
            (
                failed_allocation.1,
                failed_allocation.2,
                failed_allocation.3
            ),
            "unpublished allocation must be deallocated exactly once with its original Layout"
        );

        governor
            .configure(ResourceBudgetRevision(2), limits)
            .expect("retry publishes a fresh registry after rollback");
        let recovered = governor.snapshot().expect("retry publishes the registry");
        assert_eq!(
            recovered.used.retained_bytes,
            expected_registry_bytes as u64
        );
        assert_eq!(recovered.reserved, ResourceVector::default());
        assert_resource_slots_allocator_recording_complete();
        let after_retry = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().clone());
        assert_eq!(after_retry.len(), event_start + 3);
        let retry_allocation = after_retry[event_start + 2];
        assert_eq!(retry_allocation.0, "alloc");
        assert_eq!(retry_allocation.2, expected_registry_bytes);

        let weak = Arc::downgrade(&governor);
        drop(governor);
        assert!(weak.upgrade().is_none());
        assert_resource_slots_allocator_recording_complete();
        let final_events = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().clone());
        assert_eq!(final_events.len(), event_start + 4);
        let retry_deallocation = final_events[event_start + 3];
        assert_eq!(retry_deallocation.0, "dealloc");
        assert_eq!(
            (
                retry_deallocation.1,
                retry_deallocation.2,
                retry_deallocation.3
            ),
            (retry_allocation.1, retry_allocation.2, retry_allocation.3),
            "retry allocation is released exactly once at final governor destruction"
        );
    }

    #[test]
    fn resource_slots_rejects_layout_overflow_before_allocation() {
        assert!(matches!(
            ResourceSlots::try_new(usize::MAX),
            Err(GraphError::GenerationOverflow)
        ));
    }

    #[test]
    fn resource_lease_drop_registry_failures_are_atomic_and_poisoned() {
        #[derive(Clone, Copy)]
        enum Corruption {
            MissingRecord,
            WrongKind,
            UnderflowingOwnerAmount,
            FullTableBeforeBackwardShift,
        }

        for corruption in [
            Corruption::MissingRecord,
            Corruption::WrongKind,
            Corruption::UnderflowingOwnerAmount,
            Corruption::FullTableBeforeBackwardShift,
        ] {
            let governor = configured_governor(ResourceVector {
                retained_bytes: 4096,
                prefix_nodes: 128,
                ledger_records: 8,
                ..ResourceVector::default()
            });
            let mut lease = governor
                .try_reserve(ResourceVector {
                    retained_bytes: 13,
                    prefix_nodes: 8,
                    ..ResourceVector::default()
                })
                .expect("resource owner reservation")
                .commit()
                .expect("resource owner allocation");
            let allocation_id = lease.id;
            let before_drop = {
                let mut state = governor
                    .state
                    .lock()
                    .expect("healthy governor before injected corruption");
                match corruption {
                    Corruption::MissingRecord => {
                        let index = state
                            .registry
                            .find_index(allocation_id)
                            .expect("exact allocation slot");
                        state.registry.slots.as_mut_slice()[index] = 0;
                    }
                    Corruption::WrongKind => {
                        let index = state
                            .registry
                            .find_index(allocation_id)
                            .expect("exact allocation slot");
                        state.registry.slots.as_mut_slice()[index] =
                            ResourceTicketRegistry::encoded(
                                allocation_id,
                                ResourceRegistryKind::Reservation,
                            )
                            .expect("same ID with wrong kind remains a valid encoding");
                    }
                    Corruption::UnderflowingOwnerAmount => {
                        // The lease owns the authoritative amount. An impossible
                        // over-report must fail checked subtraction before registry removal.
                        lease.amount.prefix_nodes += 1;
                    }
                    Corruption::FullTableBeforeBackwardShift => {
                        let slots = state.registry.slots.as_mut_slice();
                        for (index, word) in slots.iter_mut().enumerate() {
                            if *word == 0 {
                                *word = ResourceTicketRegistry::encoded(
                                    1_000_000 + index as u64,
                                    ResourceRegistryKind::Reservation,
                                )
                                .expect("synthetic bounded corruption slot");
                            }
                        }
                        assert_eq!(
                            state.registry.kind(allocation_id),
                            Some(ResourceRegistryKind::Allocation),
                            "the requested owner remains discoverable in a full corrupt table"
                        );
                    }
                }
                (
                    state.used,
                    state.reserved,
                    state.registry.slots.as_slice().to_vec(),
                    state.registry.live_records,
                )
            };

            drop(lease);

            let state = governor
                .state
                .lock()
                .expect("invariant poison is a logical fence, not std mutex poison");
            assert!(
                state.poisoned,
                "corrupt owner state must poison the governor"
            );
            assert_eq!(
                state.used, before_drop.0,
                "failed Drop never partially refunds used"
            );
            assert_eq!(
                state.reserved, before_drop.1,
                "failed Drop never modifies reserved accounting"
            );
            assert_eq!(
                state.registry.slots.as_slice(),
                before_drop.2.as_slice(),
                "failed registry removal is table-atomic"
            );
            assert_eq!(
                state.registry.live_records, before_drop.3,
                "failed Drop never decrements the record count"
            );
            drop(state);
            assert_eq!(
                governor
                    .try_reserve(ResourceVector {
                        retained_bytes: 1,
                        ..ResourceVector::default()
                    })
                    .err(),
                Some(GraphError::ResourceGovernorPoisoned),
                "all later admission fails closed after an invariant mismatch"
            );
        }
    }

    #[test]
    fn reservation_and_lease_drop_after_mutex_poison_are_non_panicking_and_conservative() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 4,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
        let mut lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 11,
                ..ResourceVector::default()
            })
            .expect("lease reservation")
            .commit()
            .expect("lease allocation");
        let reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 17,
                ..ResourceVector::default()
            })
            .expect("independent reservation remains pending");

        let poison = catch_unwind(AssertUnwindSafe(|| {
            let _guard = governor
                .state
                .lock()
                .expect("governor mutex initially healthy");
            panic!("intentional governor poison for Drop regression");
        }));
        assert!(poison.is_err());
        assert_eq!(
            governor.configure(
                ResourceBudgetRevision(2),
                ResourceVector {
                    retained_bytes: 8192,
                    ledger_records: 4,
                    ..ResourceVector::default()
                }
            ),
            Err(GraphError::ResourceGovernorPoisoned)
        );
        assert_eq!(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: 1,
                    ..ResourceVector::default()
                })
                .err(),
            Some(GraphError::ResourceGovernorPoisoned)
        );
        assert_eq!(
            lease.grow(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            }),
            Err(GraphError::ResourceGovernorPoisoned)
        );
        assert_eq!(
            lease
                .split_off(ResourceVector {
                    retained_bytes: 1,
                    ..ResourceVector::default()
                })
                .err(),
            Some(GraphError::ResourceGovernorPoisoned)
        );
        assert_eq!(
            lease.shrink_after_release(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            }),
            Err(GraphError::ResourceGovernorPoisoned)
        );
        let commit = catch_unwind(AssertUnwindSafe(|| reservation.commit()));
        assert!(matches!(
            commit,
            Ok(Err(GraphError::ResourceGovernorPoisoned))
        ));
        assert!(catch_unwind(AssertUnwindSafe(|| drop(lease))).is_ok());
        assert!(matches!(
            governor.snapshot(),
            Err(GraphError::ResourceGovernorPoisoned)
        ));

        // Inspect the poisoned state only inside this test. Production code does
        // not recover it or clear poison; outstanding charges remain conservative.
        let state = match governor.state.lock() {
            Err(poisoned) => poisoned.into_inner(),
            Ok(_) => panic!("governor mutex poison must remain set"),
        };
        assert_eq!(state.used.retained_bytes, baseline.retained_bytes + 11);
        assert_eq!(state.used.ledger_records, 1);
        assert_eq!(state.reserved.retained_bytes, 17);
        assert_eq!(state.reserved.ledger_records, 1);
        assert_eq!(state.registry.live_records, 2);
    }

    #[test]
    fn final_lease_arc_drop_destroys_its_governor_owner() {
        assert_resource_slots_allocator_recording_complete();
        let event_start = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len());
        let expected_registry_bytes =
            ResourceTicketRegistry::minimum_bytes(2).expect("fixed registry minimum is known");
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 2,
            ..ResourceVector::default()
        });
        let lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 19,
                ..ResourceVector::default()
            })
            .expect("one retained allocation")
            .commit()
            .expect("one live lease pins the governor");
        let allocation_event = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| {
            let events = events.borrow();
            assert_eq!(events.len(), event_start + 1);
            events[event_start]
        });
        assert_eq!(allocation_event.0, "alloc");
        assert_ne!(allocation_event.1, 0);
        assert_eq!(allocation_event.2, expected_registry_bytes);
        assert_eq!(allocation_event.3, std::mem::align_of::<u64>());

        let weak = Arc::downgrade(&governor);
        drop(governor);
        assert_eq!(
            RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len()),
            event_start + 1,
            "the registry allocation must stay live while a lease still owns the governor"
        );
        assert!(
            weak.upgrade().is_some(),
            "lease keeps its exact governor alive"
        );

        drop(lease);
        assert!(
            weak.upgrade().is_none(),
            "last lease drop releases the governor"
        );
        let events = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().clone());
        assert_eq!(events.len(), event_start + 2);
        let deallocation_event = events[event_start + 1];
        assert_eq!(deallocation_event.0, "dealloc");
        assert_eq!(
            (
                deallocation_event.1,
                deallocation_event.2,
                deallocation_event.3
            ),
            (allocation_event.1, allocation_event.2, allocation_event.3),
            "the final owner must deallocate the identical pointer with the original Layout"
        );
        assert_resource_slots_allocator_recording_complete();
    }

    #[test]
    fn final_lease_cross_thread_drop_reports_exact_deallocation_event() {
        assert_resource_slots_allocator_recording_complete();
        let event_start = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len());
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 2,
            ..ResourceVector::default()
        });
        let lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 19,
                ..ResourceVector::default()
            })
            .expect("one retained allocation")
            .commit()
            .expect("one live lease pins the governor");
        let allocation_event = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| {
            let events = events.borrow();
            assert_eq!(events.len(), event_start + 1);
            events[event_start]
        });
        assert_eq!(allocation_event.0, "alloc");
        assert_ne!(allocation_event.1, 0);

        let weak = Arc::downgrade(&governor);
        drop(governor);
        assert!(
            weak.upgrade().is_some(),
            "the lease is the final strong owner"
        );

        // The last Arc and ResourceSlots allocation are destroyed on another
        // thread. Return that thread's event ledger and sticky completeness bit
        // before its TLS is torn down so the joining test can verify both.
        let (worker_events, worker_recording_incomplete) = thread::spawn(move || {
            drop(lease);
            let events = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().clone());
            let incomplete = RESOURCE_SLOTS_ALLOCATOR_EVENTS_INCOMPLETE.with(std::cell::Cell::get);
            (events, incomplete)
        })
        .join()
        .expect("worker releases final lease without panic");

        assert!(
            !worker_recording_incomplete,
            "worker must record every allocator event"
        );
        assert_eq!(worker_events.len(), 1);
        let deallocation_event = worker_events[0];
        assert_eq!(deallocation_event.0, "dealloc");
        assert_eq!(
            (
                deallocation_event.1,
                deallocation_event.2,
                deallocation_event.3
            ),
            (allocation_event.1, allocation_event.2, allocation_event.3),
            "cross-thread final Drop must deallocate the identical pointer/Layout exactly once"
        );
        assert!(
            weak.upgrade().is_none(),
            "worker dropped the final governor Arc"
        );
        assert_resource_slots_allocator_recording_complete();
    }

    #[test]
    fn final_lease_arc_drop_after_mutex_poison_deallocates_exactly_once() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        assert_resource_slots_allocator_recording_complete();
        let event_start = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len());
        let expected_registry_bytes =
            ResourceTicketRegistry::minimum_bytes(2).expect("fixed registry minimum is known");
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 2,
            ..ResourceVector::default()
        });
        let lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 19,
                ..ResourceVector::default()
            })
            .expect("one retained allocation")
            .commit()
            .expect("one live lease pins the governor");
        let allocation_event = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| {
            let events = events.borrow();
            assert_eq!(events.len(), event_start + 1);
            events[event_start]
        });
        assert_eq!(allocation_event.0, "alloc");
        assert_eq!(allocation_event.2, expected_registry_bytes);

        let poison = catch_unwind(AssertUnwindSafe(|| {
            let _guard = governor
                .state
                .lock()
                .expect("governor mutex initially healthy");
            panic!("intentional governor poison before final Arc release");
        }));
        assert!(poison.is_err());

        let weak = Arc::downgrade(&governor);
        drop(governor);
        assert!(
            weak.upgrade().is_some(),
            "lease remains the final strong owner"
        );
        assert_eq!(
            RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().len()),
            event_start + 1,
            "poison must not cause premature allocation destruction"
        );

        assert!(catch_unwind(AssertUnwindSafe(|| drop(lease))).is_ok());
        assert!(
            weak.upgrade().is_none(),
            "final poisoned lease releases governor"
        );
        let events = RESOURCE_SLOTS_ALLOCATOR_EVENTS.with(|events| events.borrow().clone());
        assert_eq!(events.len(), event_start + 2);
        let deallocation_event = events[event_start + 1];
        assert_eq!(deallocation_event.0, "dealloc");
        assert_eq!(
            (
                deallocation_event.1,
                deallocation_event.2,
                deallocation_event.3
            ),
            (allocation_event.1, allocation_event.2, allocation_event.3),
            "poisoned final drop deallocates the identical pointer/Layout exactly once"
        );
        assert_resource_slots_allocator_recording_complete();
    }

    #[test]
    fn dropping_live_handles_during_unwind_with_poisoned_mutex_does_not_double_panic() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 2,
            ..ResourceVector::default()
        });
        let lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 19,
                ..ResourceVector::default()
            })
            .expect("one retained allocation")
            .commit()
            .expect("one live lease pins the governor");
        let reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 23,
                ..ResourceVector::default()
            })
            .expect("one independent live reservation");
        let poison = catch_unwind(AssertUnwindSafe(|| {
            let _guard = governor
                .state
                .lock()
                .expect("governor mutex initially healthy");
            panic!("intentional governor poison before thread unwind");
        }));
        assert!(poison.is_err());

        let weak = Arc::downgrade(&governor);
        drop(governor);
        let joined = std::thread::spawn(move || {
            let _lease = lease;
            let _reservation = reservation;
            panic!("intentional unwind drops both poisoned live handles");
        })
        .join();
        assert!(
            joined.is_err(),
            "the test thread must observe its intentional panic"
        );
        assert!(
            weak.upgrade().is_none(),
            "the final handle Arc is released during unwinding without a second panic"
        );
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
    fn resource_registry_is_reserved_before_allocation_and_failed_config_is_retryable() {
        let governor = AmaiResourceGovernor::unconfigured();
        let minimum_bytes =
            ResourceTicketRegistry::minimum_bytes(4).expect("fixed registry minimum is known");
        assert_eq!(minimum_bytes, 64);

        assert_eq!(
            governor.configure(
                ResourceBudgetRevision(1),
                ResourceVector {
                    retained_bytes: (minimum_bytes - 1) as u64,
                    ledger_records: 4,
                    ..ResourceVector::default()
                }
            ),
            Err(GraphError::ResourceBudgetExceeded {
                resource: "retained_bytes",
                limit: (minimum_bytes - 1) as u64
            })
        );
        let after_rejection = governor
            .snapshot()
            .expect("failed config leaves clean state");
        assert_eq!(after_rejection.budget_revision, None);
        assert_eq!(after_rejection.used, ResourceVector::default());
        assert_eq!(after_rejection.reserved, ResourceVector::default());
        {
            let state = governor.state.lock().expect("registry remains unpublished");
            assert!(state.registry.slots.is_empty());
            assert_eq!(state.registry.live_records, 0);
        }

        governor
            .configure(
                ResourceBudgetRevision(2),
                ResourceVector {
                    retained_bytes: minimum_bytes as u64,
                    ledger_records: 4,
                    ..ResourceVector::default()
                },
            )
            .expect("retry succeeds with the exact fixed table charge");
        let configured = governor.snapshot().expect("configured fixed registry");
        assert_eq!(configured.used.retained_bytes, minimum_bytes as u64);
        assert_eq!(configured.used.ledger_records, 0);
        assert_eq!(configured.reserved, ResourceVector::default());
    }

    #[test]
    fn resource_ledger_record_limit_bounds_registry_growth_and_split() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 1,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
        let mut lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 100,
                ..ResourceVector::default()
            })
            .expect("one handle fits")
            .commit()
            .expect("reservation becomes allocation without a second ledger record");
        let before = governor.snapshot().expect("single record state");
        assert_eq!(before.used.ledger_records, 1);
        assert_eq!(before.reserved.ledger_records, 0);

        assert_eq!(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: 1,
                    ..ResourceVector::default()
                })
                .err(),
            Some(GraphError::ResourceBudgetExceeded {
                resource: "ledger_records",
                limit: 1
            })
        );
        assert!(
            matches!(
                lease.split_off(ResourceVector {
                    retained_bytes: 10,
                    ..ResourceVector::default()
                }),
                Err(GraphError::ResourceBudgetExceeded {
                    resource: "ledger_records",
                    limit: 1
                })
            ),
            "a split creates a second governor handle and must be admitted"
        );
        assert_eq!(
            governor.snapshot().expect("rejected handle growth").used,
            before.used,
            "a failed reserve/split must not mutate any ledger dimension"
        );

        drop(lease);
        assert_eq!(
            governor.snapshot().expect("last record released").used,
            baseline
        );
    }

    #[test]
    fn concurrent_split_and_reserve_cannot_oversubscribe_last_ledger_record() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 150,
            ledger_records: 2,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
        let parent = governor
            .try_reserve(ResourceVector {
                retained_bytes: 100,
                ..ResourceVector::default()
            })
            .expect("parent ticket")
            .commit()
            .expect("parent allocation");
        let parent = Arc::new(Mutex::new(parent));
        let barrier = Arc::new(Barrier::new(3));

        let split_worker = {
            let parent = Arc::clone(&parent);
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                parent
                    .lock()
                    .expect("parent lease mutex")
                    .split_off(ResourceVector {
                        retained_bytes: 10,
                        ..ResourceVector::default()
                    })
            })
        };
        let reserve_worker = {
            let governor = Arc::clone(&governor);
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                barrier.wait();
                governor.try_reserve(ResourceVector {
                    retained_bytes: 10,
                    ..ResourceVector::default()
                })
            })
        };

        barrier.wait();
        let split = split_worker.join().expect("split worker joins");
        let reserve = reserve_worker.join().expect("reserve worker joins");
        assert_ne!(split.is_ok(), reserve.is_ok());

        let snapshot = governor.snapshot().expect("one competing ticket won");
        assert_eq!(
            snapshot.used.ledger_records + snapshot.reserved.ledger_records,
            2
        );
        assert!(snapshot.used.retained_bytes + snapshot.reserved.retained_bytes <= 150);

        drop(split);
        drop(reserve);
        drop(parent);
        assert_eq!(
            governor
                .snapshot()
                .expect("all competing tickets released")
                .used,
            baseline
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("all competing tickets released")
                .reserved,
            ResourceVector::default()
        );
    }

    #[test]
    fn mem_forget_keeps_reservation_record_charged_for_process_lifetime() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 1,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
        let reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            })
            .expect("reservation admitted");
        std::mem::forget(reservation);

        let snapshot = governor
            .snapshot()
            .expect("forgotten reservation remains held");
        assert_eq!(snapshot.reserved.retained_bytes, 1);
        assert_eq!(snapshot.reserved.ledger_records, 1);
        assert_eq!(snapshot.used, baseline);
        assert_eq!(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: 1,
                    ..ResourceVector::default()
                })
                .err(),
            Some(GraphError::ResourceBudgetExceeded {
                resource: "ledger_records",
                limit: 1
            }),
            "no TTL or missing Drop may reclaim a forgotten live handle"
        );
    }

    #[test]
    fn resource_ticket_ids_are_monotonic_stale_safe_and_governor_bound() {
        let limits = ResourceVector {
            retained_bytes: 4096,
            ledger_records: 4,
            ..ResourceVector::default()
        };
        let governor_a = configured_governor(limits);
        let governor_b = configured_governor(limits);
        let baseline_a = registry_baseline(&governor_a);
        let baseline_b = registry_baseline(&governor_b);

        let first_a = governor_a
            .try_reserve(ResourceVector {
                retained_bytes: 10,
                ..ResourceVector::default()
            })
            .expect("first governor-A reservation")
            .commit()
            .expect("first governor-A allocation");
        let stale_id = first_a.id;
        assert!(Arc::ptr_eq(&first_a.governor, &governor_a));
        assert!(!Arc::ptr_eq(&first_a.governor, &governor_b));
        drop(first_a);

        assert_eq!(
            governor_a
                .state
                .lock()
                .expect("governor-A registry")
                .registry
                .kind(stale_id),
            None,
            "a released ticket ID must no longer resolve"
        );

        let second_a = governor_a
            .try_reserve(ResourceVector {
                retained_bytes: 11,
                ..ResourceVector::default()
            })
            .expect("second governor-A reservation")
            .commit()
            .expect("second governor-A allocation");
        let first_b = governor_b
            .try_reserve(ResourceVector {
                retained_bytes: 7,
                ..ResourceVector::default()
            })
            .expect("first governor-B reservation")
            .commit()
            .expect("first governor-B allocation");

        assert_ne!(
            second_a.id, stale_id,
            "a slot reuse never reuses a ticket ID"
        );
        assert_eq!(
            first_b.id, stale_id,
            "independent governors may issue the same numeric ID, but handles remain bound to their own Arc owner"
        );
        assert!(Arc::ptr_eq(&second_a.governor, &governor_a));
        assert!(Arc::ptr_eq(&first_b.governor, &governor_b));
        assert_eq!(
            governor_a
                .state
                .lock()
                .expect("governor-A registry")
                .registry
                .kind(stale_id),
            None
        );
        assert_eq!(
            governor_b
                .state
                .lock()
                .expect("governor-B registry")
                .registry
                .kind(first_b.id),
            Some(ResourceRegistryKind::Allocation)
        );

        let governor_b_while_pinned = governor_b.snapshot().expect("governor-B pinned").used;
        drop(second_a);
        assert_eq!(
            governor_b.snapshot().expect("governor-B isolated").used,
            governor_b_while_pinned,
            "dropping a governor-A handle cannot release a governor-B allocation"
        );

        drop(first_b);
        assert_eq!(
            governor_a.snapshot().expect("governor-A baseline").used,
            baseline_a
        );
        assert_eq!(
            governor_b.snapshot().expect("governor-B baseline").used,
            baseline_b
        );
    }

    #[test]
    fn same_governor_concurrent_ticket_issuance_keeps_registry_and_ledger_exact() {
        const WORKERS: usize = 32;
        let governor = configured_governor(test_resource_limits());
        let baseline = registry_baseline(&governor);
        let barrier = Arc::new(Barrier::new(WORKERS + 1));
        let workers = (0..WORKERS)
            .map(|index| {
                let governor = Arc::clone(&governor);
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    let charge = ResourceVector {
                        retained_bytes: (index as u64) + 1,
                        ..ResourceVector::default()
                    };
                    let lease = governor
                        .try_reserve(charge)
                        .expect("each bounded concurrent ticket reservation is admitted")
                        .commit()
                        .expect("each concurrent reservation commits once");
                    (charge, lease)
                })
            })
            .collect::<Vec<_>>();
        barrier.wait();

        let live = workers
            .into_iter()
            .map(|worker| worker.join().expect("ticket issuer thread does not panic"))
            .collect::<Vec<_>>();
        assert_eq!(live.len(), WORKERS);

        let mut ids = BTreeSet::new();
        let mut expected = baseline;
        for (charge, lease) in &live {
            assert!(Arc::ptr_eq(&lease.governor, &governor));
            assert!(
                ids.insert(lease.id),
                "one governor never issues a live ticket ID twice"
            );
            expected = expected
                .checked_add(*charge)
                .and_then(|value| {
                    value.checked_add(ResourceVector {
                        ledger_records: 1,
                        ..ResourceVector::default()
                    })
                })
                .expect("sum of admitted live ticket charges fits");
            assert_eq!(
                governor
                    .state
                    .lock()
                    .expect("governor registry")
                    .registry
                    .kind(lease.id),
                Some(ResourceRegistryKind::Allocation)
            );
        }
        assert_eq!(ids.len(), WORKERS);
        let charged = governor
            .snapshot()
            .expect("all concurrent allocations live");
        assert_eq!(charged.used, expected);
        assert_eq!(charged.reserved, ResourceVector::default());

        drop(live);
        let released = governor
            .snapshot()
            .expect("all concurrent ticket owners released");
        assert_eq!(released.used, baseline);
        assert_eq!(released.reserved, ResourceVector::default());
        assert_eq!(
            released.used.ledger_records, baseline.ledger_records,
            "all owner-local registry records are removed after final lease Drop"
        );
    }

    #[test]
    fn simultaneous_colliding_ticket_ids_refund_only_their_governor_exactly_once() {
        let limits = ResourceVector {
            retained_bytes: 4096,
            ledger_records: 4,
            ..ResourceVector::default()
        };
        let governor_a = configured_governor(limits);
        let governor_b = configured_governor(limits);
        let baseline_a = registry_baseline(&governor_a);
        let baseline_b = registry_baseline(&governor_b);
        let delta_a = ResourceVector {
            retained_bytes: 11,
            ..ResourceVector::default()
        };
        let delta_b = ResourceVector {
            retained_bytes: 7,
            ..ResourceVector::default()
        };
        let expected_a = baseline_a
            .checked_add(delta_a)
            .and_then(|used| {
                used.checked_add(ResourceVector {
                    ledger_records: 1,
                    ..ResourceVector::default()
                })
            })
            .expect("governor-A exact charged vector");
        let expected_b = baseline_b
            .checked_add(delta_b)
            .and_then(|used| {
                used.checked_add(ResourceVector {
                    ledger_records: 1,
                    ..ResourceVector::default()
                })
            })
            .expect("governor-B exact charged vector");

        let lease_a = Arc::new(
            governor_a
                .try_reserve(delta_a)
                .expect("governor-A reservation")
                .commit()
                .expect("governor-A allocation"),
        );
        let lease_b = Arc::new(
            governor_b
                .try_reserve(delta_b)
                .expect("governor-B reservation")
                .commit()
                .expect("governor-B allocation"),
        );
        let colliding_id = lease_a.id;
        assert_eq!(
            lease_b.id, colliding_id,
            "independent governors may hold the same numeric ticket ID concurrently"
        );
        assert!(Arc::ptr_eq(&lease_a.governor, &governor_a));
        assert!(Arc::ptr_eq(&lease_b.governor, &governor_b));
        assert_eq!(governor_a.snapshot().expect("A charged").used, expected_a);
        assert_eq!(governor_b.snapshot().expect("B charged").used, expected_b);
        assert_eq!(
            governor_a
                .state
                .lock()
                .expect("A registry")
                .registry
                .kind(colliding_id),
            Some(ResourceRegistryKind::Allocation)
        );
        assert_eq!(
            governor_b
                .state
                .lock()
                .expect("B registry")
                .registry
                .kind(colliding_id),
            Some(ResourceRegistryKind::Allocation)
        );

        // Drop one of two Arc owners first. The exact A charge must remain live;
        // B's colliding numeric ID and its different charge are independent.
        let final_a_owner = Arc::clone(&lease_a);
        drop(lease_a);
        assert_eq!(
            governor_a.snapshot().expect("A still pinned").used,
            expected_a
        );
        assert_eq!(
            governor_b.snapshot().expect("B remains pinned").used,
            expected_b
        );

        // Release A's final owner on another thread with a deterministic barrier.
        // B remains live with the same numeric ID during the entire cross-thread Drop.
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = Arc::clone(&barrier);
        let worker = thread::spawn(move || {
            worker_barrier.wait();
            drop(final_a_owner);
        });
        barrier.wait();
        worker
            .join()
            .expect("final governor-A lease drop does not panic");

        let a_after_release = governor_a.snapshot().expect("A exact baseline after Drop");
        assert_eq!(a_after_release.used, baseline_a);
        assert_eq!(a_after_release.reserved, ResourceVector::default());
        assert_eq!(
            governor_a
                .state
                .lock()
                .expect("A registry after Drop")
                .registry
                .kind(colliding_id),
            None,
            "A's final Drop removes only A's owner-local ticket"
        );

        let b_while_a_released = governor_b.snapshot().expect("B survives A Drop");
        assert_eq!(b_while_a_released.used, expected_b);
        assert_eq!(b_while_a_released.reserved, ResourceVector::default());
        assert_eq!(
            governor_b
                .state
                .lock()
                .expect("B registry while A released")
                .registry
                .kind(colliding_id),
            Some(ResourceRegistryKind::Allocation),
            "A's colliding numeric ID cannot release or erase B's ticket"
        );

        drop(lease_b);
        let b_after_release = governor_b.snapshot().expect("B exact baseline after Drop");
        assert_eq!(b_after_release.used, baseline_b);
        assert_eq!(b_after_release.reserved, ResourceVector::default());
        assert_eq!(
            governor_b
                .state
                .lock()
                .expect("B registry after Drop")
                .registry
                .kind(colliding_id),
            None
        );
    }

    #[test]
    fn concurrent_governor_admission_and_final_refund_share_one_linearization_boundary() {
        let limits = test_resource_limits();
        let governor = configured_governor(limits);
        let baseline = registry_baseline(&governor);
        let headroom = limits
            .retained_bytes
            .checked_sub(baseline.retained_bytes)
            .expect("configured baseline fits its retained-byte limit");
        assert!(headroom > 128);
        let pressure_bytes = headroom - 64;
        let pressure = governor
            .try_reserve(ResourceVector {
                retained_bytes: pressure_bytes,
                ..ResourceVector::default()
            })
            .expect("pressure allocation consumes all but 64 bytes")
            .commit()
            .expect("pressure allocation commits");
        let pressure_id = pressure.id;
        let pressure_owner = Arc::new(pressure);
        let final_pressure_owner = Arc::clone(&pressure_owner);
        drop(pressure_owner);
        let next_id_before_race = governor_next_id(&governor);
        let before = governor.snapshot().expect("pressure state before race");
        assert_eq!(
            before.used.retained_bytes,
            baseline.retained_bytes + pressure_bytes
        );
        assert_eq!(before.used.ledger_records, baseline.ledger_records + 1);
        assert_eq!(before.reserved, ResourceVector::default());

        // Hold the exact state/registry mutex while both workers announce that they
        // are about to enter their operation. Releasing it lets admission and final
        // refund contend for the same linearization boundary.
        let held_state = governor
            .state
            .lock()
            .expect("hold governor linearization mutex");
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let reserve_governor = Arc::clone(&governor);
        let reserve_ready = ready_tx.clone();
        let reserve_worker = thread::spawn(move || {
            reserve_ready
                .send(())
                .expect("admission worker is observed ready");
            reserve_governor
                .try_reserve(ResourceVector {
                    retained_bytes: 128,
                    ..ResourceVector::default()
                })
                .and_then(ResourceReservation::commit)
        });
        let drop_ready = ready_tx;
        let drop_worker = thread::spawn(move || {
            drop_ready
                .send(())
                .expect("refund worker is observed ready");
            drop(final_pressure_owner);
        });
        ready_rx.recv().expect("admission worker reached lock gate");
        ready_rx.recv().expect("refund worker reached lock gate");
        drop(held_state);

        let admission = reserve_worker
            .join()
            .expect("concurrent admission worker does not panic");
        drop_worker
            .join()
            .expect("concurrent final refund worker does not panic");

        let after_race = governor.snapshot().expect("coherent post-race snapshot");
        assert_eq!(after_race.reserved, ResourceVector::default());
        assert_eq!(
            governor
                .state
                .lock()
                .expect("post-race registry")
                .registry
                .kind(pressure_id),
            None,
            "final refund removes A regardless of which operation acquired the mutex first"
        );
        let expected_b = baseline
            .checked_add(ResourceVector {
                retained_bytes: 128,
                ..ResourceVector::default()
            })
            .and_then(|value| {
                value.checked_add(ResourceVector {
                    ledger_records: 1,
                    ..ResourceVector::default()
                })
            })
            .expect("B allocation fits after A refund");

        let admitted = match admission {
            Ok(lease) => {
                // A must have won the governor mutex first. A successful B cannot
                // linearize while A still consumes the capacity headroom.
                assert_eq!(after_race.used, expected_b);
                assert_eq!(
                    governor_next_id(&governor),
                    next_id_before_race + 1,
                    "only B consumes an ID after A's previously-issued ID"
                );
                lease
            }
            Err(GraphError::ResourceBudgetExceeded {
                resource: "retained_bytes",
                ..
            }) => {
                // B acquired the mutex first, saw A's live charge and was denied.
                // The denial cannot consume an ID or leave any B registry/ledger state.
                assert_eq!(after_race.used, baseline);
                assert_eq!(
                    governor_next_id(&governor),
                    next_id_before_race,
                    "capacity denial leaves the R ticket stream unchanged"
                );
                governor
                    .try_reserve(ResourceVector {
                        retained_bytes: 128,
                        ..ResourceVector::default()
                    })
                    .expect("retry after the racing final refund succeeds")
                    .commit()
                    .expect("retry after final refund commits")
            }
            Err(error) => panic!("unexpected concurrent admission error: {error:?}"),
        };
        let b_id = admitted.id;
        let live = governor.snapshot().expect("B allocation is live");
        assert_eq!(live.used, expected_b);
        assert_eq!(live.reserved, ResourceVector::default());
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry with B live")
                .registry
                .kind(b_id),
            Some(ResourceRegistryKind::Allocation)
        );
        drop(admitted);
        let final_state = governor.snapshot().expect("all concurrent owners released");
        assert_eq!(final_state.used, baseline);
        assert_eq!(final_state.reserved, ResourceVector::default());
    }

    #[test]
    fn governor_admission_and_final_refund_linearize_without_overcommit_or_lost_charge() {
        let limits = test_resource_limits();
        let governor = configured_governor(limits);
        let baseline = registry_baseline(&governor);
        let headroom = limits
            .retained_bytes
            .checked_sub(baseline.retained_bytes)
            .expect("configured baseline fits its retained-byte limit");
        assert!(headroom > 128, "fixture leaves enough bounded headroom");
        let pressure_bytes = headroom - 64;
        let pressure_lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: pressure_bytes,
                ..ResourceVector::default()
            })
            .expect("large pressure allocation consumes all but 64 bytes")
            .commit()
            .expect("pressure allocation commits");
        let pressure_id = pressure_lease.id;
        let pressure_owner = Arc::new(pressure_lease);
        let final_pressure_owner = Arc::clone(&pressure_owner);
        drop(pressure_owner);

        let before_race = governor.snapshot().expect("pressure held");
        assert_eq!(
            before_race.used.retained_bytes,
            baseline.retained_bytes + pressure_bytes
        );
        assert_eq!(before_race.used.ledger_records, baseline.ledger_records + 1);
        assert_eq!(before_race.reserved, ResourceVector::default());

        // The 64-byte request cannot fit while the pressure owner remains live.
        assert!(matches!(
            governor.try_reserve(ResourceVector {
                retained_bytes: 128,
                ..ResourceVector::default()
            }),
            Err(GraphError::ResourceBudgetExceeded {
                resource: "retained_bytes",
                ..
            })
        ));
        assert_eq!(
            governor
                .snapshot()
                .expect("denial is side-effect free")
                .used,
            before_race.used
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("denial leaves no reservation")
                .reserved,
            ResourceVector::default()
        );

        // L1: admission linearizes while A is still charged. B must be denied
        // side-effect-free, then admitted only after A's final owner is dropped.
        let next_id_before_denial = governor_next_id(&governor);
        assert!(matches!(
            governor.try_reserve(ResourceVector {
                retained_bytes: 128,
                ..ResourceVector::default()
            }),
            Err(GraphError::ResourceBudgetExceeded {
                resource: "retained_bytes",
                ..
            })
        ));
        let denied_snapshot = governor.snapshot().expect("L1 denial is coherent");
        assert_eq!(denied_snapshot.used, before_race.used);
        assert_eq!(denied_snapshot.reserved, ResourceVector::default());
        assert_eq!(
            governor_next_id(&governor),
            next_id_before_denial,
            "a capacity denial must not consume a governor-local ticket ID"
        );
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry after L1 denial")
                .registry
                .kind(pressure_id),
            Some(ResourceRegistryKind::Allocation)
        );

        let drop_worker = thread::spawn(move || drop(final_pressure_owner));
        drop_worker
            .join()
            .expect("L1 final pressure owner Drop does not panic");
        let after_l1_refund = governor.snapshot().expect("L1 exact baseline after refund");
        assert_eq!(after_l1_refund.used, baseline);
        assert_eq!(after_l1_refund.reserved, ResourceVector::default());
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry after L1 refund")
                .registry
                .kind(pressure_id),
            None
        );
        let admitted_after_retry = governor
            .try_reserve(ResourceVector {
                retained_bytes: 128,
                ..ResourceVector::default()
            })
            .expect("L1 retry after final refund is admitted")
            .commit()
            .expect("L1 retry commits");
        let admitted_id = admitted_after_retry.id;
        let expected_live = baseline
            .checked_add(ResourceVector {
                retained_bytes: 128,
                ..ResourceVector::default()
            })
            .and_then(|value| {
                value.checked_add(ResourceVector {
                    ledger_records: 1,
                    ..ResourceVector::default()
                })
            })
            .expect("one post-refund allocation fits");
        let after_l1_retry = governor.snapshot().expect("L1 retry live");
        assert_eq!(after_l1_retry.used, expected_live);
        assert_eq!(after_l1_retry.reserved, ResourceVector::default());
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry after L1 retry")
                .registry
                .kind(admitted_id),
            Some(ResourceRegistryKind::Allocation)
        );
        drop(admitted_after_retry);
        assert_eq!(
            governor.snapshot().expect("L1 fully released").used,
            baseline
        );

        // L2: A's final refund linearizes before B is called. B is admitted on
        // its first attempt, with no transient state in which A+B exceed the limit.
        let second_pressure = governor
            .try_reserve(ResourceVector {
                retained_bytes: pressure_bytes,
                ..ResourceVector::default()
            })
            .expect("L2 pressure allocation admitted")
            .commit()
            .expect("L2 pressure allocation commits");
        let second_pressure_id = second_pressure.id;
        let second_pressure_owner = Arc::new(second_pressure);
        let final_second_pressure_owner = Arc::clone(&second_pressure_owner);
        drop(second_pressure_owner);
        let l2_drop_worker = thread::spawn(move || drop(final_second_pressure_owner));
        l2_drop_worker
            .join()
            .expect("L2 final pressure owner Drop does not panic");
        let after_l2_refund = governor.snapshot().expect("L2 exact baseline after refund");
        assert_eq!(after_l2_refund.used, baseline);
        assert_eq!(after_l2_refund.reserved, ResourceVector::default());
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry after L2 refund")
                .registry
                .kind(second_pressure_id),
            None
        );
        let admitted_first_try = governor
            .try_reserve(ResourceVector {
                retained_bytes: 128,
                ..ResourceVector::default()
            })
            .expect("L2 first admission after refund succeeds")
            .commit()
            .expect("L2 first admission commits");
        let admitted_first_id = admitted_first_try.id;
        let after_l2_admission = governor.snapshot().expect("L2 admitted vector");
        assert_eq!(after_l2_admission.used, expected_live);
        assert_eq!(after_l2_admission.reserved, ResourceVector::default());
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry after L2 admission")
                .registry
                .kind(admitted_first_id),
            Some(ResourceRegistryKind::Allocation)
        );
        drop(admitted_first_try);
        let final_snapshot = governor.snapshot().expect("final exact baseline");
        assert_eq!(final_snapshot.used, baseline);
        assert_eq!(final_snapshot.reserved, ResourceVector::default());
    }

    #[test]
    fn concurrent_final_arc_drops_refund_one_governor_allocation_exactly_once() {
        let governor = configured_governor(test_resource_limits());
        let baseline = registry_baseline(&governor);
        let lease = Arc::new(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: 73,
                    live_bases: 1,
                    ..ResourceVector::default()
                })
                .expect("one charged allocation")
                .commit()
                .expect("allocation commit"),
        );
        let ticket_id = lease.id;
        let first = Arc::clone(&lease);
        let second = Arc::clone(&lease);
        drop(lease);

        let barrier = Arc::new(Barrier::new(3));
        let first_barrier = Arc::clone(&barrier);
        let first_worker = thread::spawn(move || {
            first_barrier.wait();
            drop(first);
        });
        let second_barrier = Arc::clone(&barrier);
        let second_worker = thread::spawn(move || {
            second_barrier.wait();
            drop(second);
        });
        barrier.wait();
        first_worker
            .join()
            .expect("first simultaneous final Arc drop does not panic");
        second_worker
            .join()
            .expect("second simultaneous final Arc drop does not panic");

        let released = governor
            .snapshot()
            .expect("concurrent final drops release exactly one allocation");
        assert_eq!(released.used, baseline);
        assert_eq!(released.reserved, ResourceVector::default());
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry after simultaneous final Drop")
                .registry
                .kind(ticket_id),
            None,
            "exactly one finalizer removes the ticket and refunds its charge"
        );
    }

    #[test]
    fn resource_ticket_identity_exhaustion_fails_before_high_bit_kind_collision() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 1,
            ..ResourceVector::default()
        });
        governor
            .state
            .lock()
            .expect("governor before identity exhaustion")
            .next_id = RESOURCE_REGISTRY_KIND_BIT - 1;
        assert_eq!(
            governor
                .try_reserve(ResourceVector {
                    retained_bytes: 1,
                    ..ResourceVector::default()
                })
                .err(),
            Some(GraphError::ResourceIdentityExhausted)
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("identity exhausted without mutation")
                .used,
            registry_baseline(&governor)
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("identity exhausted without reservation")
                .reserved,
            ResourceVector::default()
        );
    }

    #[test]
    fn governor_local_ticket_counter_issues_last_value_once_then_stays_exhausted() {
        let governor = configured_governor(test_resource_limits());
        let baseline = registry_baseline(&governor);
        let first = governor
            .try_reserve(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            })
            .expect("first reservation")
            .commit()
            .expect("first allocation");
        let second = governor
            .try_reserve(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            })
            .expect("second reservation")
            .commit()
            .expect("second allocation");
        assert!(first.id < second.id);
        {
            let mut state = governor.state.lock().expect("governor ticket sequence");
            state.next_id = RESOURCE_REGISTRY_KIND_BIT - 3;
        }

        let penultimate = governor
            .try_reserve(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            })
            .expect("penultimate ticket ID remains issuable")
            .commit()
            .expect("penultimate allocation");
        assert_eq!(penultimate.id, RESOURCE_REGISTRY_KIND_BIT - 3);
        let final_id = governor
            .try_reserve(ResourceVector {
                retained_bytes: 1,
                ..ResourceVector::default()
            })
            .expect("final representable untagged ticket ID is issuable exactly once")
            .commit()
            .expect("final allocation");
        assert_eq!(final_id.id, RESOURCE_REGISTRY_KIND_BIT - 2);
        assert_eq!(governor_next_id(&governor), RESOURCE_REGISTRY_KIND_BIT - 1);

        let before_exhausted = governor.snapshot().expect("four charged allocations");
        let next_before_exhausted = governor_next_id(&governor);
        assert_eq!(
            before_exhausted.used.ledger_records,
            baseline.ledger_records + 4
        );
        assert_eq!(before_exhausted.reserved, ResourceVector::default());
        for _ in 0..2 {
            assert!(matches!(
                governor.try_reserve(ResourceVector {
                    retained_bytes: 1,
                    ..ResourceVector::default()
                }),
                Err(GraphError::ResourceIdentityExhausted)
            ));
            assert_eq!(governor_next_id(&governor), next_before_exhausted);
            let after = governor
                .snapshot()
                .expect("exhaustion does not mutate ledger");
            assert_eq!(after.used, before_exhausted.used);
            assert_eq!(after.reserved, ResourceVector::default());
        }

        drop(first);
        drop(second);
        drop(penultimate);
        drop(final_id);
        let released = governor
            .snapshot()
            .expect("all final ticket drops release charge");
        assert_eq!(released.used, baseline);
        assert_eq!(released.reserved, ResourceVector::default());
    }

    #[test]
    fn resource_ticket_registry_wraparound_delete_preserves_collision_cluster() {
        let mut registry = ResourceTicketRegistry::from_slots(
            ResourceSlots::try_new(8).expect("exact registry fixture allocation"),
            4,
        )
        .expect("constructor enforces two physical slots per logical ticket");
        let mut colliding_ids = Vec::new();
        for candidate in 1_u64..100_000 {
            if ResourceTicketRegistry::hash_id(candidate) as usize & 7 == 7 {
                colliding_ids.push(candidate);
                if colliding_ids.len() == 4 {
                    break;
                }
            }
        }
        assert_eq!(
            colliding_ids.len(),
            4,
            "deterministic collision fixture exists"
        );

        for (index, id) in colliding_ids.iter().copied().enumerate() {
            let kind = if index % 2 == 0 {
                ResourceRegistryKind::Reservation
            } else {
                ResourceRegistryKind::Allocation
            };
            registry.insert(id, kind).expect("collision-chain insert");
        }
        assert_eq!(registry.live_records, 4);
        let occupied = registry
            .slots
            .iter()
            .enumerate()
            .filter_map(|(index, word)| (*word != 0).then_some(index))
            .collect::<Vec<_>>();
        assert_eq!(
            occupied,
            vec![0, 1, 2, 7],
            "cluster wraps through slot zero"
        );

        registry
            .remove(colliding_ids[0], ResourceRegistryKind::Reservation)
            .expect("delete cluster head at final slot");
        assert_eq!(registry.live_records, 3);
        for (index, id) in colliding_ids.iter().copied().enumerate().skip(1) {
            let expected = if index % 2 == 0 {
                ResourceRegistryKind::Reservation
            } else {
                ResourceRegistryKind::Allocation
            };
            assert_eq!(
                registry.kind(id),
                Some(expected),
                "survivor {id} remains reachable"
            );
        }
        assert_eq!(registry.kind(colliding_ids[0]), None);

        registry
            .remove(colliding_ids[2], ResourceRegistryKind::Reservation)
            .expect("delete middle entry");
        assert_eq!(registry.live_records, 2);
        assert_eq!(
            registry.kind(colliding_ids[1]),
            Some(ResourceRegistryKind::Allocation)
        );
        assert_eq!(
            registry.kind(colliding_ids[3]),
            Some(ResourceRegistryKind::Allocation)
        );

        let replacement = (100_001_u64..200_000)
            .find(|id| ResourceTicketRegistry::hash_id(*id) as usize & 7 == 7)
            .expect("replacement ID with same home bucket");
        registry
            .insert(replacement, ResourceRegistryKind::Reservation)
            .expect("insert into backward-shifted cluster");
        assert_eq!(registry.live_records, 3);
        assert_eq!(
            registry.kind(replacement),
            Some(ResourceRegistryKind::Reservation)
        );
        assert_eq!(
            registry.kind(colliding_ids[1]),
            Some(ResourceRegistryKind::Allocation)
        );
        assert_eq!(
            registry.kind(colliding_ids[3]),
            Some(ResourceRegistryKind::Allocation)
        );
    }

    #[test]
    fn resource_ticket_registry_tag_transition_preserves_wrapped_probe_reachability() {
        let mut colliding_ids = Vec::new();
        for candidate in 1_u64..100_000 {
            if ResourceTicketRegistry::hash_id(candidate) as usize & 7 == 7 {
                colliding_ids.push(candidate);
                if colliding_ids.len() == 4 {
                    break;
                }
            }
        }
        assert_eq!(colliding_ids.len(), 4);

        for transition_index in 0..4 {
            let mut registry = ResourceTicketRegistry::from_slots(
                ResourceSlots::try_new(8).expect("exact tag-transition fixture"),
                4,
            )
            .expect("constructor enforces the empty-slot sentinel invariant");
            for id in colliding_ids.iter().copied() {
                registry
                    .insert(id, ResourceRegistryKind::Reservation)
                    .expect("wrapped reservation insert");
            }
            let transitioned_id = colliding_ids[transition_index];
            let original_slot = registry
                .find_index(transitioned_id)
                .expect("reservation is reachable before transition");

            registry
                .transition(
                    transitioned_id,
                    ResourceRegistryKind::Reservation,
                    ResourceRegistryKind::Allocation,
                )
                .expect("type transition preserves the stable-ID slot");
            assert_eq!(registry.find_index(transitioned_id), Some(original_slot));
            assert_eq!(
                registry.kind(transitioned_id),
                Some(ResourceRegistryKind::Allocation)
            );
            assert_eq!(
                registry.transition(
                    transitioned_id,
                    ResourceRegistryKind::Reservation,
                    ResourceRegistryKind::Allocation
                ),
                Err(GraphError::ResourceReservationLost),
                "a stale Reservation handle cannot transition an Allocation record"
            );

            // Delete a preceding collision so backward-shift compaction must
            // preserve the transitioned record and all of its wrapped neighbours.
            let removed_index = if transition_index == 0 { 1 } else { 0 };
            let removed_id = colliding_ids[removed_index];
            registry
                .remove(removed_id, ResourceRegistryKind::Reservation)
                .expect("remove preceding wrapped collision");

            for (index, id) in colliding_ids.iter().copied().enumerate() {
                if index == removed_index {
                    assert_eq!(registry.kind(id), None);
                } else {
                    let expected = if index == transition_index {
                        ResourceRegistryKind::Allocation
                    } else {
                        ResourceRegistryKind::Reservation
                    };
                    assert_eq!(
                        registry.kind(id),
                        Some(expected),
                        "transitioned/neighbor ID {id} remains reachable after deletion"
                    );
                }
            }
            assert_eq!(registry.live_records, 3);
        }
    }

    #[test]
    fn resource_ticket_registry_at_limit_has_bounded_stale_lookup_and_rejects_insert() {
        let max_records = 4_u64;
        let slot_count =
            ResourceTicketRegistry::slot_count(max_records).expect("bounded slot count");
        assert_eq!(
            slot_count, 8,
            "admitted occupancy leaves an empty sentinel slot"
        );
        let mut registry = ResourceTicketRegistry::from_slots(
            ResourceSlots::try_new(slot_count).expect("exact maximum-occupancy fixture"),
            max_records,
        )
        .expect("configured capacity always leaves a spare slot");
        let mut colliding_ids = Vec::new();
        for candidate in 1_u64..100_000 {
            if ResourceTicketRegistry::hash_id(candidate) as usize & 7 == 7 {
                colliding_ids.push(candidate);
                if colliding_ids.len() == max_records as usize {
                    break;
                }
            }
        }
        for id in colliding_ids.iter().copied() {
            registry
                .insert(id, ResourceRegistryKind::Allocation)
                .expect("fill to configured admission limit");
        }
        assert_eq!(registry.live_records, max_records);
        let before = registry.slots.as_slice().to_vec();
        let stale_id = (100_001_u64..200_000)
            .find(|id| {
                ResourceTicketRegistry::hash_id(*id) as usize & 7 == 7
                    && !colliding_ids.contains(id)
            })
            .expect("stale ID shares the longest probe home");

        assert_eq!(
            registry.kind(stale_id),
            None,
            "a stale lookup terminates at the first pre-existing empty slot"
        );
        assert_eq!(
            registry.insert(stale_id, ResourceRegistryKind::Reservation),
            Err(GraphError::ResourceBudgetExceeded {
                resource: "ledger_records",
                limit: max_records
            }),
            "over-limit insert fails before probing/mutating the full admitted table"
        );
        assert_eq!(registry.slots.as_slice(), before.as_slice());
        assert_eq!(registry.live_records, max_records);
        for id in colliding_ids {
            assert_eq!(registry.kind(id), Some(ResourceRegistryKind::Allocation));
        }
    }

    #[test]
    fn dropping_prepared_resource_registry_insert_is_a_noop_and_retry_keeps_identity() {
        let mut registry = ResourceTicketRegistry::from_slots(
            ResourceSlots::try_new(8).expect("fixed prepared-insert fixture"),
            4,
        )
        .expect("fixed registry capacity has a spare slot");
        registry
            .insert(39, ResourceRegistryKind::Reservation)
            .expect("neighboring record creates a nontrivial probe state");
        let before_slots = registry.slots.as_slice().to_vec();
        let before_live_records = registry.live_records;
        let retry_id = 47_u64;
        {
            let _prepared = registry
                .prepare_insert(retry_id, ResourceRegistryKind::Allocation)
                .expect("preflight selects a vacant slot without mutation");
        }
        assert_eq!(registry.slots.as_slice(), before_slots.as_slice());
        assert_eq!(registry.live_records, before_live_records);
        assert_eq!(
            registry.kind(retry_id),
            None,
            "dropping an uncommitted prepared token publishes no handle"
        );

        registry
            .insert(retry_id, ResourceRegistryKind::Allocation)
            .expect("the same exact identity can be retried after token cancellation");
        assert_eq!(
            registry.kind(retry_id),
            Some(ResourceRegistryKind::Allocation)
        );
        assert_eq!(registry.live_records, before_live_records + 1);
    }

    #[test]
    fn resource_ticket_registry_matches_reference_model_through_deterministic_churn() {
        let max_records = 37_u64;
        let slot_count =
            ResourceTicketRegistry::slot_count(max_records).expect("fixed registry slot count");
        let mut registry = ResourceTicketRegistry::from_slots(
            ResourceSlots::try_new(slot_count).expect("exact registry fixture allocation"),
            max_records,
        )
        .expect("fixture uses the canonical spare-slot shape");
        let mut reference = BTreeMap::<u64, ResourceRegistryKind>::new();
        let mut next_id = 1_u64;
        let mut random = 0x9e37_79b9_7f4a_7c15_u64;

        for step in 0..5_000_u64 {
            // Deterministic xorshift schedule; no external RNG or dependency.
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;

            let action = random % 4;
            if reference.is_empty() || (reference.len() < max_records as usize && action == 0) {
                let id = next_id;
                next_id += 1;
                let kind = if random & 1 == 0 {
                    ResourceRegistryKind::Reservation
                } else {
                    ResourceRegistryKind::Allocation
                };
                registry.insert(id, kind).expect("reference-model insert");
                reference.insert(id, kind);
            } else {
                let selected = ((random >> 8) as usize) % reference.len();
                let (id, current_kind) = reference
                    .iter()
                    .nth(selected)
                    .map(|(id, kind)| (*id, *kind))
                    .expect("non-empty reference model");
                let opposite_kind = match current_kind {
                    ResourceRegistryKind::Reservation => ResourceRegistryKind::Allocation,
                    ResourceRegistryKind::Allocation => ResourceRegistryKind::Reservation,
                };
                match (random >> 16) % 4 {
                    0 => {
                        registry
                            .remove(id, current_kind)
                            .expect("reference-model removal");
                        reference.remove(&id);
                        assert_eq!(registry.kind(id), None, "removed ID {id} is stale");
                    }
                    1 | 2 => {
                        registry
                            .transition(id, current_kind, opposite_kind)
                            .expect("reference-model state transition");
                        reference.insert(id, opposite_kind);
                    }
                    _ => {
                        assert_eq!(
                            registry.remove(id, opposite_kind),
                            Err(GraphError::ResourceReservationLost),
                            "wrong-kind removal must not mutate ID {id}"
                        );
                        assert_eq!(registry.kind(id), Some(current_kind));
                    }
                }
            }

            assert_eq!(registry.live_records, reference.len() as u64);
            for (id, expected_kind) in &reference {
                assert_eq!(
                    registry.kind(*id),
                    Some(*expected_kind),
                    "model divergence at step {step}, ID {id}"
                );
            }
        }
    }

    #[test]
    fn full_corrupt_resource_registry_delete_fails_without_mutating_table() {
        let mut registry = ResourceTicketRegistry::from_slots(
            ResourceSlots::try_new(4).expect("valid 2-record/4-slot capacity"),
            2,
        )
        .expect("valid registry configuration retains two empty slots");
        let target_id = 1_u64;
        registry
            .insert(target_id, ResourceRegistryKind::Allocation)
            .expect("insert the one legitimate owner before corruption");
        // Synthesize ghost records in every spare slot without changing the
        // registry's live count. A completely full physical table is reachable
        // only through corruption; from_slots rejects it as a valid shape.
        for (index, slot) in registry.slots.as_mut_slice().iter_mut().enumerate() {
            if *slot == 0 {
                *slot = ResourceTicketRegistry::encoded(
                    1_000_000 + index as u64,
                    ResourceRegistryKind::Reservation,
                )
                .expect("synthetic nonzero corrupt identity");
            }
        }
        assert!(registry.slots.as_slice().iter().all(|slot| *slot != 0));
        let before = registry.slots.as_slice().to_vec();
        let live_before = registry.live_records;

        assert_eq!(
            registry.remove(target_id, ResourceRegistryKind::Allocation),
            Err(GraphError::ResourceReservationLost),
            "a full table has no pre-existing empty slot to terminate backward shift"
        );
        assert_eq!(registry.slots.as_slice(), before.as_slice());
        assert_eq!(registry.live_records, live_before);
        assert_eq!(
            registry.kind(target_id),
            Some(ResourceRegistryKind::Allocation),
            "the exact legitimate owner remains reachable in the corrupted full table"
        );
        let surviving_ghosts = (0..4_u64)
            .filter(|index| {
                registry.kind(1_000_000 + *index) == Some(ResourceRegistryKind::Reservation)
            })
            .count();
        assert_eq!(
            surviving_ghosts, 3,
            "all synthetic ghost entries remain intact"
        );
    }

    #[test]
    fn full_corrupt_resource_registry_admission_is_bounded_and_does_not_consume_ticket() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 8,
            ..ResourceVector::default()
        });
        let lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: 13,
                ..ResourceVector::default()
            })
            .expect("one legitimate registry owner")
            .commit()
            .expect("one legitimate allocation");
        let next_id_before = governor_next_id(&governor);
        let before = {
            let mut state = governor
                .state
                .lock()
                .expect("healthy owner before corruption injection");
            let slots = state.registry.slots.as_mut_slice();
            for (index, word) in slots.iter_mut().enumerate() {
                if *word == 0 {
                    *word = ResourceTicketRegistry::encoded(
                        2_000_000 + index as u64,
                        ResourceRegistryKind::Reservation,
                    )
                    .expect("synthetic bounded ghost record");
                }
            }
            assert!(
                state
                    .registry
                    .slots
                    .as_slice()
                    .iter()
                    .all(|word| *word != 0)
            );
            assert_eq!(
                state.registry.kind(lease.id),
                Some(ResourceRegistryKind::Allocation),
                "the legitimate owner remains reachable in the full corrupt table"
            );
            (
                state.used,
                state.reserved,
                state.registry.slots.as_slice().to_vec(),
                state.registry.live_records,
                state.next_id,
            )
        };
        assert_eq!(before.4, next_id_before);

        let admission = governor.try_reserve(ResourceVector {
            retained_bytes: 1,
            ..ResourceVector::default()
        });
        assert_eq!(
            admission.err(),
            Some(GraphError::ResourceBudgetExceeded {
                resource: "ledger_records",
                limit: 8,
            }),
            "bounded full-table probe must fail closed instead of overwriting a ghost"
        );
        let poisoned = governor
            .state
            .lock()
            .expect("logical corruption poison does not poison the std mutex");
        assert!(poisoned.poisoned);
        assert_eq!(
            poisoned.next_id, before.4,
            "failed preflight does not consume an ID"
        );
        assert_eq!(
            poisoned.used, before.0,
            "failed admission leaves usage unchanged"
        );
        assert_eq!(
            poisoned.reserved, before.1,
            "failed admission leaves reservation unchanged"
        );
        assert_eq!(
            poisoned.registry.slots.as_slice(),
            before.2.as_slice(),
            "failed full-table probe never overwrites a slot"
        );
        assert_eq!(poisoned.registry.live_records, before.3);
        drop(poisoned);

        drop(lease);
        let after_drop = governor
            .state
            .lock()
            .expect("poisoned governor remains inspectable");
        assert_eq!(after_drop.next_id, before.4);
        assert_eq!(
            after_drop.used, before.0,
            "poisoned Drop retains conservative charge"
        );
        assert_eq!(after_drop.reserved, before.1);
        assert_eq!(after_drop.registry.slots.as_slice(), before.2.as_slice());
        assert_eq!(after_drop.registry.live_records, before.3);
    }

    #[test]
    fn resource_governor_reservations_are_atomic_under_concurrency() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 100,
            active_builders: 1,
            ledger_records: 1,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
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
        assert_eq!(snapshot.used, baseline);
        drop(results);
        let after_drop = governor.snapshot().expect("reservation rollback");
        assert_eq!(after_drop.reserved, ResourceVector::default());
        assert_eq!(after_drop.used, baseline);
    }

    #[test]
    fn resource_reservation_drop_releases_precharge_exactly_once() {
        let governor = configured_governor(test_resource_limits());
        let baseline = registry_baseline(&governor);
        let reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 37,
                ..ResourceVector::default()
            })
            .expect("one reservation is admitted");
        let pending = governor.snapshot().expect("pending reservation snapshot");
        assert_eq!(pending.used, baseline);
        assert_eq!(pending.reserved.retained_bytes, 37);
        assert_eq!(pending.reserved.ledger_records, 1);

        drop(reservation);
        let released = governor.snapshot().expect("dropped reservation snapshot");
        assert_eq!(released.used, baseline);
        assert_eq!(released.reserved, ResourceVector::default());
    }

    #[test]
    fn resource_split_parent_child_drop_order_is_exact() {
        for child_first in [false, true] {
            let governor = configured_governor(test_resource_limits());
            let baseline = registry_baseline(&governor);
            let parent = governor
                .try_reserve(ResourceVector {
                    retained_bytes: 100,
                    ..ResourceVector::default()
                })
                .expect("parent reservation")
                .commit()
                .expect("parent lease");
            let child = {
                let mut parent = parent;
                parent
                    .split_off(ResourceVector {
                        retained_bytes: 70,
                        ..ResourceVector::default()
                    })
                    .map(|child| (parent, child))
                    .expect("child ownership split")
            };
            let (mut parent, mut child) = (Some(child.0), Some(child.1));
            let split = governor.snapshot().expect("split ownership snapshot");
            assert_eq!(split.used.retained_bytes, baseline.retained_bytes + 100);
            assert_eq!(split.used.ledger_records, 2);

            let surviving_bytes = if child_first { 30 } else { 70 };
            if child_first {
                drop(child.take());
            } else {
                drop(parent.take());
            }
            let one_owner = governor.snapshot().expect("one split owner remains");
            assert_eq!(
                one_owner.used.retained_bytes,
                baseline.retained_bytes + surviving_bytes
            );
            assert_eq!(one_owner.used.ledger_records, 1);
            assert_eq!(one_owner.reserved, ResourceVector::default());

            drop(child.take());
            drop(parent.take());
            let released = governor.snapshot().expect("both split owners released");
            assert_eq!(released.used, baseline);
            assert_eq!(released.reserved, ResourceVector::default());
        }
    }

    #[test]
    fn resource_reservation_commit_and_shared_arc_release_are_exactly_once() {
        let governor = configured_governor(test_resource_limits());
        let baseline = registry_baseline(&governor);
        let reservation = governor
            .try_reserve(ResourceVector {
                retained_bytes: 123,
                live_bases: 1,
                ..ResourceVector::default()
            })
            .expect("base allocation reservation");
        let lease = Arc::new(reservation.commit().expect("reservation commits"));
        let snapshot = governor.snapshot().expect("committed allocation snapshot");
        assert_eq!(snapshot.used.retained_bytes, baseline.retained_bytes + 123);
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
            baseline.retained_bytes + 123,
            "sharing one allocation must not double-charge or release it early"
        );
        drop(second_reference);
        assert_eq!(
            governor.snapshot().expect("last owner released").used,
            baseline
        );
    }

    #[test]
    fn resource_lease_growth_is_admitted_before_usage_changes() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 116,
            live_branches: 1,
            ledger_records: 1,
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
                limit: 116
            })
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("failed grow snapshot")
                .used
                .retained_bytes,
            76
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
            116
        );
    }

    #[test]
    fn vector_clear_does_not_release_charge_until_capacity_is_dropped() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            ledger_records: 1,
            ..ResourceVector::default()
        });
        let baseline = registry_baseline(&governor);
        let mut payload = Vec::<u8>::with_capacity(256);
        let capacity_bytes = payload.capacity() as u64;
        let mut lease = governor
            .try_reserve(ResourceVector {
                retained_bytes: capacity_bytes,
                ..ResourceVector::default()
            })
            .expect("payload capacity reservation")
            .commit()
            .expect("payload capacity charge");

        payload.extend(0_u8..128);
        payload.clear();
        assert_eq!(
            governor
                .snapshot()
                .expect("clear retains allocation")
                .used
                .retained_bytes,
            baseline.retained_bytes + capacity_bytes,
            "clear/truncate alter length, not the retained backing allocation"
        );

        drop(payload);
        lease
            .shrink_after_release(ResourceVector {
                retained_bytes: capacity_bytes,
                ..ResourceVector::default()
            })
            .expect("charge releases only after the backing allocation is dropped");
        assert_eq!(
            governor
                .snapshot()
                .expect("released capacity")
                .used
                .retained_bytes,
            baseline.retained_bytes
        );
    }

    #[test]
    fn resource_allocation_split_denial_does_not_consume_ticket_identity() {
        let limits = ResourceVector {
            ledger_records: 1,
            ..test_resource_limits()
        };
        let governor = configured_governor(limits);
        let baseline = registry_baseline(&governor);
        let parent = governor
            .try_reserve(ResourceVector {
                retained_bytes: 100,
                live_branches: 1,
                ..ResourceVector::default()
            })
            .expect("one parent fits the one-record registry limit")
            .commit()
            .expect("parent allocation commits");
        let mut parent = parent;
        let before = governor.snapshot().expect("parent allocation snapshot");
        let next_id_before = governor_next_id(&governor);
        assert_eq!(before.used.ledger_records, baseline.ledger_records + 1);
        assert!(matches!(
            parent.split_off(ResourceVector {
                retained_bytes: 70,
                live_branches: 1,
                ..ResourceVector::default()
            }),
            Err(GraphError::ResourceBudgetExceeded {
                resource: "ledger_records",
                limit: 1,
            })
        ));
        let after = governor.snapshot().expect("split denial snapshot");
        assert_eq!(after.used, before.used);
        assert_eq!(after.reserved, ResourceVector::default());
        assert_eq!(
            governor_next_id(&governor),
            next_id_before,
            "a denied split must not consume a governor-local ticket ID"
        );
        assert_eq!(
            governor
                .state
                .lock()
                .expect("registry after split denial")
                .registry
                .kind(parent.id),
            Some(ResourceRegistryKind::Allocation)
        );
        drop(parent);
        let final_state = governor
            .snapshot()
            .expect("parent dropped after split denial");
        assert_eq!(final_state.used, baseline);
        assert_eq!(final_state.reserved, ResourceVector::default());
    }

    #[test]
    fn resource_allocation_split_identity_exhaustion_preserves_parent_and_ledger() {
        let governor = configured_governor(test_resource_limits());
        let baseline = registry_baseline(&governor);
        let mut parent = governor
            .try_reserve(ResourceVector {
                retained_bytes: 100,
                live_branches: 1,
                ..ResourceVector::default()
            })
            .expect("parent reservation")
            .commit()
            .expect("parent allocation");
        let parent_id = parent.id;
        let parent_amount_before = parent.amount;
        let before = governor
            .snapshot()
            .expect("parent allocated before exhaustion");
        {
            let mut state = governor
                .state
                .lock()
                .expect("set terminal owner-local ticket sequence");
            state.next_id = RESOURCE_REGISTRY_KIND_BIT - 1;
        }
        assert!(
            matches!(
                parent.split_off(ResourceVector {
                    retained_bytes: 70,
                    live_branches: 1,
                    ..ResourceVector::default()
                }),
                Err(GraphError::ResourceIdentityExhausted)
            ),
            "split must fail before changing the parent or publishing a child ticket"
        );
        assert_eq!(parent.amount, parent_amount_before);
        let after = governor.snapshot().expect("parent remains fully charged");
        assert_eq!(after.used, before.used);
        assert_eq!(after.reserved, ResourceVector::default());
        {
            let state = governor
                .state
                .lock()
                .expect("parent and sequence remain live");
            assert_eq!(state.next_id, RESOURCE_REGISTRY_KIND_BIT - 1);
            assert_eq!(
                state.registry.kind(parent_id),
                Some(ResourceRegistryKind::Allocation)
            );
            assert_eq!(state.registry.live_records, 1);
        }
        drop(parent);
        let released = governor
            .snapshot()
            .expect("parent final Drop after split exhaustion");
        assert_eq!(released.used, baseline);
        assert_eq!(released.reserved, ResourceVector::default());
    }

    #[test]
    fn resource_allocation_split_transfers_all_resource_dimensions_without_double_counting() {
        let governor = configured_governor(ResourceVector {
            retained_bytes: 4096,
            live_branches: 16,
            prefix_nodes: 32,
            active_builders: 16,
            live_bases: 16,
            replay_candidates: 32,
            compaction_candidates: 32,
            sealed_chunks: 32,
            ledger_records: 8,
        });
        let baseline = registry_baseline(&governor);
        let initial = ResourceVector {
            retained_bytes: 100,
            live_branches: 3,
            prefix_nodes: 5,
            active_builders: 7,
            live_bases: 9,
            replay_candidates: 11,
            compaction_candidates: 13,
            sealed_chunks: 15,
            ..ResourceVector::default()
        };
        let growth = ResourceVector {
            retained_bytes: 20,
            live_branches: 2,
            prefix_nodes: 3,
            active_builders: 4,
            live_bases: 5,
            replay_candidates: 6,
            compaction_candidates: 7,
            sealed_chunks: 8,
            ..ResourceVector::default()
        };
        let split = ResourceVector {
            retained_bytes: 40,
            live_branches: 1,
            prefix_nodes: 2,
            active_builders: 3,
            live_bases: 4,
            replay_candidates: 5,
            compaction_candidates: 6,
            sealed_chunks: 7,
            ..ResourceVector::default()
        };
        let parent = governor
            .try_reserve(initial)
            .expect("parent reservation")
            .commit()
            .expect("parent allocation");
        let mut parent = parent;
        parent
            .grow(growth)
            .expect("all additional resource dimensions are admitted");
        let parent_before_split = parent.amount;
        let child_expected = split
            .checked_add(ResourceVector {
                ledger_records: 1,
                ..ResourceVector::default()
            })
            .expect("child ticket adds one bounded registry record");
        let remainder_expected = parent_before_split
            .checked_sub(split)
            .expect("split amount is a component-wise subset of the parent");
        let used_before_split = baseline
            .checked_add(parent_before_split)
            .expect("baseline plus parent fits");
        assert_eq!(
            governor.snapshot().expect("pre-split snapshot").used,
            used_before_split
        );

        let child = parent
            .split_off(split)
            .expect("transfer every charged dimension to child owner");
        assert_eq!(parent.amount, remainder_expected);
        assert_eq!(child.amount, child_expected);
        let split_total = parent
            .amount
            .checked_add(child.amount)
            .expect("parent remainder plus child has no dimension overflow");
        assert_eq!(
            split_total,
            parent_before_split
                .checked_add(ResourceVector {
                    ledger_records: 1,
                    ..ResourceVector::default()
                })
                .expect("one additional live child handle")
        );
        let used_after_split = baseline
            .checked_add(split_total)
            .expect("all dimensions remain within governor limits");
        let snapshot = governor.snapshot().expect("post-split snapshot");
        assert_eq!(snapshot.used, used_after_split);
        assert_eq!(snapshot.reserved, ResourceVector::default());

        drop(child);
        assert_eq!(
            governor
                .snapshot()
                .expect("child owner drop releases its full charge")
                .used,
            baseline
                .checked_add(remainder_expected)
                .expect("parent remainder remains charged")
        );
        drop(parent);
        let released = governor
            .snapshot()
            .expect("parent final drop returns to baseline");
        assert_eq!(released.used, baseline);
        assert_eq!(released.reserved, ResourceVector::default());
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

    fn generation_with_governor(
        graph: &ScalarGraph,
        segment_vertices: usize,
        delta_budget: DeltaBudget,
        governor: Arc<AmaiResourceGovernor>,
    ) -> GraphGeneration {
        let base = Arc::new(
            SegmentedCsr::from_scalar_graph_with_history_using_governor(
                1,
                graph,
                segment_vertices,
                BTreeSet::new(),
                BTreeMap::new(),
                graph.graph_namespace_id,
                Arc::clone(&governor),
            )
            .expect("CSR base"),
        );
        let delta = DeltaOverlay::new(&base, delta_budget).expect("charged delta overlay");
        GraphGeneration {
            version: 1,
            base,
            delta,
            generation_identity: HeadId::fresh(),
            publication_parent: None,
            store_identity: None,
            journal_head_state: JournalHeadState::DetachedRoot,
        }
    }

    fn isolated_governor() -> Arc<AmaiResourceGovernor> {
        configured_governor(ResourceVector {
            retained_bytes: 1 << 30,
            live_branches: 1 << 20,
            prefix_nodes: 1 << 24,
            active_builders: 1 << 16,
            live_bases: 1 << 16,
            replay_candidates: 1 << 12,
            compaction_candidates: 1 << 12,
            sealed_chunks: 1 << 20,
            ledger_records: 1 << 20,
        })
    }

    fn traversal_budget(max_vertices: usize) -> TraversalBudget {
        TraversalBudget::new(max_vertices, 100_000, max_vertices.max(1))
    }

    #[test]
    fn csr_base_identity_failure_drops_history_before_refunding_reserved_lease() {
        let graph = fixture();
        let governor = isolated_governor();
        let baseline = governor
            .snapshot()
            .expect("configured registry baseline")
            .used;
        CSR_BASE_RESERVATION_ATTEMPTS.with(|count| count.set(0));
        CSR_BASE_ID_REQUESTS.with(|count| count.set(0));
        CSR_CATALOG_ID_REQUESTS.with(|count| count.set(0));
        CSR_PAYLOAD_BUILD_ATTEMPTS.with(|count| count.set(0));
        FAIL_NEXT_CSR_BASE_ID.with(|fail| fail.set(true));

        let result = SegmentedCsr::from_scalar_graph_with_history_using_governor(
            7,
            &graph,
            2,
            BTreeSet::new(),
            BTreeMap::new(),
            graph.graph_namespace_id,
            Arc::clone(&governor),
        );
        assert!(matches!(result, Err(GraphError::JournalIdentityExhausted)));
        assert_eq!(
            governor
                .snapshot()
                .expect("identity failure restores exact ledger baseline")
                .used,
            baseline,
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("no outstanding reservation")
                .reserved,
            ResourceVector::default()
        );
        assert_eq!(
            CSR_BASE_RESERVATION_ATTEMPTS.with(std::cell::Cell::get),
            1,
            "identity failure occurs after an admitted reservation"
        );
        assert_eq!(
            CSR_BASE_ID_REQUESTS.with(std::cell::Cell::get),
            1,
            "the injected identity exhaustion must be reached after admission"
        );
        assert_eq!(
            CSR_CATALOG_ID_REQUESTS.with(std::cell::Cell::get),
            0,
            "catalog identity must not be requested after base identity exhaustion"
        );
        assert_eq!(
            CSR_PAYLOAD_BUILD_ATTEMPTS.with(std::cell::Cell::get),
            0,
            "identity failure must precede every CSR payload allocation"
        );
    }

    #[test]
    fn csr_catalog_identity_failure_drops_history_before_refunding_reserved_lease() {
        let graph = fixture();
        let governor = isolated_governor();
        let baseline = governor
            .snapshot()
            .expect("configured registry baseline")
            .used;
        CSR_BASE_RESERVATION_ATTEMPTS.with(|count| count.set(0));
        CSR_BASE_ID_REQUESTS.with(|count| count.set(0));
        CSR_CATALOG_ID_REQUESTS.with(|count| count.set(0));
        CSR_PAYLOAD_BUILD_ATTEMPTS.with(|count| count.set(0));
        FAIL_NEXT_CSR_CATALOG_ID.with(|fail| fail.set(true));

        let result = SegmentedCsr::from_scalar_graph_with_history_using_governor(
            7,
            &graph,
            2,
            BTreeSet::new(),
            BTreeMap::new(),
            graph.graph_namespace_id,
            Arc::clone(&governor),
        );
        assert!(matches!(result, Err(GraphError::JournalIdentityExhausted)));
        assert_eq!(
            governor
                .snapshot()
                .expect("catalog identity failure restores exact ledger baseline")
                .used,
            baseline,
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("no outstanding reservation")
                .reserved,
            ResourceVector::default()
        );
        assert_eq!(CSR_BASE_RESERVATION_ATTEMPTS.with(std::cell::Cell::get), 1);
        assert_eq!(CSR_BASE_ID_REQUESTS.with(std::cell::Cell::get), 1);
        assert_eq!(CSR_CATALOG_ID_REQUESTS.with(std::cell::Cell::get), 1);
        assert_eq!(
            CSR_PAYLOAD_BUILD_ATTEMPTS.with(std::cell::Cell::get),
            0,
            "catalog identity exhaustion must precede every CSR payload allocation"
        );
    }

    #[test]
    fn csr_reservation_denial_does_not_consume_base_identity() {
        let graph = fixture();
        let governor = AmaiResourceGovernor::unconfigured();
        CSR_BASE_RESERVATION_ATTEMPTS.with(|count| count.set(0));
        CSR_BASE_ID_REQUESTS.with(|count| count.set(0));
        CSR_CATALOG_ID_REQUESTS.with(|count| count.set(0));
        CSR_PAYLOAD_BUILD_ATTEMPTS.with(|count| count.set(0));

        let result = SegmentedCsr::from_scalar_graph_with_history_using_governor(
            7,
            &graph,
            2,
            BTreeSet::new(),
            BTreeMap::new(),
            graph.graph_namespace_id,
            Arc::clone(&governor),
        );
        assert_eq!(result, Err(GraphError::ResourceGovernorUnavailable));
        assert_eq!(
            CSR_BASE_ID_REQUESTS.with(std::cell::Cell::get),
            0,
            "admission denial must not call the monotonic base identity allocator"
        );
        assert_eq!(
            CSR_CATALOG_ID_REQUESTS.with(std::cell::Cell::get),
            0,
            "admission denial must not call the monotonic catalog identity allocator"
        );
        assert_eq!(CSR_BASE_RESERVATION_ATTEMPTS.with(std::cell::Cell::get), 1);
        assert_eq!(CSR_PAYLOAD_BUILD_ATTEMPTS.with(std::cell::Cell::get), 0);
    }

    #[test]
    fn csr_payload_failure_drops_all_locals_before_refunding_base_lease() {
        let graph = fixture();
        let governor = isolated_governor();
        let baseline = governor
            .snapshot()
            .expect("configured registry baseline")
            .used;
        CSR_BASE_RESERVATION_ATTEMPTS.with(|count| count.set(0));
        CSR_PAYLOAD_BUILD_ATTEMPTS.with(|count| count.set(0));
        FAIL_NEXT_CSR_AFTER_PAYLOAD.with(|fail| fail.set(true));

        let result = SegmentedCsr::from_scalar_graph_with_history_using_governor(
            7,
            &graph,
            2,
            BTreeSet::new(),
            BTreeMap::new(),
            graph.graph_namespace_id,
            Arc::clone(&governor),
        );
        assert!(matches!(result, Err(GraphError::AllocationFailed)));
        assert_eq!(
            governor
                .snapshot()
                .expect("payload unwind restores baseline")
                .used,
            baseline,
            "all CSR payload locals must finish dropping before the lease refunds their charge"
        );
        assert_eq!(
            governor
                .snapshot()
                .expect("no outstanding reservation")
                .reserved,
            ResourceVector::default()
        );
        assert_eq!(CSR_BASE_RESERVATION_ATTEMPTS.with(std::cell::Cell::get), 1);
        assert_eq!(CSR_PAYLOAD_BUILD_ATTEMPTS.with(std::cell::Cell::get), 1);
    }

    #[test]
    fn compaction_uses_one_governor_and_keeps_old_and_new_bases_charged() {
        let graph = fixture();
        let governor = isolated_governor();
        let root = generation_with_governor(
            &graph,
            2,
            DeltaBudget::new(64, 65_536),
            Arc::clone(&governor),
        );
        let root_usage = governor.snapshot().expect("root usage").used;
        assert_eq!(root_usage.live_bases, 1);
        assert_eq!(root_usage.prefix_nodes, 1);
        COMPACTION_SCRATCH_DROP_PROBES.with(|count| count.set(0));

        let compacted = root.compact().expect("compaction is admitted");
        assert_eq!(
            COMPACTION_SCRATCH_DROP_PROBES.with(std::cell::Cell::get),
            1,
            "the scalar graph and compaction locals must drop while the scratch lease is still active"
        );
        let overlap = governor.snapshot().expect("old/new base overlap").used;
        assert_eq!(overlap.live_bases, 2);
        assert_eq!(
            overlap.compaction_candidates, 0,
            "transient compaction admission is released after the new base is built"
        );
        assert!(
            overlap.retained_bytes > root_usage.retained_bytes,
            "old and replacement base/overlay allocations overlap until old pins drop"
        );

        drop(compacted);
        assert_eq!(
            governor.snapshot().expect("replacement dropped").used,
            root_usage,
            "dropping the replacement releases only its allocations"
        );
    }

    #[test]
    fn compaction_candidate_limit_rejects_before_materialization_and_releases_nothing() {
        let graph = fixture();
        let governor = configured_governor(ResourceVector {
            retained_bytes: 1 << 30,
            live_branches: 1 << 20,
            prefix_nodes: 1 << 24,
            active_builders: 1 << 16,
            live_bases: 1 << 16,
            replay_candidates: 1 << 12,
            compaction_candidates: 0,
            sealed_chunks: 1 << 20,
            ledger_records: 1 << 20,
        });
        let root = generation_with_governor(
            &graph,
            2,
            DeltaBudget::new(64, 65_536),
            Arc::clone(&governor),
        );
        let before = governor.snapshot().expect("pre-compaction state");
        assert_eq!(
            root.compact(),
            Err(GraphError::ResourceBudgetExceeded {
                resource: "compaction_candidates",
                limit: 0
            })
        );
        let after = governor.snapshot().expect("rejected compaction state");
        assert_eq!(after.used, before.used);
        assert_eq!(after.reserved, ResourceVector::default());
        assert_eq!(after.used.compaction_candidates, 0);
        assert_eq!(root.to_scalar_graph().expect("source unchanged"), graph);
    }

    #[test]
    fn shared_segmented_csr_arc_keeps_base_charge_until_last_strong_owner_drops() {
        let graph = fixture();
        let governor = isolated_governor();
        let registry_baseline = governor
            .snapshot()
            .expect("configured registry baseline")
            .used;
        let root = generation_with_governor(
            &graph,
            2,
            DeltaBudget::new(64, 65_536),
            Arc::clone(&governor),
        );
        let base_snapshot = Arc::clone(&root.base);
        assert_eq!(governor.snapshot().expect("base live").used.live_bases, 1);

        // The Arc clone is a complete owner: it retains SegmentedCsr and its
        // embedded final ResourceLease together, not a naked payload Arc.
        drop(root);
        let pinned = governor.snapshot().expect("external base Arc remains").used;
        assert_eq!(pinned.live_bases, 1);
        assert!(pinned.retained_bytes > 0);
        assert_eq!(base_snapshot.vertex_count(), graph.vertex_count());

        drop(base_snapshot);
        assert_eq!(
            governor.snapshot().expect("last base Arc dropped").used,
            registry_baseline,
            "the final strong owner destroys the CSR payload before releasing its base ticket; only the governor registry baseline remains"
        );
    }

    #[test]
    fn immutable_generation_and_journal_clones_share_one_charged_tail_lifetime() {
        let graph = fixture();
        let governor = isolated_governor();
        let root = generation_with_governor(
            &graph,
            2,
            DeltaBudget::new(64, 65_536),
            Arc::clone(&governor),
        );
        let root_usage = governor.snapshot().expect("root usage").used;

        let candidate = root
            .with_delta(DeltaRecord::add(1, edge(8_810, 2, 5, 1)))
            .expect("forked candidate");
        let candidate_usage = governor.snapshot().expect("candidate usage").used;
        let immutable_clone = candidate.clone();
        let journal = candidate.journal();
        assert_eq!(
            governor.snapshot().expect("clone/journal usage").used,
            candidate_usage,
            "immutable GraphGeneration and DeltaJournal clones must only increment Arc references"
        );

        drop(candidate);
        drop(immutable_clone);
        let journal_pinned_usage = governor.snapshot().expect("journal still pins tail").used;
        assert!(
            journal_pinned_usage.retained_bytes > root_usage.retained_bytes,
            "journal must retain the payload and its paired ResourceLease after generation owners drop"
        );

        drop(journal);
        assert_eq!(
            governor
                .snapshot()
                .expect("last journal owner dropped")
                .used,
            root_usage,
            "the exact tail charge is released only after the final journal snapshot is gone"
        );
    }

    #[test]
    fn sealed_chunk_owns_transferred_tail_charge_until_last_snapshot_drops() {
        let graph = fixture();
        let governor = isolated_governor();
        let root = generation_with_governor(
            &graph,
            2,
            DeltaBudget::new(64, 65_536),
            Arc::clone(&governor),
        );
        let root_usage = governor.snapshot().expect("root usage").used;

        let mut builder = root.fork_candidate().expect("private builder");
        for sequence in 1..=33_u64 {
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge(8_900 + u128::from(sequence), 2, 5, 1),
                ))
                .expect("bounded append");
        }
        let candidate = builder.finish();
        let journal = candidate.journal();
        let chunk_snapshot = Arc::clone(journal.chunk_root.as_ref().expect("sealed chunk root"));
        let sealed = governor.snapshot().expect("sealed chunk usage").used;
        assert_eq!(sealed.sealed_chunks, 1);
        assert_eq!(
            sealed.prefix_nodes, 35,
            "root + child branch + 33 operation prefixes"
        );
        assert!(sealed.retained_bytes > root_usage.retained_bytes);

        drop(candidate);
        let journal_pinned = governor.snapshot().expect("journal pins chunk").used;
        assert_eq!(journal_pinned.sealed_chunks, 1);
        assert_eq!(
            journal_pinned.prefix_nodes, 35,
            "chunk and tail prefix-node charges follow the immutable journal root"
        );
        drop(journal);
        let arc_pinned = governor
            .snapshot()
            .expect("independent chunk Arc pins owner")
            .used;
        assert_eq!(arc_pinned.sealed_chunks, 1);
        assert!(arc_pinned.retained_bytes > root_usage.retained_bytes);
        assert_eq!(chunk_snapshot.records.len(), DELTA_CHUNK_MAX_OPERATIONS);
        drop(chunk_snapshot);
        assert_eq!(
            governor
                .snapshot()
                .expect("last chunk Arc owner dropped")
                .used,
            root_usage,
            "tail→chunk transfer must neither double-charge nor release before the last shared chunk owner"
        );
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
        let base = GraphGeneration::from_scalar_graph(1, &graph, 2, DeltaBudget::new(1, 1024))
            .expect("one bounded delta has an admitted logical byte budget");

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
            + std::mem::size_of::<DeltaSourceIndex>()
            + std::mem::size_of::<(EdgeKey, usize)>();
        assert_eq!(changed.estimated_delta_bytes(), expected);
        assert_eq!(changed.delta_len(), 1);
        assert_eq!(changed.journal().len(), 1);
    }

    #[test]
    fn bounded_sorted_delta_indexes_preserve_order_and_round_trip_at_chunk_capacity() {
        let namespace = GraphNamespace::fresh().expect("fresh graph namespace");
        let graph = fixture_in(namespace.clone());
        let governor = isolated_governor();
        let root = generation_with_governor(
            &graph,
            2,
            DeltaBudget::new(64, 65_536),
            Arc::clone(&governor),
        );
        let mut builder = root.fork_candidate().expect("exclusive candidate builder");

        // Deliberately append descending EdgeKeys and repeat source keys in a
        // non-monotonic order; the indexes must remain sorted independent of
        // insertion order while their per-chunk cardinality stays bounded.
        for sequence in 1..=DELTA_CHUNK_MAX_OPERATIONS as u64 {
            let source = 1 + (sequence % 5) as u128;
            let target = 1 + ((sequence + 2) % 5) as u128;
            let edge_key = 20_000 + (DELTA_CHUNK_MAX_OPERATIONS as u128 - sequence as u128);
            builder
                .append(DeltaRecord::add(
                    sequence,
                    edge_in(&namespace, edge_key, source, target, 1),
                ))
                .expect("bounded sorted-vector append");
        }

        let candidate = builder.finish();
        let tail = &candidate.delta.tail;
        assert_eq!(tail.records.len(), DELTA_CHUNK_MAX_OPERATIONS);
        assert!(tail.by_source.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(tail.by_key.windows(2).all(|pair| pair[0].0 < pair[1].0));

        for source_index in &tail.by_source {
            assert_eq!(
                tail.records[source_index.record_index].source,
                source_index.source
            );
        }
        for (key, index) in &tail.by_key {
            match &tail.records[*index].record.mutation {
                DeltaMutation::Add(edge) => assert_eq!(edge.key, *key),
                DeltaMutation::Remove(_) => panic!("fixture only contains additions"),
            }
        }

        let journal = candidate.journal();
        let replayed = GraphGeneration::replay(
            Arc::clone(&candidate.base),
            &journal,
            DeltaBudget::new(64, 65_536),
        )
        .expect("sorted indexes replay from the exact base");
        assert_eq!(
            replayed.to_scalar_graph().expect("replayed scalar graph"),
            candidate.to_scalar_graph().expect("candidate scalar graph")
        );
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
        let lineage_before_publish = candidate.delta.journal_lineage_id;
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
        Arc::make_mut(&mut tampered_tail.tail).records[0]
            .record
            .mutation = DeltaMutation::Add(edge(4_002, 2, 5, 1));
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
        let branch = JournalBranch::root(&base_a.resource_governor).expect("root branch");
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
            + std::mem::size_of::<DeltaSourceIndex>()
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
        let tail = Arc::make_mut(&mut journal.tail);
        tail.records[1].prefix_id = tail.records[0].prefix_id;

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
        Arc::make_mut(&mut gap_journal.tail)
            .records
            .push(DeltaEntry {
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

    #[test]
    #[ignore = "bounded exploratory benchmark; run explicitly in release mode, not an Amai SLO"]
    fn resource_ticket_registry_probe_latency_by_occupancy_benchmark() {
        const MAX_RECORDS: u64 = 1024;
        const REPEATS: usize = 5;
        const SAMPLES_PER_REPEAT: usize = 2048;
        let slot_count = ResourceTicketRegistry::slot_count(MAX_RECORDS)
            .expect("bounded benchmark registry slot count");

        for occupancy_percent in [25_u64, 50, 75, 90, 100] {
            let live_records = MAX_RECORDS * occupancy_percent / 100;
            let mut probe_samples = Vec::<u128>::new();
            let mut preflight_latency_ns = Vec::<u128>::new();
            let mut denied = 0_usize;

            for repeat in 0..REPEATS {
                let mut registry = ResourceTicketRegistry::from_slots(
                    ResourceSlots::try_new(slot_count).expect("fixed benchmark registry"),
                    MAX_RECORDS,
                )
                .expect("benchmark uses the production spare-slot capacity rule");
                for id in 1..=live_records {
                    registry
                        .insert(id, ResourceRegistryKind::Reservation)
                        .expect("populate deterministic occupancy fixture");
                }

                if occupancy_percent < 100 {
                    for warmup in 0..128_usize {
                        let candidate = 8_000_000_u64 + (repeat * 128 + warmup) as u64;
                        let prepared = registry
                            .prepare_insert(candidate, ResourceRegistryKind::Reservation)
                            .expect("probe benchmark warm-up preflight");
                        let _warmup_probe_count = prepared.probe_count;
                    }
                }

                for sample in 0..SAMPLES_PER_REPEAT {
                    let candidate = 1_000_000_u64 + (repeat * SAMPLES_PER_REPEAT + sample) as u64;
                    let started = std::time::Instant::now();
                    let probe_count = match registry
                        .prepare_insert(candidate, ResourceRegistryKind::Reservation)
                    {
                        Ok(prepared) => Some(prepared.probe_count),
                        Err(GraphError::ResourceBudgetExceeded {
                            resource: "ledger_records",
                            ..
                        }) if occupancy_percent == 100 => None,
                        Err(error) => panic!("unexpected registry preflight error: {error:?}"),
                    };
                    preflight_latency_ns.push(started.elapsed().as_nanos());
                    if let Some(probes) = probe_count {
                        probe_samples.push(probes as u128);
                    } else {
                        denied += 1;
                    }
                }

                assert_eq!(registry.live_records, live_records);
            }

            eprintln!(
                "registry-preflight process={} occupancy={occupancy_percent}% of max_records; table_slots={slot_count}; physical_load={}%; repeats={REPEATS}; samples={}",
                std::process::id(),
                live_records * 100 / slot_count as u64,
                preflight_latency_ns.len()
            );
            report_benchmark_distribution("preflight_ns", &preflight_latency_ns, "ns");
            if occupancy_percent == 100 {
                assert_eq!(denied, REPEATS * SAMPLES_PER_REPEAT);
                assert!(probe_samples.is_empty());
                eprintln!("full-capacity denials={denied}; probe loop correctly skipped");
            } else {
                assert_eq!(denied, 0);
                report_benchmark_distribution("slot_probes", &probe_samples, "");
            }
        }
    }

    #[test]
    #[ignore = "bounded exploratory benchmark; run explicitly in release mode, not an Amai SLO"]
    fn resource_governor_mixed_reserve_split_refund_contention_benchmark() {
        const MAX_RECORDS: u64 = 1024;
        const OPERATIONS_PER_THREAD: usize = 256;
        const REPEATS: usize = 5;
        const THREAD_COUNTS: [usize; 3] = [1, 4, 8];
        let limits = ResourceVector {
            retained_bytes: 64 * 1024,
            live_branches: 1 << 16,
            prefix_nodes: 1 << 16,
            active_builders: 1 << 16,
            live_bases: 1 << 16,
            replay_candidates: 1 << 16,
            compaction_candidates: 1 << 16,
            sealed_chunks: 1 << 16,
            ledger_records: MAX_RECORDS,
        };

        for occupancy_percent in [25_usize, 50, 75, 90] {
            let pinned_records = (MAX_RECORDS as usize) * occupancy_percent / 100;
            let governor = configured_governor(limits);
            let baseline = registry_baseline(&governor);
            let mut pinned = Vec::with_capacity(pinned_records);
            for _ in 0..pinned_records {
                pinned.push(
                    governor
                        .try_reserve(ResourceVector {
                            retained_bytes: 1,
                            ..ResourceVector::default()
                        })
                        .expect("pinned occupancy reservation")
                        .commit()
                        .expect("pinned occupancy allocation"),
                );
            }
            let expected_used = baseline
                .checked_add(ResourceVector {
                    retained_bytes: pinned_records as u64,
                    ledger_records: pinned_records as u64,
                    ..ResourceVector::default()
                })
                .expect("pinned occupancy fits configured governor");
            assert_eq!(
                governor.snapshot().expect("pinned occupancy snapshot").used,
                expected_used
            );

            for thread_count in THREAD_COUNTS {
                let mut baseline_operation_latency_ns = Vec::<u128>::new();
                let mut operation_latency_ns = Vec::<u128>::new();
                let mut operation_lock_wait_sum_ns = Vec::<u128>::new();
                let mut operation_lock_hold_sum_ns = Vec::<u128>::new();
                let mut lock_wait_ns = Vec::<u128>::new();
                let mut lock_hold_ns = Vec::<u128>::new();
                let mut slot_probes = Vec::<u128>::new();
                let mut baseline_first_worker_runs = 0_usize;
                let mut instrumented_first_worker_runs = 0_usize;

                for repeat in 0..REPEATS {
                    let phase_barrier = Arc::new(Barrier::new(thread_count + 1));
                    let workers = (0..thread_count)
                        .map(|worker_index| {
                            let governor = Arc::clone(&governor);
                            let barrier = Arc::clone(&phase_barrier);
                            thread::spawn(move || {
                                for warmup in 0..32 {
                                    run_resource_governor_benchmark_operation(
                                        &governor,
                                        worker_index * 32 + warmup,
                                    );
                                }

                                let run_baseline = || {
                                    let mut samples = Vec::with_capacity(OPERATIONS_PER_THREAD);
                                    for operation in 0..OPERATIONS_PER_THREAD {
                                        let operation_index = repeat
                                            * OPERATIONS_PER_THREAD
                                            * thread_count
                                            + worker_index * OPERATIONS_PER_THREAD
                                            + operation;
                                        let started = std::time::Instant::now();
                                        run_resource_governor_benchmark_operation(
                                            &governor,
                                            operation_index,
                                        );
                                        samples.push(started.elapsed().as_nanos());
                                    }
                                    samples
                                };
                                let run_instrumented = || {
                                    let metrics_guard = begin_resource_governor_benchmark_metrics(
                                        OPERATIONS_PER_THREAD * 3,
                                        OPERATIONS_PER_THREAD * 2,
                                    );
                                    let mut samples = Vec::with_capacity(OPERATIONS_PER_THREAD);
                                    let mut wait_sums = Vec::with_capacity(OPERATIONS_PER_THREAD);
                                    let mut hold_sums = Vec::with_capacity(OPERATIONS_PER_THREAD);
                                    for operation in 0..OPERATIONS_PER_THREAD {
                                        let operation_index = repeat
                                            * OPERATIONS_PER_THREAD
                                            * thread_count
                                            + worker_index * OPERATIONS_PER_THREAD
                                            + operation;
                                        assert_eq!(
                                            take_resource_governor_lock_aggregate(),
                                            (0, 0, 0),
                                            "each instrumented operation starts with a clean lock aggregate"
                                        );
                                        let started = std::time::Instant::now();
                                        run_resource_governor_benchmark_operation(
                                            &governor,
                                            operation_index,
                                        );
                                        samples.push(started.elapsed().as_nanos());
                                        let (wait_ns, hold_ns, lock_count) =
                                            take_resource_governor_lock_aggregate();
                                        assert_eq!(
                                            lock_count, 5,
                                            "reserve, commit, split, child Drop and parent Drop each acquire the governor mutex"
                                        );
                                        wait_sums.push(wait_ns as u128);
                                        hold_sums.push(hold_ns as u128);
                                    }
                                    let metrics = metrics_guard.finish();
                                    (samples, wait_sums, hold_sums, metrics.0, metrics.1, metrics.2)
                                };

                                // Counterbalance A/B order across worker/repeat pairs. Each
                                // phase uses the same deterministic shape/split stream and
                                // the governor returns to its pinned baseline after every op.
                                let instrumented_first = (repeat + worker_index) % 2 == 1;
                                barrier.wait();
                                let (
                                    baseline_samples,
                                    instrumented_samples,
                                    operation_wait_sums,
                                    operation_hold_sums,
                                    lock_samples,
                                    probe_samples,
                                    trailing_aggregate,
                                ) = if instrumented_first {
                                    let (samples, waits, holds, locks, probes, trailing) =
                                        run_instrumented();
                                    barrier.wait();
                                    let baseline = run_baseline();
                                    (baseline, samples, waits, holds, locks, probes, trailing)
                                } else {
                                    let baseline = run_baseline();
                                    barrier.wait();
                                    let (samples, waits, holds, locks, probes, trailing) =
                                        run_instrumented();
                                    (baseline, samples, waits, holds, locks, probes, trailing)
                                };
                                (
                                    worker_index,
                                    if instrumented_first { "instrumented-first" } else { "baseline-first" },
                                    baseline_samples,
                                    instrumented_samples,
                                    operation_wait_sums,
                                    operation_hold_sums,
                                    lock_samples,
                                    probe_samples,
                                    trailing_aggregate,
                                )
                            })
                        })
                        .collect::<Vec<_>>();

                    phase_barrier.wait();
                    phase_barrier.wait();

                    for worker in workers {
                        let (
                            worker_index,
                            order_label,
                            baseline_samples,
                            instrumented_samples,
                            wait_sums,
                            hold_sums,
                            lock_samples,
                            probe_samples,
                            trailing_aggregate,
                        ) = worker
                            .join()
                            .expect("mixed-churn benchmark worker does not panic");
                        assert_eq!(trailing_aggregate, (0, 0, 0));
                        match order_label {
                            "baseline-first" => baseline_first_worker_runs += 1,
                            "instrumented-first" => instrumented_first_worker_runs += 1,
                            _ => panic!("unknown benchmark A/B order label: {order_label}"),
                        }
                        eprintln!(
                            "governor-worker process={} occupancy={occupancy_percent}% writers={thread_count} repeat={} worker={worker_index} order={order_label} operations={}",
                            std::process::id(),
                            repeat + 1,
                            baseline_samples.len(),
                        );
                        report_benchmark_distribution(
                            "worker_uninstrumented_operation_ns",
                            &baseline_samples,
                            "ns",
                        );
                        report_benchmark_distribution(
                            "worker_instrumented_operation_ns",
                            &instrumented_samples,
                            "ns",
                        );
                        report_benchmark_distribution(
                            "worker_operation_lock_wait_sum_ns",
                            &wait_sums,
                            "ns",
                        );
                        baseline_operation_latency_ns.extend(baseline_samples);
                        operation_latency_ns.extend(instrumented_samples);
                        operation_lock_wait_sum_ns.extend(wait_sums);
                        operation_lock_hold_sum_ns.extend(hold_sums);
                        lock_wait_ns.extend(lock_samples.iter().map(|sample| sample.0 as u128));
                        lock_hold_ns.extend(lock_samples.iter().map(|sample| sample.1 as u128));
                        slot_probes.extend(probe_samples.into_iter().map(|sample| sample as u128));
                    }
                }

                let expected_operations = OPERATIONS_PER_THREAD * thread_count * REPEATS;
                assert_eq!(
                    baseline_first_worker_runs + instrumented_first_worker_runs,
                    thread_count * REPEATS,
                    "every worker/repeat pair records exactly one A/B order"
                );
                assert!(
                    baseline_first_worker_runs.abs_diff(instrumented_first_worker_runs) <= 1,
                    "A/B order is counterbalanced across all worker/repeat pairs"
                );
                assert_eq!(baseline_operation_latency_ns.len(), expected_operations);
                assert_eq!(operation_latency_ns.len(), expected_operations);
                assert_eq!(operation_lock_wait_sum_ns.len(), expected_operations);
                assert_eq!(operation_lock_hold_sum_ns.len(), expected_operations);
                assert_eq!(
                    lock_wait_ns.len(),
                    expected_operations * 3,
                    "per-acquisition samples cover reserve/commit/split; Drop contributes to the per-operation Cell aggregate without allocation"
                );
                assert_eq!(slot_probes.len(), expected_operations * 2);
                assert_eq!(
                    governor.snapshot().expect("post-churn snapshot").used,
                    expected_used,
                    "every temporary parent/child allocation returns to the pinned baseline"
                );

                eprintln!(
                    "governor-mixed-churn process={} logical_record_occupancy={occupancy_percent}% physical_slot_load={}% table_slots={} writers={thread_count}; repeats={REPEATS}; order=counterbalanced_AB_BA; baseline_first_workers={baseline_first_worker_runs}; instrumented_first_workers={instrumented_first_worker_runs}; operations={expected_operations}; per_op_lock_acquisitions=5; lock_sample_count={}; probe_samples={}; shapes=sparse_bytes,branch_prefix,builder_base_chunk,journal_compaction; split_ratios=25/50/75%; id_source=production_monotonic_governor_sequence",
                    std::process::id(),
                    pinned_records * 100
                        / ResourceTicketRegistry::slot_count(MAX_RECORDS).expect("slot count"),
                    ResourceTicketRegistry::slot_count(MAX_RECORDS).expect("slot count"),
                    lock_wait_ns.len(),
                    slot_probes.len(),
                );
                report_benchmark_distribution(
                    "operation_uninstrumented_total_ns",
                    &baseline_operation_latency_ns,
                    "ns",
                );
                report_benchmark_distribution(
                    "operation_instrumented_total_ns",
                    &operation_latency_ns,
                    "ns",
                );
                report_benchmark_distribution(
                    "operation_mutex_wait_sum_ns",
                    &operation_lock_wait_sum_ns,
                    "ns",
                );
                report_benchmark_distribution(
                    "operation_mutex_hold_sum_ns",
                    &operation_lock_hold_sum_ns,
                    "ns",
                );
                report_benchmark_distribution("non_drop_mutex_wait_ns", &lock_wait_ns, "ns");
                report_benchmark_distribution("non_drop_mutex_hold_ns", &lock_hold_ns, "ns");
                report_benchmark_distribution("insert_slot_probes", &slot_probes, "");
            }

            drop(pinned);
            assert_eq!(
                governor.snapshot().expect("empty benchmark governor").used,
                baseline
            );
        }
    }
}
