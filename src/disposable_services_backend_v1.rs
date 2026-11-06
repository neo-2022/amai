//! Source-only primitives for Amai's separately versioned disposable-services backend.
//!
//! This module intentionally is not declared by `main.rs` and is not connected to the
//! canonical proof runner. It validates an immutable private profile and provides a
//! private lifecycle ledger, but it does not start/stop OCI resources or enforce network
//! policy. A profile declaration is never evidence that a kernel/network policy exists.

use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

unsafe extern "C" {
    fn getuid() -> u32;
}

// Version 2 pins explicit runtime config paths and persists cleanup dependencies.
// Version-1 profiles/ledgers are rejected rather than treated as fully recoverable.
pub const SCHEMA_VERSION: u32 = 2;
pub const BACKEND_KIND: &str = "podman-oci-disposable-v1";
pub const MAX_PROFILE_BYTES: u64 = 1_048_576;
pub const MAX_LEDGER_BYTES: usize = 1_048_576;
pub const MAX_LEDGER_RESOURCES: usize = 128;
pub const MAX_LEDGER_TRANSITIONS: usize = 256;
pub const MAX_PINNED_FILE_BYTES: u64 = 1_073_741_824;
pub const MAX_CONFIG_PIN_BYTES: u64 = 4_194_304;
pub const PROFILE_RELATIVE_PATH: &str = ".config/amai/proof-runner/profiles/services-backend-v1.toml";
pub const LEDGER_RELATIVE_PATH: &str = ".local/state/amai/proof-runner/service-runs";

const ALLOWED_SERVICES: [&str; 4] = ["postgres", "qdrant", "s3", "nats"];
const EXPECTED_NETWORK_DRIVER: &str = "bridge";
const EXPECTED_NETWORK_ENFORCEMENT: &str = "verified-endpoint-allowlist";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileDocument {
    pub services_backend: BackendProfile,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendProfile {
    pub schema_version: u32,
    pub kind: String,
    pub podman_path: PathBuf,
    pub podman_sha256: String,
    pub podman_version: String,
    pub oci_runtime_path: PathBuf,
    pub oci_runtime_sha256: String,
    pub oci_runtime_version: String,
    pub conmon_path: PathBuf,
    pub conmon_sha256: String,
    pub netavark_path: PathBuf,
    pub netavark_sha256: String,
    pub dns_helper_path: String,
    pub dns_helper_sha256: String,
    pub network_config_path: PathBuf,
    pub network_config_sha256: String,
    pub containers_config_path: PathBuf,
    pub containers_config_sha256: String,
    pub storage_config_path: PathBuf,
    pub storage_config_sha256: String,
    pub rootless_required: bool,
    pub pull_policy: String,
    pub resources: ResourceBudget,
    pub network: NetworkPolicy,
    pub services: Vec<ServiceSpec>,
    pub child_endpoints: Vec<ChildEndpoint>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceBudget {
    pub total_memory_max_bytes: u64,
    pub total_swap_max_bytes: u64,
    pub total_pids_max: u32,
    pub total_cpu_quota_micros: u64,
    pub total_wall_time_seconds: u32,
    pub max_services: u8,
    pub max_networks: u8,
    pub max_named_volumes: u8,
    pub max_log_bytes: u64,
    pub max_run_disk_bytes: u64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkPolicy {
    pub driver: String,
    pub internal: bool,
    pub default_route: bool,
    pub ipv6: bool,
    pub dns: String,
    pub host_port_publishing: bool,
    pub host_network: bool,
    pub default_policy: String,
    pub enforcement: String,
    pub allow_host_loopback: bool,
    pub allow_runtime_api: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceSpec {
    pub id: String,
    pub image: String,
    pub platform: String,
    pub entrypoint: Vec<String>,
    pub command: Vec<String>,
    pub memory_max_bytes: u64,
    pub pids_max: u32,
    pub cpu_quota_micros: u64,
    pub read_only_root: bool,
    pub cap_drop: Vec<String>,
    pub no_new_privileges: bool,
    pub ports: Vec<PortSpec>,
    pub healthcheck_id: String,
    pub credential_policy: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct PortSpec {
    pub protocol: String,
    pub port: u16,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct ChildEndpoint {
    pub service_id: String,
    pub protocol: String,
    pub port: u16,
    pub tls_policy: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LifecycleState {
    New,
    PreflightOk,
    NetworkCreated,
    ServicesCreated,
    ServiceIdentityChecked,
    ChildCreated,
    Executed,
    ChildStopped,
    ServicesStopped,
    ResourcesRemoved,
    PostcheckOk,
    CleanupRequired,
    CleanupFailed,
    Failed,
}

impl LifecycleState {
    fn allows(&self, next: &Self) -> bool {
        use LifecycleState::*;
        matches!(
            (self, next),
            // Only the pristine NEW state may fail terminally.
            // PreflightOk can already hold a registered resource, so all later
            // failures must go through CLEANUP_REQUIRED and preserve inventory.
            (New, PreflightOk | CleanupRequired | Failed)
                | (PreflightOk, NetworkCreated | CleanupRequired)
                | (NetworkCreated, ServicesCreated | CleanupRequired)
                | (ServicesCreated, ServiceIdentityChecked | CleanupRequired)
                | (ServiceIdentityChecked, ChildCreated | CleanupRequired)
                | (ChildCreated, Executed | CleanupRequired)
                | (Executed, ChildStopped | CleanupRequired)
                | (ChildStopped, ServicesStopped | CleanupRequired)
                | (ServicesStopped, ResourcesRemoved | CleanupRequired)
                | (ResourcesRemoved, PostcheckOk | CleanupRequired)
                | (CleanupRequired, ChildStopped | CleanupFailed)
                | (CleanupFailed, CleanupRequired)
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifecycleTransition {
    pub from: Option<LifecycleState>,
    pub to: LifecycleState,
    pub unix_time_seconds: u64,
    pub reason_code: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct ResourceIdentity {
    pub kind: String,
    pub provider_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceRecord {
    pub kind: String,
    pub provider_id: String,
    pub canonical_name: String,
    pub ownership_labels: BTreeMap<String, String>,
    pub image_sha256: Option<String>,
    /// Resources that must remain available until this resource has been removed.
    /// Cleanup emits dependents before their dependencies; every identity must
    /// already exist in this run's ledger and the graph must be acyclic.
    pub cleanup_dependencies: Vec<ResourceIdentity>,
    pub registered_at_unix_seconds: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifecycleLedger {
    pub schema_version: u32,
    pub backend_kind: String,
    pub run_id: String,
    pub task_id: String,
    pub entry_name: String,
    pub source_tree_sha256: String,
    pub manifest_sha256: String,
    pub scope_sha256: String,
    pub profile_sha256: String,
    pub state: LifecycleState,
    pub created_at_unix_seconds: u64,
    pub updated_at_unix_seconds: u64,
    pub resources: Vec<ResourceRecord>,
    pub transitions: Vec<LifecycleTransition>,
}

pub struct RunLedger {
    root: PathBuf,
    run_dir: PathBuf,
    path: PathBuf,
    payload: LifecycleLedger,
    target_identity: Option<(u64, u64)>,
    write_outcome_uncertain: bool,
    // Existing ledgers opened after a process restart remain read-only until an external
    // provider reconciler proves the real resource inventory and cleanup state.
    recovery_required: bool,
}

pub fn new_run_id() -> String {
    Uuid::new_v4().simple().to_string()
}

pub fn expected_profile_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("cannot resolve current user's home directory")?;
    Ok(home.join(PROFILE_RELATIVE_PATH))
}

pub fn expected_ledger_root() -> Result<PathBuf> {
    let home = dirs::home_dir().context("cannot resolve current user's home directory")?;
    Ok(home.join(LEDGER_RELATIVE_PATH))
}

pub fn load_private_profile(path: &Path) -> Result<(BackendProfile, String)> {
    ensure!(path == expected_profile_path()?, "profile path is not the canonical versioned path");
    verify_path_components(path, false)?;
    verify_parent_directories(path.parent().context("profile has no parent directory")?)?;

    let before = fs::symlink_metadata(path).context("private services profile is unavailable")?;
    ensure!(before.file_type().is_file(), "private services profile must be a regular non-symlink file");
    ensure!(before.uid() == current_uid(), "private services profile must be owned by current user");
    ensure!(
        before.mode() & 0o077 == 0
            && before.mode() & 0o7000 == 0,
        "private services profile must deny group/other access and special permission bits"
    );
    ensure!(before.mode() & 0o111 == 0, "private services profile must not be executable");
    ensure!(before.len() > 0 && before.len() <= MAX_PROFILE_BYTES, "private profile size is outside bounds");

    let mut file = File::open(path).context("cannot open private services profile")?;
    let opened = file.metadata().context("cannot inspect opened private profile")?;
    ensure!(
        opened.file_type().is_file()
            && opened.dev() == before.dev()
            && opened.ino() == before.ino()
            && opened.uid() == current_uid()
            && opened.mode() & 0o077 == 0
            && opened.mode() & 0o7000 == 0
            && opened.mode() & 0o111 == 0
            && opened.len() > 0
            && opened.len() <= MAX_PROFILE_BYTES
            && same_file_snapshot(&before, &opened),
        "private profile changed between path inspection and open"
    );
    let mut bytes = Vec::with_capacity(opened.len() as usize);
    file.by_ref()
        .take(MAX_PROFILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .context("cannot read private services profile")?;
    ensure!(bytes.len() as u64 <= MAX_PROFILE_BYTES, "profile exceeded bounded read size");
    let after_file = file.metadata().context("cannot re-inspect opened profile")?;
    let after_path = fs::symlink_metadata(path).context("profile path disappeared during read")?;
    ensure!(same_file_snapshot(&opened, &after_file), "profile file changed while being read");
    ensure!(
        after_path.file_type().is_file()
            && after_path.dev() == opened.dev()
            && after_path.ino() == opened.ino()
            && after_path.uid() == current_uid()
            && after_path.mode() & 0o077 == 0
            && after_path.mode() & 0o7000 == 0
            && after_path.mode() & 0o111 == 0
            && same_file_snapshot(&opened, &after_path),
        "profile path was replaced or changed while being read"
    );

    let digest = sha256_hex(&bytes);
    let document: ProfileDocument = toml::from_str(
        std::str::from_utf8(&bytes).context("private service profile is not UTF-8")?,
    )
    .context("private service profile is invalid or has unknown/missing fields")?;
    validate_profile(&document.services_backend)?;
    Ok((document.services_backend, digest))
}

pub fn parse_profile_bytes(raw: &[u8]) -> Result<(BackendProfile, String)> {
    ensure!(!raw.is_empty() && raw.len() as u64 <= MAX_PROFILE_BYTES, "profile input size is invalid");
    let text = std::str::from_utf8(raw).context("profile is not UTF-8")?;
    let document: ProfileDocument = toml::from_str(text).context("profile TOML schema is invalid")?;
    validate_profile(&document.services_backend)?;
    Ok((document.services_backend, sha256_hex(raw)))
}

pub fn validate_profile(profile: &BackendProfile) -> Result<()> {
    ensure!(profile.schema_version == SCHEMA_VERSION, "unsupported services-backend schema version");
    ensure!(profile.kind == BACKEND_KIND, "unsupported services-backend kind");
    validate_pin(&profile.podman_path, &profile.podman_sha256, "Podman")?;
    validate_version(&profile.podman_version, "Podman version")?;
    validate_pin(&profile.oci_runtime_path, &profile.oci_runtime_sha256, "OCI runtime")?;
    validate_version(&profile.oci_runtime_version, "OCI runtime version")?;
    validate_pin(&profile.conmon_path, &profile.conmon_sha256, "conmon")?;
    validate_pin(&profile.netavark_path, &profile.netavark_sha256, "Netavark")?;
    validate_absolute_path(&profile.network_config_path, "network config path")?;
    validate_sha256(&profile.network_config_sha256, "network config SHA-256")?;
    validate_absolute_path(&profile.containers_config_path, "containers config path")?;
    validate_sha256(&profile.containers_config_sha256, "containers config SHA-256")?;
    validate_absolute_path(&profile.storage_config_path, "storage config path")?;
    validate_sha256(&profile.storage_config_sha256, "storage config SHA-256")?;
    if profile.dns_helper_path == "disabled" {
        ensure!(profile.dns_helper_sha256 == "disabled", "disabled DNS helper must also pin its hash as disabled");
    } else {
        validate_absolute_path(&PathBuf::from(&profile.dns_helper_path), "DNS helper path")?;
        validate_sha256(&profile.dns_helper_sha256, "DNS helper SHA-256")?;
    }
    ensure!(profile.rootless_required, "services backend must require rootless OCI operation");
    ensure!(profile.pull_policy == "never", "service image pull policy must be never");

    let budget = &profile.resources;
    ensure!((268_435_456..=17_179_869_184).contains(&budget.total_memory_max_bytes), "run memory budget is out of range");
    ensure!(budget.total_swap_max_bytes == 0, "swap must be disabled for the services backend");
    ensure!((1..=8192).contains(&budget.total_pids_max), "run PID budget is out of range");
    ensure!((10_000..=4_000_000).contains(&budget.total_cpu_quota_micros), "run CPU budget is out of range");
    ensure!((1..=3600).contains(&budget.total_wall_time_seconds), "run wall-time budget is out of range");
    ensure!((1..=4).contains(&budget.max_services), "max_services is out of range");
    ensure!((1..=8).contains(&budget.max_networks), "max_networks is out of range");
    ensure!(budget.max_named_volumes <= 8, "max_named_volumes is out of range");
    ensure!((65_536..=67_108_864).contains(&budget.max_log_bytes), "max_log_bytes is out of range");
    ensure!((67_108_864..=68_719_476_736).contains(&budget.max_run_disk_bytes), "max_run_disk_bytes is out of range");

    let network = &profile.network;
    ensure!(network.driver == EXPECTED_NETWORK_DRIVER, "network driver must be bridge");
    ensure!(network.internal && !network.default_route, "network must be internal and have no default route");
    ensure!(!network.ipv6 && network.dns == "disabled", "IPv6 and unreviewed DNS must be disabled");
    ensure!(!network.host_port_publishing && !network.host_network, "host ports and host networking are forbidden");
    ensure!(network.default_policy == "drop", "network policy must default to drop");
    ensure!(network.enforcement == EXPECTED_NETWORK_ENFORCEMENT, "profile must declare exact endpoint allowlisting");
    ensure!(!network.allow_host_loopback && !network.allow_runtime_api, "host loopback/runtime API access is forbidden");

    ensure!(!profile.services.is_empty() && profile.services.len() <= budget.max_services as usize, "service count exceeds profile budget");
    let mut service_ids = BTreeSet::new();
    let mut declared_ports = BTreeMap::<String, BTreeSet<PortSpec>>::new();
    let mut memory_sum = 0_u64;
    let mut pids_sum = 0_u32;
    let mut cpu_sum = 0_u64;
    for service in &profile.services {
        ensure!(ALLOWED_SERVICES.contains(&service.id.as_str()), "service ID is unsupported");
        ensure!(service_ids.insert(service.id.clone()), "service IDs must be unique");
        validate_immutable_image(&service.image)?;
        ensure!(service.platform == "linux/amd64" || service.platform == "linux/arm64", "service platform is unsupported");
        validate_fixed_argv(&service.entrypoint, "service entrypoint")?;
        validate_fixed_argv(&service.command, "service command")?;
        ensure!((16_777_216..=budget.total_memory_max_bytes).contains(&service.memory_max_bytes), "service memory budget is out of range");
        ensure!((1..=budget.total_pids_max).contains(&service.pids_max), "service PID budget is out of range");
        ensure!((1..=budget.total_cpu_quota_micros).contains(&service.cpu_quota_micros), "service CPU quota is out of range");
        ensure!(service.read_only_root && service.no_new_privileges, "service filesystem/privilege policy is too weak");
        ensure!(service.cap_drop == ["ALL"], "service must drop all capabilities");
        ensure!(service.credential_policy == "unique-per-run", "service credentials must be unique per run");
        validate_safe_identifier(&service.healthcheck_id, "healthcheck ID")?;
        ensure!(!service.ports.is_empty() && service.ports.len() <= 16, "service port inventory is out of range");
        let mut ports = BTreeSet::new();
        for port in &service.ports {
            ensure!(port.protocol == "tcp" && port.port > 0, "backend v1 accepts positive TCP ports only");
            ensure!(ports.insert(port.clone()), "service has duplicate protocol/port declarations");
        }
        declared_ports.insert(service.id.clone(), ports);
        memory_sum = memory_sum.checked_add(service.memory_max_bytes).context("aggregate memory budget overflow")?;
        pids_sum = pids_sum.checked_add(service.pids_max).context("aggregate PID budget overflow")?;
        cpu_sum = cpu_sum.checked_add(service.cpu_quota_micros).context("aggregate CPU budget overflow")?;
    }
    ensure!(memory_sum <= budget.total_memory_max_bytes, "per-service memory limits exceed total run budget");
    ensure!(pids_sum <= budget.total_pids_max, "per-service PID limits exceed total run budget");
    ensure!(cpu_sum <= budget.total_cpu_quota_micros, "per-service CPU quotas exceed total run budget");

    ensure!(!profile.child_endpoints.is_empty() && profile.child_endpoints.len() <= 32, "child endpoint inventory is out of range");
    validate_unique_child_endpoint_keys(&profile.child_endpoints)?;
    for endpoint in &profile.child_endpoints {
        let allowed = declared_ports.get(&endpoint.service_id).context("child endpoint refers to an undeclared service")?;
        ensure!(endpoint.protocol == "tcp", "child endpoint protocol must be TCP");
        ensure!(allowed.contains(&PortSpec { protocol: endpoint.protocol.clone(), port: endpoint.port }), "child endpoint port is not declared by its service");
        ensure!(matches!(endpoint.tls_policy.as_str(), "required" | "optional" | "disabled"), "TLS policy must be required, optional, or disabled");
    }

    // Critical boundary: this only checks the declared profile. The exact-endpoint
    // enforcement adapter and effective-policy read-back do not exist yet. Callers
    // must not treat a validated profile as authorization to create resources.
    Ok(())
}

pub fn verify_pinned_file(path: &Path, expected_sha256: &str, expected_uid: u32, require_executable: bool) -> Result<PinnedFileEvidence> {
    verify_pinned_file_with_limit(path, expected_sha256, expected_uid, require_executable, MAX_PINNED_FILE_BYTES)
}

fn verify_pinned_file_with_limit(
    path: &Path,
    expected_sha256: &str,
    expected_uid: u32,
    require_executable: bool,
    max_bytes: u64,
) -> Result<PinnedFileEvidence> {
    ensure!(max_bytes > 0 && max_bytes <= MAX_PINNED_FILE_BYTES, "pinned-file read budget is invalid");
    validate_sha256(expected_sha256, "expected pinned-file SHA-256")?;
    validate_absolute_path(path, "pinned file path")?;
    verify_path_components(path, false)?;
    verify_parent_directories(path.parent().context("pinned path has no parent")?)?;

    let before = fs::symlink_metadata(path).context("pinned runtime/config file is unavailable")?;
    ensure!(before.file_type().is_file(), "pinned path must be a non-symlink regular file");
    ensure!(before.uid() == expected_uid, "pinned file owner does not match policy");
    ensure!(
        before.mode() & 0o022 == 0 && before.mode() & 0o7000 == 0,
        "pinned file must not be group/world writable or carry setuid/setgid/sticky bits"
    );
    ensure!(!require_executable || before.mode() & 0o111 != 0, "pinned runtime binary is not executable");
    ensure!(before.len() > 0 && before.len() <= max_bytes, "pinned file size is outside bounds");

    let mut file = File::open(path).context("cannot open pinned file")?;
    let opened = file.metadata().context("cannot inspect opened pinned file")?;
    ensure!(
        opened.file_type().is_file()
            && opened.dev() == before.dev()
            && opened.ino() == before.ino()
            && opened.uid() == expected_uid
            && opened.mode() & 0o022 == 0
            && opened.mode() & 0o7000 == 0
            && (!require_executable || opened.mode() & 0o111 != 0)
            && opened.len() > 0
            && opened.len() <= max_bytes
            && same_file_snapshot(&before, &opened),
        "pinned file changed between path inspection and open"
    );
    let mut hasher = Sha256::new();
    let mut total = 0_u64;
    let mut chunk = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut chunk).context("cannot hash pinned file")?;
        if read == 0 { break; }
        total = total.checked_add(read as u64).context("pinned file size overflow")?;
        ensure!(total <= max_bytes, "pinned file grew beyond the read bound");
        hasher.update(&chunk[..read]);
    }
    let after_file = file.metadata().context("cannot re-inspect pinned file")?;
    let after_path = fs::symlink_metadata(path).context("pinned path disappeared while hashing")?;
    ensure!(same_file_snapshot(&opened, &after_file), "pinned file changed while hashing");
    ensure!(
        after_path.file_type().is_file()
            && after_path.dev() == opened.dev()
            && after_path.ino() == opened.ino()
            && after_path.uid() == expected_uid
            && after_path.mode() & 0o022 == 0
            && after_path.mode() & 0o7000 == 0
            && (!require_executable || after_path.mode() & 0o111 != 0)
            && after_path.len() > 0
            && after_path.len() <= max_bytes
            && same_file_snapshot(&opened, &after_path),
        "pinned path was replaced or changed while hashing"
    );
    let actual = hex::encode(hasher.finalize());
    ensure!(actual == expected_sha256, "pinned file SHA-256 mismatch");
    Ok(PinnedFileEvidence { path: path.to_path_buf(), sha256: actual, size_bytes: total, owner_uid: before.uid(), mode: before.mode() & 0o7777 })
}

#[derive(Clone, Debug, Serialize)]
pub struct PinnedFileEvidence {
    pub path: PathBuf,
    pub sha256: String,
    pub size_bytes: u64,
    pub owner_uid: u32,
    pub mode: u32,
}

#[derive(Clone, Debug)]
pub struct PinOwnerPolicy {
    /// Expected UID for the executable/runtime toolchain pinned by the approved trust policy.
    pub executable_uid: u32,
    /// Expected UID for each trusted runtime configuration file.
    pub config_uid: u32,
}

#[derive(Clone, Debug)]
pub struct VerifiedProfilePins {
    pub podman: PinnedFileEvidence,
    pub oci_runtime: PinnedFileEvidence,
    pub conmon: PinnedFileEvidence,
    pub netavark: PinnedFileEvidence,
    pub dns_helper: Option<PinnedFileEvidence>,
    pub network_config: PinnedFileEvidence,
    pub containers_config: PinnedFileEvidence,
    pub storage_config: PinnedFileEvidence,
}

#[derive(Clone, Debug)]
pub struct VerifiedServicesProfile {
    pub profile: BackendProfile,
    pub profile_sha256: String,
    pub pins: VerifiedProfilePins,
}

/// Canonical read-only preflight for the profile and every file it pins.
/// This does not execute runtimes, check their --version output, or verify effective
/// network policy. Returned paths are not durable capabilities; a future executor
/// must bind verified bytes to use or revalidate them at the execution boundary.
pub fn load_verified_private_profile(owner_policy: &PinOwnerPolicy) -> Result<VerifiedServicesProfile> {
    let path = expected_profile_path()?;
    let (profile, profile_sha256) = load_private_profile(&path)?;
    let pins = verify_profile_pins(&profile, owner_policy)?;
    Ok(VerifiedServicesProfile {
        profile,
        profile_sha256,
        pins,
    })
}

/// Verify the bytes, owner and mode of every artifact referenced by the profile.
/// Owner UIDs must come from the caller's approved trust policy, not be inferred
/// from the profile. This verifies files only; it does not verify runtime version
/// output or the effective OCI/network policy, and no provisioner calls it yet.
pub fn verify_profile_pins(
    profile: &BackendProfile,
    owner_policy: &PinOwnerPolicy,
) -> Result<VerifiedProfilePins> {
    validate_profile(profile)?;
    let podman = verify_pinned_file_with_limit(
        &profile.podman_path,
        &profile.podman_sha256,
        owner_policy.executable_uid,
        true,
        MAX_PINNED_FILE_BYTES,
    )?;
    let oci_runtime = verify_pinned_file_with_limit(
        &profile.oci_runtime_path,
        &profile.oci_runtime_sha256,
        owner_policy.executable_uid,
        true,
        MAX_PINNED_FILE_BYTES,
    )?;
    let conmon = verify_pinned_file_with_limit(
        &profile.conmon_path,
        &profile.conmon_sha256,
        owner_policy.executable_uid,
        true,
        MAX_PINNED_FILE_BYTES,
    )?;
    let netavark = verify_pinned_file_with_limit(
        &profile.netavark_path,
        &profile.netavark_sha256,
        owner_policy.executable_uid,
        true,
        MAX_PINNED_FILE_BYTES,
    )?;
    let dns_helper = if profile.dns_helper_path == "disabled" {
        None
    } else {
        Some(verify_pinned_file_with_limit(
            Path::new(&profile.dns_helper_path),
            &profile.dns_helper_sha256,
            owner_policy.executable_uid,
            true,
            MAX_PINNED_FILE_BYTES,
        )?)
    };
    let network_config = verify_pinned_file_with_limit(
        &profile.network_config_path,
        &profile.network_config_sha256,
        owner_policy.config_uid,
        false,
        MAX_CONFIG_PIN_BYTES,
    )?;
    let containers_config = verify_pinned_file_with_limit(
        &profile.containers_config_path,
        &profile.containers_config_sha256,
        owner_policy.config_uid,
        false,
        MAX_CONFIG_PIN_BYTES,
    )?;
    let storage_config = verify_pinned_file_with_limit(
        &profile.storage_config_path,
        &profile.storage_config_sha256,
        owner_policy.config_uid,
        false,
        MAX_CONFIG_PIN_BYTES,
    )?;

    Ok(VerifiedProfilePins {
        podman,
        oci_runtime,
        conmon,
        netavark,
        dns_helper,
        network_config,
        containers_config,
        storage_config,
    })
}

impl RunLedger {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        root: &Path,
        run_id: &str,
        task_id: &str,
        entry_name: &str,
        source_tree_sha256: &str,
        manifest_sha256: &str,
        scope_sha256: &str,
        profile_sha256: &str,
    ) -> Result<Self> {
        ensure!(root == expected_ledger_root()?, "ledger path is not the canonical private services-run directory");
        verify_path_components(root, false)?;
        verify_parent_directories(root.parent().context("ledger root has no parent")?)?;
        let root_metadata = fs::symlink_metadata(root).context("private ledger root is unavailable")?;
        ensure!(root_metadata.file_type().is_dir(), "ledger root must be a real directory");
        ensure!(root_metadata.uid() == current_uid(), "ledger root owner does not match current user");
        ensure!(root_metadata.mode() & 0o7777 == 0o700, "ledger root must have exact private mode 0700");
        validate_safe_identifier(run_id, "run ID")?;
        validate_safe_identifier(task_id, "task ID")?;
        validate_safe_identifier(entry_name, "entry name")?;
        validate_sha256(source_tree_sha256, "source-tree SHA-256")?;
        validate_sha256(manifest_sha256, "manifest SHA-256")?;
        validate_sha256(scope_sha256, "scope SHA-256")?;
        validate_sha256(profile_sha256, "profile SHA-256")?;

        let run_dir = root.join(run_id);
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder.create(&run_dir).context("run ledger directory already exists or cannot be created")?;
        verify_path_components(&run_dir, false)?;
        let directory_metadata = fs::symlink_metadata(&run_dir)?;
        ensure!(
            directory_metadata.file_type().is_dir()
                && directory_metadata.uid() == current_uid()
                && directory_metadata.mode() & 0o7777 == 0o700,
            "run ledger directory failed private-owner/mode checks"
        );

        let now = unix_time_seconds()?;
        let payload = LifecycleLedger {
            schema_version: SCHEMA_VERSION,
            backend_kind: BACKEND_KIND.to_string(),
            run_id: run_id.to_string(),
            task_id: task_id.to_string(),
            entry_name: entry_name.to_string(),
            source_tree_sha256: source_tree_sha256.to_string(),
            manifest_sha256: manifest_sha256.to_string(),
            scope_sha256: scope_sha256.to_string(),
            profile_sha256: profile_sha256.to_string(),
            state: LifecycleState::New,
            created_at_unix_seconds: now,
            updated_at_unix_seconds: now,
            resources: Vec::new(),
            transitions: vec![LifecycleTransition { from: None, to: LifecycleState::New, unix_time_seconds: now, reason_code: "ledger-created".to_string() }],
        };
        let mut ledger = Self {
            root: root.to_path_buf(),
            run_dir: run_dir.clone(),
            path: run_dir.join("lifecycle.json"),
            payload,
            target_identity: None,
            write_outcome_uncertain: false,
            recovery_required: false,
        };
        ledger.persist(true)?;
        Ok(ledger)
    }

    /// Re-open a persisted run only when every immutable identity supplied by the
    /// caller matches the validated ledger. This reconstructs the inventory after a
    /// process restart; it does not discover provider-side resources absent from the ledger.
    #[allow(clippy::too_many_arguments)]
    pub fn open_existing(
        root: &Path,
        run_id: &str,
        expected_task_id: &str,
        expected_entry_name: &str,
        expected_source_tree_sha256: &str,
        expected_manifest_sha256: &str,
        expected_scope_sha256: &str,
        expected_profile_sha256: &str,
    ) -> Result<Self> {
        ensure!(root == expected_ledger_root()?, "ledger path is not the canonical private services-run directory");
        verify_path_components(root, false)?;
        verify_parent_directories(root.parent().context("ledger root has no parent")?)?;
        let root_metadata = fs::symlink_metadata(root).context("private ledger root is unavailable")?;
        ensure!(
            root_metadata.file_type().is_dir()
                && root_metadata.uid() == current_uid()
                && root_metadata.mode() & 0o7777 == 0o700,
            "ledger root owner/mode is invalid"
        );

        validate_safe_identifier(run_id, "run ID")?;
        validate_safe_identifier(expected_task_id, "task ID")?;
        validate_safe_identifier(expected_entry_name, "entry name")?;
        validate_sha256(expected_source_tree_sha256, "expected source-tree SHA-256")?;
        validate_sha256(expected_manifest_sha256, "expected manifest SHA-256")?;
        validate_sha256(expected_scope_sha256, "expected scope SHA-256")?;
        validate_sha256(expected_profile_sha256, "expected profile SHA-256")?;

        let run_dir = root.join(run_id);
        verify_path_components(&run_dir, false)?;
        let directory_metadata = fs::symlink_metadata(&run_dir).context("run ledger directory is unavailable")?;
        ensure!(
            directory_metadata.file_type().is_dir()
                && directory_metadata.uid() == current_uid()
                && directory_metadata.mode() & 0o7777 == 0o700,
            "run ledger directory owner/mode is invalid"
        );

        let path = run_dir.join("lifecycle.json");
        let before = fs::symlink_metadata(&path).context("persisted lifecycle ledger is unavailable")?;
        ensure!(
            before.file_type().is_file()
                && before.uid() == current_uid()
                && before.mode() & 0o7777 == 0o600
                && before.len() > 0
                && before.len() <= MAX_LEDGER_BYTES as u64,
            "persisted lifecycle ledger identity/mode/size is invalid"
        );
        let mut file = File::open(&path).context("cannot open persisted lifecycle ledger")?;
        let opened = file.metadata().context("cannot inspect opened lifecycle ledger")?;
        ensure!(
            opened.file_type().is_file()
                && opened.dev() == before.dev()
                && opened.ino() == before.ino()
                && opened.uid() == current_uid()
                && opened.mode() & 0o7777 == 0o600
                && opened.len() > 0
                && opened.len() <= MAX_LEDGER_BYTES as u64
                && same_file_snapshot(&before, &opened),
            "persisted lifecycle ledger changed between path inspection and open"
        );
        let mut bytes = Vec::with_capacity(opened.len() as usize);
        file.try_clone()
            .context("cannot clone lifecycle ledger handle for bounded read")?
            .take((MAX_LEDGER_BYTES + 1) as u64)
            .read_to_end(&mut bytes)
            .context("cannot read persisted lifecycle ledger")?;
        ensure!(bytes.len() <= MAX_LEDGER_BYTES, "persisted lifecycle ledger exceeded its read bound");

        let after_file = file.metadata().context("cannot re-inspect opened lifecycle ledger")?;
        let after_path = fs::symlink_metadata(&path).context("lifecycle ledger path disappeared during read")?;
        ensure!(same_file_snapshot(&opened, &after_file), "persisted lifecycle ledger changed while being read");
        ensure!(
            after_path.file_type().is_file()
                && after_path.uid() == current_uid()
                && after_path.mode() & 0o7777 == 0o600
                && same_file_snapshot(&opened, &after_path),
            "persisted lifecycle ledger path was replaced or changed while being read"
        );

        let payload: LifecycleLedger = serde_json::from_slice(&bytes)
            .context("persisted lifecycle ledger JSON is invalid")?;
        validate_loaded_ledger(
            &payload,
            run_id,
            expected_task_id,
            expected_entry_name,
            expected_source_tree_sha256,
            expected_manifest_sha256,
            expected_scope_sha256,
            expected_profile_sha256,
        )?;

        Ok(Self {
            root: root.to_path_buf(),
            run_dir,
            path,
            payload,
            target_identity: Some((after_path.dev(), after_path.ino())),
            write_outcome_uncertain: false,
            recovery_required: true,
        })
    }

    pub fn state(&self) -> &LifecycleState { &self.payload.state }
    pub fn payload(&self) -> &LifecycleLedger { &self.payload }
    pub fn write_outcome_uncertain(&self) -> bool { self.write_outcome_uncertain }
    pub fn recovery_required(&self) -> bool { self.recovery_required }

    pub fn transition(&mut self, next: LifecycleState, reason_code: &str) -> Result<()> {
        ensure!(
            !self.write_outcome_uncertain && !self.recovery_required,
            "lifecycle ledger is blocked pending write/recovery reconciliation"
        );
        ensure!(self.payload.state.allows(&next), "invalid lifecycle transition {:?} -> {:?}", self.payload.state, next);
        ensure!(
            self.payload.transitions.len() < MAX_LEDGER_TRANSITIONS,
            "lifecycle transition count exceeded its bounded ledger budget"
        );
        validate_safe_identifier(reason_code, "transition reason code")?;
        let previous = self.payload.state.clone();
        let previous_updated_at = self.payload.updated_at_unix_seconds;
        let now = unix_time_seconds()?.max(previous_updated_at);
        self.payload.state = next.clone();
        self.payload.updated_at_unix_seconds = now;
        self.payload.transitions.push(LifecycleTransition { from: Some(previous.clone()), to: next, unix_time_seconds: now, reason_code: reason_code.to_string() });
        if let Err(error) = self.persist(false) {
            if self.write_outcome_uncertain {
                return Err(error).context("lifecycle ledger replacement may be visible but durability is uncertain; candidate state is retained and further writes are blocked");
            }
            self.payload.state = previous;
            self.payload.transitions.pop();
            self.payload.updated_at_unix_seconds = previous_updated_at;
            return Err(error).context("lifecycle transition was not committed");
        }
        Ok(())
    }

    pub fn register_resource(&mut self, resource: ResourceRecord) -> Result<()> {
        ensure!(
            !self.write_outcome_uncertain && !self.recovery_required,
            "lifecycle ledger is blocked pending write/recovery reconciliation"
        );
        validate_resource_registration_phase(
            &self.payload.state,
            &self.payload.resources,
            &resource,
        )?;
        ensure!(
            self.payload.resources.len() < MAX_LEDGER_RESOURCES,
            "lifecycle resource inventory exceeded its bounded ledger budget"
        );
        validate_safe_identifier(&resource.provider_id, "provider resource ID")?;
        validate_safe_identifier(&resource.canonical_name, "resource name")?;
        let expected_labels = BTreeMap::from([
            ("amai.schema_version".to_string(), SCHEMA_VERSION.to_string()),
            ("amai.run_id".to_string(), self.payload.run_id.clone()),
            ("amai.task_id".to_string(), self.payload.task_id.clone()),
            ("amai.entry_name".to_string(), self.payload.entry_name.clone()),
            ("amai.source_tree_sha256".to_string(), self.payload.source_tree_sha256.clone()),
            ("amai.manifest_sha256".to_string(), self.payload.manifest_sha256.clone()),
            ("amai.scope_sha256".to_string(), self.payload.scope_sha256.clone()),
            ("amai.profile_sha256".to_string(), self.payload.profile_sha256.clone()),
        ]);
        for (key, expected) in expected_labels {
            ensure!(resource.ownership_labels.get(&key) == Some(&expected), "resource ownership label {} mismatches ledger", key);
        }
        let allowed_labels: BTreeSet<&str> = ["amai.schema_version", "amai.run_id", "amai.task_id", "amai.entry_name", "amai.source_tree_sha256", "amai.manifest_sha256", "amai.scope_sha256", "amai.profile_sha256", "amai.image_sha256"].into_iter().collect();
        ensure!(resource.ownership_labels.keys().all(|key| allowed_labels.contains(key.as_str())), "resource has an unknown ownership label");
        validate_resource_image_identity(&resource)?;
        ensure!(!resource.provider_id.is_empty() && !resource.canonical_name.is_empty(), "resource provider ID/name must be non-empty");
        ensure!(!self.payload.resources.iter().any(|existing| existing.kind == resource.kind && existing.provider_id == resource.provider_id), "resource provider ID is duplicated in this run");
        validate_resource_cleanup_dependencies(&self.payload.resources, &resource)?;
        let previous_updated_at = self.payload.updated_at_unix_seconds;
        let next_updated_at = unix_time_seconds()?.max(previous_updated_at);
        ensure!(
            resource.registered_at_unix_seconds >= self.payload.created_at_unix_seconds
                && resource.registered_at_unix_seconds <= next_updated_at,
            "resource registration timestamp is outside the run lifetime"
        );
        self.payload.resources.push(resource);
        self.payload.updated_at_unix_seconds = next_updated_at;
        if let Err(error) = self.persist(false) {
            if self.write_outcome_uncertain {
                return Err(error).context("resource ledger replacement may be visible but durability is uncertain; retained resource record must be used for cleanup/recovery");
            }
            self.payload.resources.pop();
            self.payload.updated_at_unix_seconds = previous_updated_at;
            return Err(error).context("resource record was not committed");
        }
        Ok(())
    }

    pub fn cleanup_inventory_reverse_order(&self) -> Result<Vec<ResourceRecord>> {
        ensure!(
            self.recovery_required
                || cleanup_inventory_is_available(&self.payload.state, self.write_outcome_uncertain),
            "cleanup inventory is only available while cleaning up or recovering a ledger"
        );
        cleanup_inventory_dependency_order(&self.payload.resources)
    }

    fn persist(&mut self, initial: bool) -> Result<()> {
        ensure!(
            !self.write_outcome_uncertain && !self.recovery_required,
            "lifecycle ledger has an unresolved prior write/recovery outcome"
        );
        ensure!(self.root == expected_ledger_root()?, "ledger root changed from canonical path");
        verify_path_components(&self.run_dir, false)?;
        let directory = fs::symlink_metadata(&self.run_dir).context("run ledger directory is missing")?;
        ensure!(
            directory.file_type().is_dir()
                && directory.uid() == current_uid()
                && directory.mode() & 0o7777 == 0o700,
            "run ledger directory is no longer private"
        );
        let bytes = serde_json::to_vec(&self.payload).context("cannot encode lifecycle ledger")?;
        ensure!(bytes.len() <= MAX_LEDGER_BYTES, "lifecycle ledger exceeded its byte budget");
        if initial {
            ensure!(!self.path.exists() && fs::symlink_metadata(&self.path).is_err(), "lifecycle ledger already exists");
        } else {
            let before = fs::symlink_metadata(&self.path).context("lifecycle ledger is missing")?;
            ensure!(
                before.file_type().is_file()
                    && before.uid() == current_uid()
                    && before.mode() & 0o7777 == 0o600,
                "lifecycle ledger identity/mode is invalid"
            );
            ensure!(self.target_identity == Some((before.dev(), before.ino())), "lifecycle ledger was replaced outside this writer");
        }
        let temp = self.run_dir.join(format!(".lifecycle-{}-{}.tmp", std::process::id(), Uuid::new_v4().simple()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true).mode(0o600);
        let write_result = (|| -> Result<()> {
            let mut file = options.open(&temp).context("cannot create private temporary ledger")?;
            file.write_all(&bytes).context("cannot write temporary ledger")?;
            file.sync_all().context("cannot fsync temporary ledger")?;
            drop(file);
            if initial {
                fs::hard_link(&temp, &self.path).context("cannot create lifecycle ledger without overwriting existing file")?;
                self.write_outcome_uncertain = true;
            } else {
                let current = fs::symlink_metadata(&self.path).context("ledger target disappeared before replace")?;
                ensure!(self.target_identity == Some((current.dev(), current.ino())), "ledger target changed before atomic replacement");
                fs::rename(&temp, &self.path).context("cannot atomically replace lifecycle ledger")?;
                self.write_outcome_uncertain = true;
            }

            // Once link/rename succeeds, the new record may be visible even if a later
            // metadata read or directory fsync fails. Record its identity as early as
            // possible and never let callers roll the in-memory candidate back silently.
            let after_replace = fs::symlink_metadata(&self.path)
                .context("ledger replacement may be visible but its identity could not be verified")?;
            ensure!(
                after_replace.file_type().is_file()
                    && after_replace.uid() == current_uid()
                    && after_replace.mode() & 0o7777 == 0o600,
                "replacement lifecycle ledger failed privacy checks"
            );
            self.target_identity = Some((after_replace.dev(), after_replace.ino()));

            if initial {
                fs::remove_file(&temp).context("cannot remove ledger temporary hard link")?;
            }
            File::open(&self.run_dir)
                .context("cannot open ledger directory for fsync")?
                .sync_all()
                .context("cannot fsync ledger directory")?;
            let after = fs::symlink_metadata(&self.path).context("persisted lifecycle ledger is missing")?;
            ensure!(
                after.file_type().is_file()
                    && after.uid() == current_uid()
                    && after.mode() & 0o7777 == 0o600,
                "persisted lifecycle ledger failed privacy checks"
            );
            ensure!(
                self.target_identity == Some((after.dev(), after.ino())),
                "lifecycle ledger was replaced during durability verification"
            );
            self.write_outcome_uncertain = false;
            Ok(())
        })();
        if temp.exists() {
            fs::remove_file(&temp).context("cannot remove ledger temporary file")?;
        }
        write_result
    }
}

fn cleanup_inventory_is_available(state: &LifecycleState, write_outcome_uncertain: bool) -> bool {
    write_outcome_uncertain
        || matches!(
            state,
            LifecycleState::CleanupRequired
                | LifecycleState::CleanupFailed
                | LifecycleState::ChildStopped
                | LifecycleState::ServicesStopped
        )
}

#[allow(clippy::too_many_arguments)]
fn validate_loaded_ledger(
    ledger: &LifecycleLedger,
    expected_run_id: &str,
    expected_task_id: &str,
    expected_entry_name: &str,
    expected_source_tree_sha256: &str,
    expected_manifest_sha256: &str,
    expected_scope_sha256: &str,
    expected_profile_sha256: &str,
) -> Result<()> {
    ensure!(ledger.schema_version == SCHEMA_VERSION, "persisted ledger schema version is unsupported");
    ensure!(ledger.backend_kind == BACKEND_KIND, "persisted ledger backend kind is unsupported");
    ensure!(ledger.run_id == expected_run_id, "persisted ledger run ID does not match its directory");
    ensure!(ledger.task_id == expected_task_id, "persisted ledger task ID does not match the expected task");
    ensure!(ledger.entry_name == expected_entry_name, "persisted ledger entry does not match the expected entry");
    ensure!(ledger.source_tree_sha256 == expected_source_tree_sha256, "persisted ledger source-tree hash does not match");
    ensure!(ledger.manifest_sha256 == expected_manifest_sha256, "persisted ledger manifest hash does not match");
    ensure!(ledger.scope_sha256 == expected_scope_sha256, "persisted ledger scope hash does not match");
    ensure!(ledger.profile_sha256 == expected_profile_sha256, "persisted ledger profile hash does not match");
    validate_safe_identifier(&ledger.run_id, "persisted run ID")?;
    validate_safe_identifier(&ledger.task_id, "persisted task ID")?;
    validate_safe_identifier(&ledger.entry_name, "persisted entry name")?;
    validate_sha256(&ledger.source_tree_sha256, "persisted source-tree SHA-256")?;
    validate_sha256(&ledger.manifest_sha256, "persisted manifest SHA-256")?;
    validate_sha256(&ledger.scope_sha256, "persisted scope SHA-256")?;
    validate_sha256(&ledger.profile_sha256, "persisted profile SHA-256")?;

    ensure!(
        !ledger.transitions.is_empty() && ledger.transitions.len() <= MAX_LEDGER_TRANSITIONS,
        "persisted ledger transition count is outside bounds"
    );
    ensure!(
        ledger.resources.len() <= MAX_LEDGER_RESOURCES,
        "persisted ledger resource count is outside bounds"
    );
    ensure!(
        ledger.created_at_unix_seconds <= ledger.updated_at_unix_seconds,
        "persisted ledger timestamps are inconsistent"
    );
    let first = &ledger.transitions[0];
    ensure!(
        first.from.is_none()
            && first.to == LifecycleState::New
            && first.unix_time_seconds == ledger.created_at_unix_seconds,
        "persisted ledger must begin with its New creation transition"
    );
    validate_safe_identifier(&first.reason_code, "initial lifecycle reason code")?;

    let mut previous_state = LifecycleState::New;
    let mut previous_timestamp = first.unix_time_seconds;
    for transition in ledger.transitions.iter().skip(1) {
        ensure!(
            transition.from.as_ref() == Some(&previous_state),
            "persisted ledger transition has an invalid predecessor"
        );
        ensure!(
            previous_state.allows(&transition.to),
            "persisted ledger contains a forbidden lifecycle transition"
        );
        ensure!(
            transition.unix_time_seconds >= previous_timestamp
                && transition.unix_time_seconds <= ledger.updated_at_unix_seconds,
            "persisted ledger transition timestamps are inconsistent"
        );
        validate_safe_identifier(&transition.reason_code, "lifecycle reason code")?;
        previous_state = transition.to.clone();
        previous_timestamp = transition.unix_time_seconds;
    }
    ensure!(ledger.state == previous_state, "persisted ledger state does not match its transition history");
    if matches!(ledger.state, LifecycleState::New | LifecycleState::Failed) {
        ensure!(
            ledger.resources.is_empty(),
            "a New/Failed ledger cannot contain registered resources"
        );
    }

    let mut resource_keys = BTreeSet::new();
    for resource in &ledger.resources {
        ensure!(
            matches!(resource.kind.as_str(), "container" | "network" | "volume" | "endpoint-proxy" | "credential"),
            "persisted ledger contains an unsupported resource kind"
        );
        validate_safe_identifier(&resource.provider_id, "persisted provider resource ID")?;
        validate_safe_identifier(&resource.canonical_name, "persisted resource name")?;
        ensure!(
            resource.registered_at_unix_seconds >= ledger.created_at_unix_seconds
                && resource.registered_at_unix_seconds <= ledger.updated_at_unix_seconds,
            "persisted resource timestamp is outside the run lifetime"
        );
        ensure!(
            resource_keys.insert((resource.kind.clone(), resource.provider_id.clone())),
            "persisted ledger contains a duplicate provider resource ID"
        );

        let expected_labels = BTreeMap::from([
            ("amai.schema_version".to_string(), SCHEMA_VERSION.to_string()),
            ("amai.run_id".to_string(), ledger.run_id.clone()),
            ("amai.task_id".to_string(), ledger.task_id.clone()),
            ("amai.entry_name".to_string(), ledger.entry_name.clone()),
            ("amai.source_tree_sha256".to_string(), ledger.source_tree_sha256.clone()),
            ("amai.manifest_sha256".to_string(), ledger.manifest_sha256.clone()),
            ("amai.scope_sha256".to_string(), ledger.scope_sha256.clone()),
            ("amai.profile_sha256".to_string(), ledger.profile_sha256.clone()),
        ]);
        for (key, value) in expected_labels {
            ensure!(resource.ownership_labels.get(&key) == Some(&value), "persisted resource ownership label {} does not match ledger", key);
        }
        let allowed_labels: BTreeSet<&str> = [
            "amai.schema_version", "amai.run_id", "amai.task_id", "amai.entry_name",
            "amai.source_tree_sha256", "amai.manifest_sha256", "amai.scope_sha256",
            "amai.profile_sha256", "amai.image_sha256",
        ].into_iter().collect();
        ensure!(resource.ownership_labels.keys().all(|key| allowed_labels.contains(key.as_str())), "persisted resource contains an unknown ownership label");
        validate_resource_image_identity(resource)?;
    }
    validate_cleanup_dependency_graph(&ledger.resources)?;
    Ok(())
}

fn validate_resource_image_identity(resource: &ResourceRecord) -> Result<()> {
    match (&resource.image_sha256, resource.ownership_labels.get("amai.image_sha256")) {
        (Some(image_hash), Some(label_hash)) => {
            validate_sha256(image_hash, "resource image SHA-256")?;
            validate_sha256(label_hash, "resource image ownership-label SHA-256")?;
            ensure!(image_hash == label_hash, "resource image hash does not match ownership label");
        }
        (Some(_), None) => bail!("resource image hash is missing its ownership label"),
        (None, Some(_)) => bail!("resource image ownership label is present without a record image hash"),
        (None, None) => {}
    }
    ensure!(
        resource.kind != "container" || resource.image_sha256.is_some(),
        "container resource must include immutable image SHA-256 evidence"
    );
    Ok(())
}

fn child_endpoint_security_key(endpoint: &ChildEndpoint) -> (String, String, u16) {
    (
        endpoint.service_id.clone(),
        endpoint.protocol.clone(),
        endpoint.port,
    )
}

fn validate_unique_child_endpoint_keys(endpoints: &[ChildEndpoint]) -> Result<()> {
    let mut seen = BTreeSet::new();
    for endpoint in endpoints {
        ensure!(
            seen.insert(child_endpoint_security_key(endpoint)),
            "child endpoint service/protocol/port must not be duplicated with any TLS policy"
        );
    }
    Ok(())
}

fn resource_identity(kind: &str, provider_id: &str) -> ResourceIdentity {
    ResourceIdentity {
        kind: kind.to_string(),
        provider_id: provider_id.to_string(),
    }
}

fn validate_resource_registration_phase(
    state: &LifecycleState,
    existing: &[ResourceRecord],
    candidate: &ResourceRecord,
) -> Result<()> {
    ensure!(
        matches!(
            *state,
            LifecycleState::PreflightOk
                | LifecycleState::NetworkCreated
                | LifecycleState::ServicesCreated
                | LifecycleState::ServiceIdentityChecked
                | LifecycleState::ChildCreated
        ),
        "resource registration is not permitted in this lifecycle state"
    );
    ensure!(
        matches!(
            candidate.kind.as_str(),
            "container" | "network" | "volume" | "endpoint-proxy" | "credential"
        ),
        "unsupported ledger resource kind"
    );
    if candidate.kind == "network" {
        ensure!(
            *state == LifecycleState::PreflightOk
                && existing.iter().all(|resource| resource.kind == "network"),
            "network resources must be registered in PreflightOk before all non-network resources"
        );
    } else {
        ensure!(
            matches!(
                *state,
                LifecycleState::NetworkCreated
                    | LifecycleState::ServicesCreated
                    | LifecycleState::ServiceIdentityChecked
                    | LifecycleState::ChildCreated
            ),
            "non-network resources can only be registered after network creation"
        );
        ensure!(
            existing.iter().any(|resource| resource.kind == "network"),
            "non-network resource requires a previously registered run network"
        );
    }
    Ok(())
}

/// Backend v1 deliberately uses a conservative LIFO resource stack: every new
/// resource must depend on every resource already durably registered in this run.
/// This avoids trying to infer provider-specific dependencies from resource names
/// and guarantees reverse cleanup keeps earlier resources alive until later ones
/// have been removed. SCHEMA_VERSION 2 records this contract explicitly.
fn validate_resource_cleanup_dependencies(
    existing: &[ResourceRecord],
    candidate: &ResourceRecord,
) -> Result<()> {
    ensure!(
        candidate.cleanup_dependencies.len() == existing.len(),
        "v1 cleanup stack requires the new resource to depend on every existing resource"
    );
    let candidate_identity = resource_identity(&candidate.kind, &candidate.provider_id);
    let mut dependencies = BTreeSet::new();
    for dependency in &candidate.cleanup_dependencies {
        ensure!(
            matches!(
                dependency.kind.as_str(),
                "container" | "network" | "volume" | "endpoint-proxy" | "credential"
            ),
            "cleanup dependency has an unsupported resource kind"
        );
        validate_safe_identifier(&dependency.provider_id, "cleanup dependency provider ID")?;
        ensure!(
            dependency != &candidate_identity,
            "resource cannot depend on itself for cleanup"
        );
        ensure!(
            dependencies.insert(dependency.clone()),
            "resource cleanup dependencies must be unique"
        );
        ensure!(
            existing.iter().any(|resource| {
                resource.kind == dependency.kind && resource.provider_id == dependency.provider_id
            }),
            "cleanup dependency must reference an already registered resource in this run"
        );
    }
    for resource in existing {
        let expected = resource_identity(&resource.kind, &resource.provider_id);
        ensure!(
            dependencies.contains(&expected),
            "v1 cleanup stack dependency list must contain every existing resource"
        );
    }
    Ok(())
}

/// Verify a persisted dependency graph and return an order where every dependent
/// resource appears before the resources it depends on. Resource count is already
/// bounded by MAX_LEDGER_RESOURCES; all graph work is therefore bounded as well.
fn cleanup_inventory_dependency_order(resources: &[ResourceRecord]) -> Result<Vec<ResourceRecord>> {
    validate_cleanup_dependency_graph(resources)?;

    let identities: Vec<ResourceIdentity> = resources
        .iter()
        .map(|resource| resource_identity(&resource.kind, &resource.provider_id))
        .collect();
    let index_by_identity: BTreeMap<ResourceIdentity, usize> = identities
        .iter()
        .cloned()
        .enumerate()
        .map(|(index, identity)| (identity, index))
        .collect();

    // If A depends on B, A must be removed before B. Treat A as the prerequisite
    // node and increment B's incoming count; nodes with zero incoming count are
    // resources that no other resource needs to outlive.
    let mut incoming_dependents = vec![0usize; resources.len()];
    let mut dependencies_by_index = vec![Vec::<usize>::new(); resources.len()];
    for (index, resource) in resources.iter().enumerate() {
        for dependency in &resource.cleanup_dependencies {
            let dependency_index = *index_by_identity
                .get(dependency)
                .context("cleanup dependency is missing from the resource index")?;
            incoming_dependents[dependency_index] += 1;
            dependencies_by_index[index].push(dependency_index);
        }
    }

    let mut ready = BTreeSet::<usize>::new();
    for (index, count) in incoming_dependents.iter().enumerate() {
        if *count == 0 {
            ready.insert(index);
        }
    }

    let mut ordered = Vec::with_capacity(resources.len());
    while let Some(index) = ready.pop_last() {
        ordered.push(resources[index].clone());
        for dependency_index in &dependencies_by_index[index] {
            incoming_dependents[*dependency_index] -= 1;
            if incoming_dependents[*dependency_index] == 0 {
                ready.insert(*dependency_index);
            }
        }
    }
    ensure!(
        ordered.len() == resources.len(),
        "cleanup dependency graph contains a cycle"
    );
    Ok(ordered)
}

fn validate_cleanup_dependency_graph(resources: &[ResourceRecord]) -> Result<()> {
    let mut index_by_identity = BTreeMap::<ResourceIdentity, usize>::new();
    for (index, resource) in resources.iter().enumerate() {
        let identity = resource_identity(&resource.kind, &resource.provider_id);
        ensure!(
            index_by_identity.insert(identity, index).is_none(),
            "cleanup dependency graph contains a duplicate resource identity"
        );
    }

    let mut saw_non_network_resource = false;
    let mut saw_network_resource = false;
    for (index, resource) in resources.iter().enumerate() {
        if resource.kind == "network" {
            ensure!(
                !saw_non_network_resource,
                "persisted network resource appears after a dependent non-network resource"
            );
            saw_network_resource = true;
        } else {
            saw_non_network_resource = true;
            ensure!(
                saw_network_resource,
                "persisted non-network resource appears before a run network"
            );
        }

        let identity = resource_identity(&resource.kind, &resource.provider_id);
        let mut seen = BTreeSet::new();
        for dependency in &resource.cleanup_dependencies {
            ensure!(
                dependency != &identity,
                "resource cannot depend on itself for cleanup"
            );
            ensure!(
                seen.insert(dependency.clone()),
                "resource cleanup dependencies must be unique"
            );
            let dependency_index = *index_by_identity
                .get(dependency)
                .context("cleanup dependency refers to an unregistered resource")?;
            ensure!(
                dependency_index < index,
                "v1 cleanup stack dependencies may only refer to earlier registered resources"
            );
        }
        let expected: BTreeSet<ResourceIdentity> = resources
            .iter()
            .take(index)
            .map(|earlier| resource_identity(&earlier.kind, &earlier.provider_id))
            .collect();
        ensure!(
            seen.len() == index && seen == expected,
            "persisted resource does not declare the complete prior-resource cleanup stack"
        );
    }

    // Every dependency must reference a resource earlier in the inventory. This
    // stack contract forbids forward references and cycles by construction.
    Ok(())
}

fn validate_pin(path: &Path, digest: &str, label: &str) -> Result<()> {
    validate_absolute_path(path, label)?;
    validate_sha256(digest, &format!("{label} SHA-256"))
}

fn validate_absolute_path(path: &Path, label: &str) -> Result<()> {
    ensure!(path.is_absolute(), "{label} must be absolute");
    ensure!(path.components().all(|part| !matches!(part, Component::ParentDir)), "{label} must not contain parent traversal");
    ensure!(!path.to_string_lossy().chars().any(char::is_whitespace), "{label} must not contain whitespace");
    Ok(())
}

fn validate_version(value: &str, label: &str) -> Result<()> {
    ensure!(!value.is_empty() && value.len() <= 128, "{label} is empty or too long");
    ensure!(value.chars().all(|ch| ch.is_ascii_alphanumeric() || "._:+/-".contains(ch)), "{label} has unsupported characters");
    ensure!(!value.contains('<') && !value.contains('>'), "{label} contains an unresolved placeholder");
    Ok(())
}

fn validate_sha256(value: &str, label: &str) -> Result<()> {
    ensure!(value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()), "{label} must be 64 lowercase hex characters");
    Ok(())
}

fn validate_immutable_image(image: &str) -> Result<()> {
    let (name, digest) = image.rsplit_once("@sha256:").context("image must use immutable name@sha256 digest, never a tag")?;
    ensure!(!name.is_empty() && !name.chars().any(char::is_whitespace), "image reference is invalid");
    validate_sha256(digest, "image digest")
}

fn validate_fixed_argv(argv: &[String], label: &str) -> Result<()> {
    ensure!(!argv.is_empty() && argv.len() <= 32, "{label} must contain 1-32 fixed arguments");
    for argument in argv {
        ensure!(!argument.is_empty() && argument.len() <= 256 && !argument.contains('\0') && !argument.contains('\n') && !argument.contains('\r'), "{label} contains an invalid argument");
        ensure!(!argument.contains('<') && !argument.contains('>'), "{label} contains an unresolved placeholder");
    }
    Ok(())
}

fn validate_safe_identifier(value: &str, label: &str) -> Result<()> {
    ensure!(!value.is_empty() && value.len() <= 128, "{label} length is out of range");
    ensure!(value.chars().all(|ch| ch.is_ascii_alphanumeric() || "_.:-".contains(ch)), "{label} contains unsupported characters");
    Ok(())
}

fn verify_path_components(path: &Path, allow_missing_leaf: bool) -> Result<()> {
    validate_absolute_path(path, "filesystem path")?;
    let mut current = PathBuf::from("/");
    let components: Vec<_> = path.components().collect();
    for (index, component) in components.iter().enumerate().skip(1) {
        current.push(component.as_os_str());
        match fs::symlink_metadata(&current) {
            Ok(metadata) => ensure!(!metadata.file_type().is_symlink(), "path contains a symlink component: {}", current.display()),
            Err(error) if allow_missing_leaf && index + 1 == components.len() && error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error).with_context(|| format!("cannot inspect path component {}", current.display())),
        }
    }
    Ok(())
}

fn verify_parent_directories(path: &Path) -> Result<()> {
    verify_path_components(path, false)?;
    let mut current = Some(path);
    while let Some(directory) = current {
        let metadata = fs::symlink_metadata(directory).with_context(|| format!("parent directory {} is unavailable", directory.display()))?;
        ensure!(metadata.file_type().is_dir() && !metadata.file_type().is_symlink(), "parent path component must be a real directory");
        ensure!(metadata.mode() & 0o022 == 0, "parent directory {} is group/world writable", directory.display());
        current = directory.parent();
    }
    Ok(())
}

fn same_file_snapshot(left: &fs::Metadata, right: &fs::Metadata) -> bool {
    left.dev() == right.dev()
        && left.ino() == right.ino()
        && left.len() == right.len()
        && left.mtime() == right.mtime()
        && left.mtime_nsec() == right.mtime_nsec()
        && left.ctime() == right.ctime()
        && left.ctime_nsec() == right.ctime_nsec()
}

fn current_uid() -> u32 {
    // Linux real UID; this module is Linux-specific by the Amai runner contract.
    unsafe { getuid() }
}

fn unix_time_seconds() -> Result<u64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH).context("system clock is before Unix epoch")?.as_secs())
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

#[cfg(test)]
mod endpoint_policy_tests {
    use super::{ChildEndpoint, child_endpoint_security_key, validate_unique_child_endpoint_keys};

    #[test]
    fn tls_policy_does_not_make_duplicate_endpoint_tuples_distinct() {
        let required = ChildEndpoint {
            service_id: "postgres".to_string(),
            protocol: "tcp".to_string(),
            port: 5432,
            tls_policy: "required".to_string(),
        };
        let disabled = ChildEndpoint {
            tls_policy: "disabled".to_string(),
            ..required.clone()
        };
        assert_eq!(
            child_endpoint_security_key(&required),
            child_endpoint_security_key(&disabled)
        );
        assert!(validate_unique_child_endpoint_keys(&[required.clone()]).is_ok());
        assert!(
            validate_unique_child_endpoint_keys(&[required, disabled]).is_err(),
            "conflicting TLS policies for the same endpoint must be rejected by the validator"
        );
    }
}

#[cfg(test)]
mod cleanup_dependency_tests {
    use super::{
        cleanup_inventory_dependency_order, resource_identity,
        validate_resource_cleanup_dependencies, validate_resource_registration_phase,
        LifecycleState, ResourceIdentity, ResourceRecord,
    };
    use std::collections::BTreeMap;

    fn resource(kind: &str, id: &str, dependencies: Vec<ResourceIdentity>) -> ResourceRecord {
        ResourceRecord {
            kind: kind.to_string(),
            provider_id: id.to_string(),
            canonical_name: format!("{kind}-{id}"),
            ownership_labels: BTreeMap::new(),
            image_sha256: if kind == "container" {
                Some("a".repeat(64))
            } else {
                None
            },
            cleanup_dependencies: dependencies,
            registered_at_unix_seconds: 100,
        }
    }

    #[test]
    fn networks_must_be_registered_before_non_network_resources() {
        let network = resource("network", "net-01", Vec::new());
        let service = resource("container", "service-01", Vec::new());

        assert!(validate_resource_registration_phase(
            &LifecycleState::PreflightOk,
            &[],
            &network,
        ).is_ok());
        assert!(validate_resource_registration_phase(
            &LifecycleState::PreflightOk,
            &[],
            &service,
        ).is_err());
        assert!(validate_resource_registration_phase(
            &LifecycleState::NetworkCreated,
            std::slice::from_ref(&network),
            &service,
        ).is_ok());
        assert!(validate_resource_registration_phase(
            &LifecycleState::ChildCreated,
            std::slice::from_ref(&service),
            &network,
        ).is_err());
    }

    #[test]
    fn cleanup_order_is_reverse_creation_stack() {
        let network = resource("network", "net-01", Vec::new());
        let network_id = resource_identity(&network.kind, &network.provider_id);
        let service = resource("container", "service-01", vec![network_id.clone()]);
        let service_id = resource_identity(&service.kind, &service.provider_id);
        let child = resource(
            "container",
            "child-01",
            vec![network_id, service_id],
        );

        let ordered = cleanup_inventory_dependency_order(&[network, service, child]).unwrap();
        let ids: Vec<&str> = ordered.iter().map(|item| item.provider_id.as_str()).collect();
        assert_eq!(ids, vec!["child-01", "service-01", "net-01"]);
    }

    #[test]
    fn cleanup_stack_rejects_missing_earlier_dependency() {
        let network = resource("network", "net-01", Vec::new());
        let service = resource("container", "service-01", Vec::new());
        assert!(
            validate_resource_cleanup_dependencies(std::slice::from_ref(&network), &service).is_err(),
            "a later resource must explicitly depend on every earlier resource"
        );
        assert!(
            cleanup_inventory_dependency_order(&[network.clone(), service.clone()]).is_err(),
            "a persisted ledger missing a cleanup dependency must be rejected"
        );
    }

    #[test]
    fn cleanup_stack_rejects_a_network_registered_after_services() {
        let network = resource("network", "net-01", vec![resource_identity("container", "service-01")]);
        let service = resource("container", "service-01", Vec::new());
        assert!(
            cleanup_inventory_dependency_order(&[service, network]).is_err(),
            "cleanup inventory must never allow a network to precede a later dependent"
        );
    }
}

#[cfg(test)]
mod lifecycle_state_tests {
    use super::LifecycleState;

    #[test]
    fn failures_after_resource_creation_must_preserve_cleanup_path() {
        use LifecycleState::*;

        assert!(New.allows(&Failed));
        assert!(!PreflightOk.allows(&Failed));
        assert!(NetworkCreated.allows(&CleanupRequired));
        assert!(NetworkCreated.allows(&ServicesCreated));
        assert!(!NetworkCreated.allows(&Failed));
        assert!(!ServicesCreated.allows(&Failed));
        assert!(!ServiceIdentityChecked.allows(&Failed));
        assert!(!ChildCreated.allows(&Failed));
        assert!(!Executed.allows(&Failed));
        assert!(!ChildStopped.allows(&Failed));
        assert!(!ServicesStopped.allows(&Failed));
        assert!(!ResourcesRemoved.allows(&Failed));
        assert!(ResourcesRemoved.allows(&CleanupRequired));
        assert!(CleanupRequired.allows(&CleanupFailed));
        assert!(CleanupFailed.allows(&CleanupRequired));
        assert!(super::cleanup_inventory_is_available(&CleanupFailed, false));
        assert!(super::cleanup_inventory_is_available(&CleanupRequired, false));
        assert!(!super::cleanup_inventory_is_available(&Failed, false));
        assert!(super::cleanup_inventory_is_available(&Failed, true));
    }

    #[test]
    fn cleanup_retry_does_not_skip_back_to_success() {
        use LifecycleState::*;

        assert!(!CleanupRequired.allows(&PostcheckOk));
        assert!(!CleanupFailed.allows(&ResourcesRemoved));
        assert!(!CleanupFailed.allows(&PostcheckOk));
    }
}

#[cfg(test)]
mod loaded_ledger_tests {
    use super::{
        validate_loaded_ledger, LifecycleLedger, LifecycleState, LifecycleTransition,
    };

    fn fixture() -> LifecycleLedger {
        let digest = "a".repeat(64);
        LifecycleLedger {
            schema_version: super::SCHEMA_VERSION,
            backend_kind: super::BACKEND_KIND.to_string(),
            run_id: "run-01".to_string(),
            task_id: "task-01".to_string(),
            entry_name: "entry-01".to_string(),
            source_tree_sha256: digest.clone(),
            manifest_sha256: digest.clone(),
            scope_sha256: digest.clone(),
            profile_sha256: digest,
            state: LifecycleState::New,
            created_at_unix_seconds: 100,
            updated_at_unix_seconds: 100,
            resources: Vec::new(),
            transitions: vec![LifecycleTransition {
                from: None,
                to: LifecycleState::New,
                unix_time_seconds: 100,
                reason_code: "ledger-created".to_string(),
            }],
        }
    }

    fn validate_fixture(ledger: &LifecycleLedger) -> anyhow::Result<()> {
        validate_loaded_ledger(
            ledger,
            &ledger.run_id,
            &ledger.task_id,
            &ledger.entry_name,
            &ledger.source_tree_sha256,
            &ledger.manifest_sha256,
            &ledger.scope_sha256,
            &ledger.profile_sha256,
        )
    }

    #[test]
    fn reopened_ledger_requires_valid_identity_and_transition_history() {
        let ledger = fixture();
        assert!(validate_fixture(&ledger).is_ok());

        let mut bad_history = fixture();
        bad_history.state = LifecycleState::PreflightOk;
        assert!(validate_fixture(&bad_history).is_err());

        let mut bad_hash = fixture();
        bad_hash.manifest_sha256 = "b".repeat(64);
        assert!(validate_loaded_ledger(
            &bad_hash,
            &bad_hash.run_id,
            &bad_hash.task_id,
            &bad_hash.entry_name,
            &bad_hash.source_tree_sha256,
            &"c".repeat(64),
            &bad_hash.scope_sha256,
            &bad_hash.profile_sha256,
        ).is_err());
    }

    #[test]
    fn reopened_ledger_rejects_resources_when_no_resource_phase_was_recorded() {
        let mut ledger = fixture();
        ledger.resources.push(super::ResourceRecord {
            kind: "network".to_string(),
            provider_id: "net-01".to_string(),
            canonical_name: "run-net-01".to_string(),
            ownership_labels: std::collections::BTreeMap::from([
                ("amai.schema_version".to_string(), super::SCHEMA_VERSION.to_string()),
                ("amai.run_id".to_string(), ledger.run_id.clone()),
                ("amai.task_id".to_string(), ledger.task_id.clone()),
                ("amai.entry_name".to_string(), ledger.entry_name.clone()),
                ("amai.source_tree_sha256".to_string(), ledger.source_tree_sha256.clone()),
                ("amai.manifest_sha256".to_string(), ledger.manifest_sha256.clone()),
                ("amai.scope_sha256".to_string(), ledger.scope_sha256.clone()),
                ("amai.profile_sha256".to_string(), ledger.profile_sha256.clone()),
            ]),
            image_sha256: None,
            cleanup_dependencies: Vec::new(),
            registered_at_unix_seconds: 100,
        });
        assert!(validate_fixture(&ledger).is_err());
    }
}

/// Makes the remaining activation blocker explicit to any future integration.
pub fn activation_blocker() -> &'static str {
    "DISABLED: this module validates profile/ledger data only; no reviewed OCI provisioner, exact-endpoint enforcement adapter, effective-policy read-back, child sandbox integration, or recovery cleanup exists."
}
