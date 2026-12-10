//! Read-only, normalized host resource telemetry shared by the dashboard and
//! the future Resource Governor policy loop. This module deliberately does
//! not change cgroups, processes, or service limits.

use std::ffi::{CStr, c_char, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

use libloading::Library;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct ResourceSnapshot {
    pub schema_version: u16,
    pub provider_id: &'static str,
    pub captured_at_epoch_ms: u64,
    pub captured_at_monotonic_ms: u64,
    pub provider_state: ProviderState,
    pub host_cpu: Option<HostCpuSnapshot>,
    pub host_memory: Option<HostMemorySnapshot>,
    pub memory_pressure: Option<PsiSnapshot>,
    pub memory_reclaim: Option<MemoryReclaimSnapshot>,
    pub cpu_pressure: Option<PsiSnapshot>,
    pub io_pressure: Option<PsiSnapshot>,
    pub cgroup_v2: Option<CgroupV2Snapshot>,
    pub accelerator_provider_state: ProviderState,
    pub accelerators: Vec<AcceleratorSnapshot>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct HostCpuSnapshot {
    pub online_cpus: Option<usize>,
    pub total_jiffies: u64,
    pub busy_jiffies: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct AcceleratorSnapshot {
    pub device_uuid: String,
    pub name: String,
    pub total_memory_bytes: Option<u64>,
    pub used_memory_bytes: Option<u64>,
    pub free_memory_bytes: Option<u64>,
    pub gpu_utilization_percent: Option<u32>,
    pub memory_utilization_percent: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum ProviderState {
    Available,
    Partial,
    Unsupported,
    Unavailable,
}

impl ProviderState {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Available => "доступна",
            Self::Partial => "частично доступна",
            Self::Unsupported => "не поддерживается",
            Self::Unavailable => "недоступна",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct HostMemorySnapshot {
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_free_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct MemoryReclaimSnapshot {
    pub pgscan_direct_pages: u64,
    pub pgscan_kswapd_pages: u64,
    pub pswpin_pages: u64,
    pub pswpout_pages: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub(crate) struct PsiSnapshot {
    pub avg10: Option<f64>,
    pub avg60: Option<f64>,
    pub avg300: Option<f64>,
    pub total_us: Option<u64>,
    pub full_avg10: Option<f64>,
    pub full_avg60: Option<f64>,
    pub full_avg300: Option<f64>,
    pub full_total_us: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct CgroupCpuQuotaLevel {
    pub relative_path: String,
    pub quota_cores: f64,
    pub usage_usec: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct CgroupV2Snapshot {
    pub memory_current_bytes: Option<u64>,
    pub effective_memory_max_bytes: Option<u64>,
    pub effective_memory_headroom_bytes: Option<u64>,
    pub memory_limit_state: LimitState,
    pub effective_cpu_quota_cores: Option<f64>,
    pub cpu_quota_levels: Vec<CgroupCpuQuotaLevel>,
    pub cpu_quota_state: LimitState,
    pub effective_cpuset_cpus: Option<usize>,
    pub cpu_usage_usec: Option<u64>,
    pub capability_state: ProviderState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum LimitState {
    Finite,
    Unlimited,
    Partial,
    Unknown,
}

static PROCESS_MONOTONIC_ORIGIN: OnceLock<Instant> = OnceLock::new();

pub(crate) trait ResourceProvider {
    fn provider_id(&self) -> &'static str;
    fn collect(&self) -> ResourceSnapshot;
}

struct LinuxProcfsCgroupV2Provider;

impl ResourceProvider for LinuxProcfsCgroupV2Provider {
    fn provider_id(&self) -> &'static str {
        "linux_procfs_cgroup_v2"
    }

    fn collect(&self) -> ResourceSnapshot {
        collect_linux_snapshot(self.provider_id())
    }
}

pub(crate) fn collect_resource_snapshot() -> ResourceSnapshot {
    LinuxProcfsCgroupV2Provider.collect()
}

fn collect_linux_snapshot(provider_id: &'static str) -> ResourceSnapshot {
    if !cfg!(target_os = "linux") {
        return ResourceSnapshot {
            schema_version: 4,
            provider_id,
            captured_at_epoch_ms: now_epoch_ms(),
            captured_at_monotonic_ms: monotonic_ms(),
            provider_state: ProviderState::Unsupported,
            host_cpu: None,
            host_memory: None,
            memory_pressure: None,
            memory_reclaim: None,
            cpu_pressure: None,
            io_pressure: None,
            cgroup_v2: None,
            accelerator_provider_state: ProviderState::Unsupported,
            accelerators: Vec::new(),
            notes: vec!["Linux host pressure provider is not available on this platform.".into()],
        };
    }

    let host_cpu = fs::read_to_string("/proc/stat")
        .ok()
        .and_then(|contents| parse_proc_stat_cpu(&contents))
        .map(|mut snapshot| {
            snapshot.online_cpus = fs::read_to_string("/sys/devices/system/cpu/online")
                .ok()
                .and_then(|contents| parse_cpuset_count(&contents));
            snapshot
        });
    let host_memory = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|contents| parse_meminfo(&contents));
    let memory_pressure = read_psi("/proc/pressure/memory");
    let memory_reclaim = fs::read_to_string("/proc/vmstat")
        .ok()
        .and_then(|contents| parse_memory_reclaim(&contents));
    let cpu_pressure = read_psi("/proc/pressure/cpu");
    let io_pressure = read_psi("/proc/pressure/io");
    let cgroup_v2 = detect_cgroup_v2_snapshot();
    let (accelerator_provider_state, accelerators, accelerator_note) =
        collect_nvidia_accelerators();

    let mut notes = Vec::new();
    if let Some(note) = accelerator_note {
        notes.push(note);
    }
    if host_cpu.is_none() {
        notes.push(
            "Host /proc/stat CPU counters unavailable or malformed; CPU usage is unknown.".into(),
        );
    }
    if host_memory.is_none() {
        notes.push(
            "Host /proc/meminfo unavailable or incomplete; memory values are unknown, not zero."
                .into(),
        );
    }
    if memory_pressure.is_none() {
        notes.push("Host memory PSI unavailable; pressure is unknown.".into());
    }
    if memory_reclaim.is_none() {
        notes.push(
            "Host /proc/vmstat reclaim/swap counters unavailable; reclaim pressure is unknown."
                .into(),
        );
    }
    if cgroup_v2.is_none() {
        notes.push("Unified cgroup v2 limits could not be discovered; no cgroup control capability is inferred.".into());
    } else if let Some(cgroup) = &cgroup_v2 {
        if matches!(
            cgroup.memory_limit_state,
            LimitState::Partial | LimitState::Unknown
        ) {
            notes.push(
                "Effective cgroup memory limit is partial or unknown; ancestor headroom must not be inferred."
                    .into(),
            );
        }
        if matches!(
            cgroup.cpu_quota_state,
            LimitState::Partial | LimitState::Unknown
        ) {
            notes.push(
                "Effective cgroup CPU quota is partial or unknown; quota capacity must not be inferred."
                    .into(),
            );
        }
    }

    let available_signals = [
        host_cpu.is_some(),
        host_memory.is_some(),
        memory_pressure.is_some(),
        memory_reclaim.is_some(),
        cpu_pressure.is_some(),
        io_pressure.is_some(),
        cgroup_v2
            .as_ref()
            .is_some_and(|snapshot| snapshot.capability_state == ProviderState::Available),
    ]
    .into_iter()
    .filter(|available| *available)
    .count();
    let provider_state = if available_signals == 7 {
        ProviderState::Available
    } else if available_signals > 0 {
        ProviderState::Partial
    } else {
        ProviderState::Unavailable
    };

    ResourceSnapshot {
        schema_version: 4,
        provider_id,
        captured_at_epoch_ms: now_epoch_ms(),
        captured_at_monotonic_ms: monotonic_ms(),
        provider_state,
        host_cpu,
        host_memory,
        memory_pressure,
        memory_reclaim,
        cpu_pressure,
        io_pressure,
        cgroup_v2,
        accelerator_provider_state,
        accelerators,
        notes,
    }
}

type NvmlReturn = i32;
type NvmlDevice = *mut c_void;
type NvmlInit = unsafe extern "C" fn() -> NvmlReturn;
type NvmlDeviceGetCount = unsafe extern "C" fn(*mut u32) -> NvmlReturn;
type NvmlDeviceGetHandleByIndex = unsafe extern "C" fn(u32, *mut NvmlDevice) -> NvmlReturn;
type NvmlDeviceGetText = unsafe extern "C" fn(NvmlDevice, *mut c_char, u32) -> NvmlReturn;
type NvmlDeviceGetMemoryInfo = unsafe extern "C" fn(NvmlDevice, *mut NvmlMemoryInfo) -> NvmlReturn;
type NvmlDeviceGetUtilizationRates =
    unsafe extern "C" fn(NvmlDevice, *mut NvmlUtilization) -> NvmlReturn;

#[repr(C)]
#[derive(Default)]
struct NvmlMemoryInfo {
    total: u64,
    free: u64,
    used: u64,
}

#[repr(C)]
#[derive(Default)]
struct NvmlUtilization {
    gpu: u32,
    memory: u32,
}

struct NvmlApi {
    _library: Library,
    device_count: NvmlDeviceGetCount,
    device_handle: NvmlDeviceGetHandleByIndex,
    device_uuid: NvmlDeviceGetText,
    device_name: NvmlDeviceGetText,
    memory_info: NvmlDeviceGetMemoryInfo,
    utilization: NvmlDeviceGetUtilizationRates,
}

static NVML_API: OnceLock<Result<NvmlApi, String>> = OnceLock::new();

impl NvmlApi {
    fn load() -> Result<Self, String> {
        // Keep the library loaded for the process lifetime: the function pointers
        // remain valid while the fast sampler performs repeated bounded reads.
        let library = unsafe { Library::new("libnvidia-ml.so.1") }
            .map_err(|error| format!("NVML library unavailable: {error}"))?;
        let init: NvmlInit = unsafe {
            *library
                .get(b"nvmlInit_v2\0")
                .map_err(|error| format!("NVML init API unavailable: {error}"))?
        };
        let device_count: NvmlDeviceGetCount = unsafe {
            *library
                .get(b"nvmlDeviceGetCount_v2\0")
                .map_err(|error| format!("NVML device-count API unavailable: {error}"))?
        };
        let device_handle: NvmlDeviceGetHandleByIndex = unsafe {
            *library
                .get(b"nvmlDeviceGetHandleByIndex_v2\0")
                .map_err(|error| format!("NVML device-handle API unavailable: {error}"))?
        };
        let device_uuid: NvmlDeviceGetText = unsafe {
            *library
                .get(b"nvmlDeviceGetUUID\0")
                .map_err(|error| format!("NVML UUID API unavailable: {error}"))?
        };
        let device_name: NvmlDeviceGetText = unsafe {
            *library
                .get(b"nvmlDeviceGetName\0")
                .map_err(|error| format!("NVML device-name API unavailable: {error}"))?
        };
        let memory_info: NvmlDeviceGetMemoryInfo = unsafe {
            *library
                .get(b"nvmlDeviceGetMemoryInfo\0")
                .map_err(|error| format!("NVML memory API unavailable: {error}"))?
        };
        let utilization: NvmlDeviceGetUtilizationRates = unsafe {
            *library
                .get(b"nvmlDeviceGetUtilizationRates\0")
                .map_err(|error| format!("NVML utilization API unavailable: {error}"))?
        };
        let result = unsafe { init() };
        if result != 0 {
            return Err(format!("NVML initialization failed with code {result}"));
        }
        Ok(Self {
            _library: library,
            device_count,
            device_handle,
            device_uuid,
            device_name,
            memory_info,
            utilization,
        })
    }
}

fn nvml_api() -> Result<&'static NvmlApi, String> {
    match NVML_API.get_or_init(NvmlApi::load) {
        Ok(api) => Ok(api),
        Err(error) => Err(error.clone()),
    }
}

fn nvml_text(getter: NvmlDeviceGetText, device: NvmlDevice) -> Result<String, NvmlReturn> {
    let mut buffer = [0 as c_char; 96];
    let result = unsafe { getter(device, buffer.as_mut_ptr(), buffer.len() as u32) };
    if result != 0 {
        return Err(result);
    }
    let value = unsafe { CStr::from_ptr(buffer.as_ptr()) };
    Ok(value.to_string_lossy().into_owned())
}

fn collect_nvidia_accelerators() -> (ProviderState, Vec<AcceleratorSnapshot>, Option<String>) {
    if !cfg!(target_os = "linux") {
        return (
            ProviderState::Unsupported,
            Vec::new(),
            Some("NVML fast GPU telemetry is not supported on this platform.".into()),
        );
    }
    let api = match nvml_api() {
        Ok(api) => api,
        Err(error) => {
            return (
                ProviderState::Unavailable,
                Vec::new(),
                Some(format!("NVML fast GPU telemetry unavailable: {error}")),
            );
        }
    };
    let mut count = 0_u32;
    let count_result = unsafe { (api.device_count)(&mut count) };
    if count_result != 0 {
        return (
            ProviderState::Unavailable,
            Vec::new(),
            Some(format!(
                "NVML device enumeration failed with code {count_result}; GPU capacity is unknown."
            )),
        );
    }
    let mut devices = Vec::with_capacity(count as usize);
    let mut partial = false;
    for index in 0..count {
        let mut handle = std::ptr::null_mut();
        let handle_result = unsafe { (api.device_handle)(index, &mut handle) };
        if handle_result != 0 || handle.is_null() {
            partial = true;
            continue;
        }
        let uuid = match nvml_text(api.device_uuid, handle) {
            Ok(value) if !value.is_empty() => value,
            _ => {
                partial = true;
                continue;
            }
        };
        let name =
            nvml_text(api.device_name, handle).unwrap_or_else(|_| "Unknown NVIDIA GPU".into());
        let mut memory = NvmlMemoryInfo::default();
        let memory_result = unsafe { (api.memory_info)(handle, &mut memory) };
        let (total_memory_bytes, used_memory_bytes, free_memory_bytes) = if memory_result == 0
            && memory.total > 0
            && memory.used <= memory.total
            && memory.free <= memory.total
        {
            (Some(memory.total), Some(memory.used), Some(memory.free))
        } else {
            partial = true;
            (None, None, None)
        };
        let mut utilization = NvmlUtilization::default();
        let utilization_result = unsafe { (api.utilization)(handle, &mut utilization) };
        let (gpu_utilization_percent, memory_utilization_percent) =
            if utilization_result == 0 && utilization.gpu <= 100 && utilization.memory <= 100 {
                (Some(utilization.gpu), Some(utilization.memory))
            } else {
                partial = true;
                (None, None)
            };
        devices.push(AcceleratorSnapshot {
            device_uuid: uuid,
            name,
            total_memory_bytes,
            used_memory_bytes,
            free_memory_bytes,
            gpu_utilization_percent,
            memory_utilization_percent,
        });
    }
    let state = if partial {
        ProviderState::Partial
    } else {
        ProviderState::Available
    };
    let note = (state != ProviderState::Available).then(|| {
        "NVML returned partial per-device telemetry; missing values remain unknown and must not increase GPU admission.".into()
    });
    (state, devices, note)
}

fn parse_proc_stat_cpu(contents: &str) -> Option<HostCpuSnapshot> {
    let line = contents.lines().find(|line| {
        let mut fields = line.split_whitespace();
        fields.next() == Some("cpu")
    })?;
    let counters = line
        .split_whitespace()
        .skip(1)
        .take(8)
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if counters.len() < 4 {
        return None;
    }
    let total_jiffies = counters
        .iter()
        .try_fold(0_u64, |sum, value| sum.checked_add(*value))?;
    let idle_jiffies = counters[3].checked_add(counters.get(4).copied().unwrap_or_default())?;
    let busy_jiffies = total_jiffies.checked_sub(idle_jiffies)?;
    (total_jiffies > 0).then_some(HostCpuSnapshot {
        online_cpus: None,
        total_jiffies,
        busy_jiffies,
    })
}

pub(crate) fn cpu_usage_percent(
    previous: HostCpuSnapshot,
    current: HostCpuSnapshot,
) -> Option<f64> {
    let total_delta = current.total_jiffies.checked_sub(previous.total_jiffies)?;
    let busy_delta = current.busy_jiffies.checked_sub(previous.busy_jiffies)?;
    if total_delta == 0 || busy_delta > total_delta {
        return None;
    }
    Some((busy_delta as f64 / total_delta as f64 * 100.0).clamp(0.0, 100.0))
}

fn now_epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or_default()
}

fn monotonic_ms() -> u64 {
    PROCESS_MONOTONIC_ORIGIN
        .get_or_init(Instant::now)
        .elapsed()
        .as_millis()
        .min(u64::MAX as u128) as u64
}

fn read_psi(path: &str) -> Option<PsiSnapshot> {
    let contents = fs::read_to_string(path).ok()?;
    parse_psi_document(&contents)
}

fn parse_psi_document(contents: &str) -> Option<PsiSnapshot> {
    let some = parse_psi_line(&contents, "some")?;
    let full = parse_psi_line(&contents, "full");
    Some(PsiSnapshot {
        avg10: some.avg10,
        avg60: some.avg60,
        avg300: some.avg300,
        total_us: some.total_us,
        full_avg10: full.and_then(|value| value.avg10),
        full_avg60: full.and_then(|value| value.avg60),
        full_avg300: full.and_then(|value| value.avg300),
        full_total_us: full.and_then(|value| value.total_us),
    })
}

fn parse_memory_reclaim(contents: &str) -> Option<MemoryReclaimSnapshot> {
    let mut values = std::collections::BTreeMap::new();
    for line in contents.lines() {
        let mut fields = line.split_whitespace();
        let Some(key) = fields.next() else {
            continue;
        };
        let Some(value) = fields.next().and_then(|value| value.parse::<u64>().ok()) else {
            continue;
        };
        values.insert(key, value);
    }
    Some(MemoryReclaimSnapshot {
        pgscan_direct_pages: *values.get("pgscan_direct")?,
        pgscan_kswapd_pages: *values.get("pgscan_kswapd")?,
        pswpin_pages: *values.get("pswpin")?,
        pswpout_pages: *values.get("pswpout")?,
    })
}

fn parse_meminfo(contents: &str) -> Option<HostMemorySnapshot> {
    let mut total = None;
    let mut available = None;
    let mut swap_total = None;
    let mut swap_free = None;
    for line in contents.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let Some(bytes) = parse_kib_value(value) else {
            continue;
        };
        match key.trim() {
            "MemTotal" => total = Some(bytes),
            "MemAvailable" => available = Some(bytes),
            "SwapTotal" => swap_total = Some(bytes),
            "SwapFree" => swap_free = Some(bytes),
            _ => {}
        }
    }
    let snapshot = HostMemorySnapshot {
        total_bytes: total?,
        available_bytes: available?,
        swap_total_bytes: swap_total?,
        swap_free_bytes: swap_free?,
    };
    (snapshot.total_bytes > 0
        && snapshot.available_bytes <= snapshot.total_bytes
        && snapshot.swap_free_bytes <= snapshot.swap_total_bytes)
        .then_some(snapshot)
}

fn parse_kib_value(value: &str) -> Option<u64> {
    let mut fields = value.split_whitespace();
    let amount = fields.next()?.parse::<u64>().ok()?;
    match fields.next() {
        Some("kB") | None => amount.checked_mul(1024),
        Some(_) => None,
    }
}

fn parse_psi_line(contents: &str, class: &str) -> Option<PsiSnapshot> {
    let line = contents
        .lines()
        .find(|line| line.split_whitespace().next() == Some(class))?;
    let mut avg10 = None;
    let mut avg60 = None;
    let mut avg300 = None;
    let mut total_us = None;
    for field in line.split_whitespace().skip(1) {
        let (key, value) = field.split_once('=')?;
        match key {
            "avg10" => avg10 = parse_psi_percent(value),
            "avg60" => avg60 = parse_psi_percent(value),
            "avg300" => avg300 = parse_psi_percent(value),
            "total" => total_us = value.parse::<u64>().ok(),
            _ => {}
        }
    }
    Some(PsiSnapshot {
        avg10: Some(avg10?),
        avg60,
        avg300,
        total_us,
        full_avg10: None,
        full_avg60: None,
        full_avg300: None,
        full_total_us: None,
    })
}

fn parse_psi_percent(value: &str) -> Option<f64> {
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite() && (0.0..=100.0).contains(value))
}

fn detect_cgroup_v2_snapshot() -> Option<CgroupV2Snapshot> {
    let cgroup_contents = fs::read_to_string("/proc/self/cgroup").ok()?;
    let mountinfo_contents = fs::read_to_string("/proc/self/mountinfo").ok()?;
    let cgroup_path = parse_unified_cgroup_path(&cgroup_contents)?;
    let (mount_root, mount_point) = parse_cgroup2_mount(&mountinfo_contents, &cgroup_path)?;
    let relative = Path::new(&cgroup_path)
        .strip_prefix(Path::new(&mount_root))
        .ok()?;
    let leaf = mount_point.join(relative);
    read_cgroup_v2_snapshot(&leaf, &mount_point)
}

fn parse_unified_cgroup_path(contents: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let mut fields = line.splitn(3, ':');
        let hierarchy = fields.next()?;
        let controllers = fields.next()?;
        let path = fields.next()?;
        (hierarchy == "0" && controllers.is_empty() && path.starts_with('/'))
            .then(|| path.to_string())
    })
}

fn parse_cgroup2_mount(contents: &str, cgroup_path: &str) -> Option<(String, PathBuf)> {
    let mut best_match: Option<(usize, String, PathBuf)> = None;
    for line in contents.lines() {
        let Some((before, after)) = line.split_once(" - ") else {
            continue;
        };
        let post = after.split_whitespace().collect::<Vec<_>>();
        if post.first().copied() != Some("cgroup2") {
            continue;
        }
        let pre = before.split_whitespace().collect::<Vec<_>>();
        if pre.len() < 5 || post.len() < 3 {
            continue;
        }
        let root = unescape_mount_field(pre[3]);
        if Path::new(cgroup_path)
            .strip_prefix(Path::new(&root))
            .is_ok()
        {
            let specificity = Path::new(&root).components().count();
            if best_match
                .as_ref()
                .is_none_or(|(current, _, _)| specificity > *current)
            {
                best_match = Some((
                    specificity,
                    root,
                    PathBuf::from(unescape_mount_field(pre[4])),
                ));
            }
        }
    }
    best_match.map(|(_, root, mount_point)| (root, mount_point))
}

fn unescape_mount_field(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\'
            && index + 3 < bytes.len()
            && bytes[index + 1..index + 4]
                .iter()
                .all(|byte| (b'0'..=b'7').contains(byte))
        {
            let octal = std::str::from_utf8(&bytes[index + 1..index + 4])
                .ok()
                .and_then(|digits| u8::from_str_radix(digits, 8).ok());
            if let Some(byte) = octal {
                decoded.push(byte);
                index += 4;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

// A cgroup controller exposes its resource files in a child only when the
// parent enables that controller in cgroup.subtree_control. The cgroup2 mount
// root is special: it is exempt from resource control and normally has no
// cpu.max/memory.max files. If the parent's delegation state cannot be read,
// treat a missing child file as unknown and fail closed.
fn cgroup_controller_file_is_expected(
    directory: &Path,
    mount_point: &Path,
    controller: &str,
) -> bool {
    if directory == mount_point {
        return false;
    }
    let Some(parent) = directory.parent() else {
        return true;
    };
    let Ok(enabled) = fs::read_to_string(parent.join("cgroup.subtree_control")) else {
        return true;
    };
    enabled
        .split_whitespace()
        .any(|entry| entry.trim_start_matches('+') == controller)
}

fn read_cgroup_controller_file(
    directory: &Path,
    mount_point: &Path,
    file_name: &str,
    controller: &str,
) -> std::io::Result<Option<String>> {
    match fs::read_to_string(directory.join(file_name)) {
        Ok(contents) => Ok(Some(contents)),
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && !cgroup_controller_file_is_expected(directory, mount_point, controller) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn nearest_cgroup_cpuset_count(leaf: &Path, mount_point: &Path) -> Result<Option<usize>, ()> {
    if !leaf.starts_with(mount_point) {
        return Err(());
    }
    let mut cursor = Some(leaf.to_path_buf());
    while let Some(directory) = cursor {
        match fs::read_to_string(directory.join("cpuset.cpus.effective")) {
            Ok(contents) => return parse_cpuset_count(&contents).map(Some).ok_or(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(()),
        }
        if directory == mount_point {
            break;
        }
        cursor = directory.parent().map(Path::to_path_buf);
    }
    Ok(None)
}

fn parse_process_allowed_cpu_count(contents: &str) -> Option<usize> {
    let allowed = contents
        .lines()
        .find_map(|line| line.strip_prefix("Cpus_allowed_list:"))?;
    parse_cpuset_count(allowed.trim())
}

fn process_allowed_cpu_count() -> Option<usize> {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|contents| parse_process_allowed_cpu_count(&contents))
}

fn read_cgroup_v2_snapshot(leaf: &Path, mount_point: &Path) -> Option<CgroupV2Snapshot> {
    if !leaf.starts_with(mount_point) {
        return None;
    }
    let memory_current_bytes = read_u64_file(&leaf.join("memory.current"));
    let cpu_usage_usec = read_keyed_u64_file(&leaf.join("cpu.stat"), "usage_usec");
    let mut effective_memory_max_bytes: Option<u64> = None;
    let mut effective_memory_headroom_bytes: Option<u64> = None;
    let mut memory_headroom_complete = true;
    let mut memory_limit_complete = true;
    let mut memory_limit_observed = false;
    let mut effective_cpu_quota_cores: Option<f64> = None;
    let mut cpu_quota_complete = true;
    let mut cpu_quota_observed = false;
    let mut cpu_quota_levels = Vec::new();
    let mut cursor = Some(leaf.to_path_buf());
    while let Some(directory) = cursor {
        match read_cgroup_controller_file(&directory, mount_point, "memory.max", "memory") {
            Ok(Some(contents)) => match parse_memory_limit(&contents) {
                Some(Some(limit)) => {
                    memory_limit_observed = true;
                    effective_memory_max_bytes = Some(
                        effective_memory_max_bytes.map_or(limit, |current| current.min(limit)),
                    );
                    match read_u64_file(&directory.join("memory.current")) {
                        Some(current) => {
                            let headroom = limit.saturating_sub(current);
                            effective_memory_headroom_bytes = Some(
                                effective_memory_headroom_bytes
                                    .map_or(headroom, |current| current.min(headroom)),
                            );
                        }
                        None => memory_headroom_complete = false,
                    }
                }
                Some(None) => {}
                None => {
                    memory_limit_complete = false;
                    memory_headroom_complete = false;
                }
            },
            Ok(None) => {}
            Err(_) => {
                memory_limit_complete = false;
                memory_headroom_complete = false;
            }
        }
        match read_cgroup_controller_file(&directory, mount_point, "cpu.max", "cpu") {
            Ok(Some(contents)) => match parse_cpu_limit(&contents) {
                Some(Some(quota)) => {
                    cpu_quota_observed = true;
                    effective_cpu_quota_cores =
                        Some(effective_cpu_quota_cores.map_or(quota, |current| current.min(quota)));
                    let usage_usec = read_keyed_u64_file(&directory.join("cpu.stat"), "usage_usec");
                    if usage_usec.is_none() {
                        cpu_quota_complete = false;
                    }
                    let relative_path = directory
                        .strip_prefix(mount_point)
                        .unwrap_or(Path::new("."))
                        .to_string_lossy()
                        .into_owned();
                    cpu_quota_levels.push(CgroupCpuQuotaLevel {
                        relative_path,
                        quota_cores: quota,
                        usage_usec,
                    });
                }
                Some(None) => {
                    // If the CPU controller is enabled for this leaf, its usage
                    // counter is needed for a trustworthy unlimited-quota budget.
                    if directory == leaf && cpu_usage_usec.is_none() {
                        cpu_quota_complete = false;
                    }
                }
                None => cpu_quota_complete = false,
            },
            Ok(None) => {}
            Err(_) => cpu_quota_complete = false,
        }
        if directory == mount_point {
            break;
        }
        cursor = directory.parent().map(Path::to_path_buf);
    }
    // cpuset.cpus.effective may be inherited. Read the nearest exposed
    // ancestor instead of assuming the leaf has the cpuset controller enabled.
    // /proc/self/status provides the task's effective scheduler affinity and can
    // only narrow the cgroup set further.
    let effective_cpuset_cpus = match nearest_cgroup_cpuset_count(leaf, mount_point) {
        Ok(Some(cgroup_count)) => Some(
            process_allowed_cpu_count().map_or(cgroup_count, |allowed| cgroup_count.min(allowed)),
        ),
        Ok(None) => process_allowed_cpu_count(),
        Err(()) => None,
    };
    let capability_state = if memory_limit_complete
        && memory_headroom_complete
        && cpu_quota_complete
        && effective_cpuset_cpus.is_some()
    {
        ProviderState::Available
    } else {
        ProviderState::Partial
    };
    let memory_limit_state = limit_state(memory_limit_complete, memory_limit_observed);
    let cpu_quota_state = limit_state(cpu_quota_complete, cpu_quota_observed);
    Some(CgroupV2Snapshot {
        memory_current_bytes,
        effective_memory_max_bytes,
        effective_memory_headroom_bytes: if memory_headroom_complete && memory_limit_observed {
            effective_memory_headroom_bytes
        } else {
            None
        },
        memory_limit_state,
        effective_cpu_quota_cores,
        cpu_quota_levels,
        cpu_quota_state,
        effective_cpuset_cpus,
        cpu_usage_usec,
        capability_state,
    })
}

fn limit_state(complete: bool, finite_limit_observed: bool) -> LimitState {
    match (complete, finite_limit_observed) {
        (true, true) => LimitState::Finite,
        (true, false) => LimitState::Unlimited,
        (false, true) => LimitState::Partial,
        (false, false) => LimitState::Unknown,
    }
}

fn read_u64_file(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

fn read_keyed_u64_file(path: &Path, key: &str) -> Option<u64> {
    fs::read_to_string(path).ok()?.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        let candidate = fields.next()?;
        let value = fields.next()?;
        (candidate == key).then(|| value.parse().ok()).flatten()
    })
}

fn parse_memory_max(contents: &str) -> Option<u64> {
    let value = contents.trim();
    if value == "max" {
        None
    } else {
        value.parse().ok()
    }
}

fn parse_memory_limit(contents: &str) -> Option<Option<u64>> {
    let value = contents.trim();
    if value == "max" {
        Some(None)
    } else {
        parse_memory_max(value).map(Some)
    }
}

fn parse_cpu_max(contents: &str) -> Option<f64> {
    let mut fields = contents.split_whitespace();
    let quota = fields.next()?;
    let period = fields.next()?.parse::<u64>().ok()?;
    if quota == "max" || period == 0 {
        return None;
    }
    let quota = quota.parse::<u64>().ok()?;
    Some(quota as f64 / period as f64)
}

fn parse_cpu_limit(contents: &str) -> Option<Option<f64>> {
    let mut fields = contents.split_whitespace();
    let quota = fields.next()?;
    let period = fields.next()?;
    if quota == "max" && period.parse::<u64>().ok()? > 0 {
        Some(None)
    } else {
        parse_cpu_max(contents).map(Some)
    }
}

fn parse_cpuset_count(contents: &str) -> Option<usize> {
    let mut count = 0usize;
    let trimmed = contents.trim();
    if trimmed.is_empty() {
        return None;
    }
    for part in trimmed.split(',') {
        let (start, end) = match part.split_once('-') {
            Some((start, end)) => (start.parse::<usize>().ok()?, end.parse::<usize>().ok()?),
            None => {
                let value = part.parse::<usize>().ok()?;
                (value, value)
            }
        };
        if end < start {
            return None;
        }
        count = count.checked_add(end - start + 1)?;
    }
    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_host_memory_without_substituting_missing_values_with_zero() {
        let parsed = parse_meminfo(
            "MemTotal: 16384000 kB\nMemAvailable: 8192000 kB\nSwapTotal: 2048000 kB\nSwapFree: 1024000 kB\n",
        )
        .expect("complete memory snapshot");
        assert_eq!(parsed.total_bytes, 16_777_216_000);
        assert_eq!(parsed.available_bytes, 8_388_608_000);
        assert!(parse_meminfo("MemTotal: 100 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n").is_none());
        assert!(parse_meminfo(
            "malformed line\nMemTotal: 100 kB\nMemAvailable: invalid\nSwapTotal: 0 kB\nSwapFree: 0 kB\n"
        )
        .is_none());
    }

    #[test]
    fn parses_host_cpu_counters_and_computes_usage_only_from_valid_deltas() {
        let previous =
            parse_proc_stat_cpu("cpu 100 20 30 400 10 5 5 0 999 999\ncpu0 10 2 3 40 1 0 0 0\n")
                .expect("aggregate CPU counters");
        let current =
            parse_proc_stat_cpu("cpu 120 20 40 420 10 5 5 0 1200 1200\ncpu0 12 2 4 42 1 0 0 0\n")
                .expect("second aggregate CPU counters");
        assert_eq!(previous.total_jiffies, 570);
        assert_eq!(previous.busy_jiffies, 160);
        assert_eq!(cpu_usage_percent(previous, current), Some(60.0));
        assert_eq!(cpu_usage_percent(current, previous), None);
        assert_eq!(cpu_usage_percent(previous, previous), None);
        assert!(parse_proc_stat_cpu("cpu invalid 1 2 3").is_none());
    }

    #[test]
    fn parses_vmstat_reclaim_and_swap_counters_without_filling_missing_values() {
        let parsed =
            parse_memory_reclaim("pgscan_kswapd 1200\npgscan_direct 4\npswpin 90\npswpout 120\n")
                .expect("complete vmstat memory pressure counters");
        assert_eq!(parsed.pgscan_direct_pages, 4);
        assert_eq!(parsed.pgscan_kswapd_pages, 1200);
        assert_eq!(parsed.pswpin_pages, 90);
        assert_eq!(parsed.pswpout_pages, 120);
        assert!(parse_memory_reclaim("pgscan_direct 0\npswpin 0\n").is_none());
        assert!(
            parse_memory_reclaim("pgscan_direct invalid\npgscan_kswapd 0\npswpin 0\npswpout 0\n")
                .is_none()
        );
    }

    #[test]
    fn parses_psi_some_line_and_rejects_invalid_required_fields() {
        let psi = parse_psi_document(
            "some avg10=0.25 avg60=0.10 avg300=0.02 total=12345\nfull avg10=0.01 avg60=0.01 avg300=0.01 total=4\n",
        )
        .expect("PSI document");
        assert_eq!(psi.avg10, Some(0.25));
        assert_eq!(psi.total_us, Some(12345));
        assert_eq!(psi.full_avg10, Some(0.01));
        assert_eq!(psi.full_total_us, Some(4));
        let without_full = parse_psi_document("some avg10=0.25 total=3\n").expect("some-only PSI");
        assert_eq!(without_full.full_avg10, None);
        assert!(parse_psi_document("some avg10=NaN total=3").is_none());
    }

    #[test]
    fn parses_cgroup_limits_and_unlimited_values() {
        assert_eq!(parse_memory_max("1048576\n"), Some(1_048_576));
        assert_eq!(parse_memory_max("max\n"), None);
        assert_eq!(parse_memory_limit("1048576\n"), Some(Some(1_048_576)));
        assert_eq!(parse_memory_limit("max\n"), Some(None));
        assert_eq!(parse_memory_limit("invalid\n"), None);
        assert_eq!(parse_cpu_max("150000 100000"), Some(1.5));
        assert_eq!(parse_cpu_max("max 100000"), None);
        assert_eq!(parse_cpu_max("100000 0"), None);
        assert_eq!(parse_cpu_limit("150000 100000"), Some(Some(1.5)));
        assert_eq!(parse_cpu_limit("max 100000"), Some(None));
        assert_eq!(parse_cpu_limit("150000 0"), None);
        assert_eq!(limit_state(true, true), LimitState::Finite);
        assert_eq!(limit_state(true, false), LimitState::Unlimited);
        assert_eq!(limit_state(false, true), LimitState::Partial);
        assert_eq!(limit_state(false, false), LimitState::Unknown);
    }

    #[test]
    fn parses_cpuset_ranges_without_assuming_contiguous_cpus() {
        assert_eq!(parse_cpuset_count("0-3,8,10-11\n"), Some(7));
        assert_eq!(parse_cpuset_count("\n"), None);
        assert_eq!(parse_cpuset_count("3-1"), None);
    }

    #[test]
    fn parses_process_affinity_from_proc_status() {
        assert_eq!(
            parse_process_allowed_cpu_count("Name:\tworker\nCpus_allowed_list:\t0-3,8,10-11\n"),
            Some(7)
        );
        assert_eq!(parse_process_allowed_cpu_count("Name:\tworker\n"), None);
        assert_eq!(
            parse_process_allowed_cpu_count("Cpus_allowed_list:\tinvalid\n"),
            None
        );
    }

    #[test]
    fn selects_cgroup_mount_whose_root_contains_the_process_path() {
        let mount = concat!(
            "29 23 0:26 /docker /sys/fs/cgroup/docker rw - cgroup2 cgroup rw\n",
            "30 23 0:26 / /sys/fs/cgroup rw - cgroup2 cgroup rw\n",
        );
        assert_eq!(
            parse_cgroup2_mount(mount, "/user.slice/user-1000.slice"),
            Some(("/".into(), PathBuf::from("/sys/fs/cgroup")))
        );
    }

    #[test]
    fn selects_most_specific_matching_cgroup_mount_and_skips_malformed_lines() {
        let mount = concat!(
            "malformed mountinfo line\n",
            "30 23 0:26 / /sys/fs/cgroup rw - cgroup2 cgroup rw\n",
            "31 23 0:26 /docker /sys/fs/cgroup/docker rw - cgroup2 cgroup rw\n",
        );
        assert_eq!(
            parse_cgroup2_mount(mount, "/docker/worker.slice"),
            Some(("/docker".into(), PathBuf::from("/sys/fs/cgroup/docker")))
        );
    }

    #[test]
    fn cuda_execution_provider_capability_is_reported_without_assuming_device_usability() {
        use ort::execution_providers::ExecutionProvider;
        let available = ort::ep::CUDA::default().is_available();
        eprintln!("ONNX Runtime CUDA execution provider availability: {available:?}");
        assert!(available.is_ok());
    }

    #[test]
    fn live_nvml_provider_reports_per_device_values_without_inventing_missing_capacity() {
        let (state, devices, note) = collect_nvidia_accelerators();
        eprintln!(
            "NVML live provider: state={state:?} devices={} note={note:?}",
            devices.len()
        );
        for device in &devices {
            eprintln!(
                "NVML device {} ({}) total={:?} used={:?} free={:?} gpu_util={:?}",
                device.name,
                device.device_uuid,
                device.total_memory_bytes,
                device.used_memory_bytes,
                device.free_memory_bytes,
                device.gpu_utilization_percent
            );
            assert!(!device.device_uuid.is_empty());
            if let (Some(total), Some(used), Some(free)) = (
                device.total_memory_bytes,
                device.used_memory_bytes,
                device.free_memory_bytes,
            ) {
                assert!(total > 0 && used <= total && free <= total);
            }
            assert!(
                device
                    .gpu_utilization_percent
                    .is_none_or(|value| value <= 100)
            );
        }
        assert!(
            state != ProviderState::Available || note.is_none(),
            "complete NVML telemetry must not carry a partial-provider note"
        );
    }

    #[test]
    fn live_snapshot_is_timestamped_and_does_not_assume_missing_signals_are_zero() {
        let snapshot = collect_resource_snapshot();
        let persisted = serde_json::to_value(&snapshot).expect("resource snapshot serialization");
        assert_eq!(persisted["schema_version"], 4);
        assert!(persisted["accelerators"].is_array());
        assert!(persisted["accelerator_provider_state"].is_string());
        assert!(snapshot.captured_at_epoch_ms > 0);
        assert!(snapshot.captured_at_monotonic_ms < u64::MAX);
        if cfg!(target_os = "linux") {
            assert_ne!(snapshot.provider_state, ProviderState::Unsupported);
        } else {
            assert_eq!(snapshot.provider_state, ProviderState::Unsupported);
        }
        if let Some(memory) = snapshot.host_memory {
            assert!(memory.total_bytes > 0);
            assert!(memory.available_bytes <= memory.total_bytes);
            assert!(memory.swap_free_bytes <= memory.swap_total_bytes);
        }
        if let Some(pressure) = snapshot.memory_pressure {
            assert!(
                pressure
                    .avg10
                    .is_some_and(|value| (0.0..=100.0).contains(&value))
            );
        }
    }

    #[test]
    fn cgroup_snapshot_uses_the_strictest_ancestor_limits() {
        let root = std::env::temp_dir().join(format!(
            "amai-resource-cgroup-fixture-{}-{}",
            std::process::id(),
            now_epoch_ms()
        ));
        let mount = root.join("cg");
        let parent = mount.join("user.slice");
        let leaf = parent.join("amai-maintenance.service");
        fs::create_dir_all(&leaf).expect("create synthetic cgroup tree");
        fs::write(mount.join("memory.max"), "max\n").expect("write mount memory cap");
        fs::write(mount.join("cpu.max"), "max 100000\n").expect("write mount cpu cap");
        fs::write(parent.join("memory.max"), "8589934592\n").expect("write parent memory cap");
        fs::write(parent.join("memory.current"), "7516192768\n")
            .expect("write parent current memory");
        fs::write(parent.join("cpu.max"), "200000 100000\n").expect("write parent cpu cap");
        fs::write(parent.join("cpu.stat"), "usage_usec 123456\n").expect("write parent cpu stats");
        fs::write(leaf.join("memory.current"), "2147483648\n").expect("write current memory");
        fs::write(leaf.join("memory.max"), "6442450944\n").expect("write leaf memory cap");
        fs::write(leaf.join("cpu.max"), "150000 100000\n").expect("write leaf cpu cap");
        fs::write(leaf.join("cpuset.cpus.effective"), "0-3\n").expect("write cpuset");
        fs::write(leaf.join("cpu.stat"), "usage_usec 456\nuser_usec 123\n")
            .expect("write cpu stats");

        let snapshot = read_cgroup_v2_snapshot(&leaf, &mount).expect("cgroup snapshot");
        assert_eq!(snapshot.memory_current_bytes, Some(2_147_483_648));
        assert_eq!(snapshot.effective_memory_max_bytes, Some(6_442_450_944));
        assert_eq!(
            snapshot.effective_memory_headroom_bytes,
            Some(1_073_741_824)
        );
        assert_eq!(snapshot.memory_limit_state, LimitState::Finite);
        assert_eq!(snapshot.effective_cpu_quota_cores, Some(1.5));
        assert_eq!(snapshot.cpu_quota_levels.len(), 2);
        assert_eq!(snapshot.cpu_quota_levels[0].quota_cores, 1.5);
        assert_eq!(snapshot.cpu_quota_levels[0].usage_usec, Some(456));
        assert_eq!(snapshot.cpu_quota_state, LimitState::Finite);
        assert_eq!(snapshot.effective_cpuset_cpus, Some(4));
        assert_eq!(snapshot.cpu_usage_usec, Some(456));
        assert_eq!(snapshot.capability_state, ProviderState::Available);

        fs::remove_file(parent.join("memory.max")).expect("remove ancestor memory cap");
        let incomplete = read_cgroup_v2_snapshot(&leaf, &mount).expect("partial snapshot");
        assert_eq!(incomplete.memory_limit_state, LimitState::Partial);
        assert_eq!(incomplete.effective_memory_headroom_bytes, None);
        assert_eq!(incomplete.capability_state, ProviderState::Partial);

        fs::remove_dir_all(root).expect("remove synthetic cgroup tree");
    }

    #[test]
    fn cgroup_snapshot_tolerates_root_control_files_absent_and_inherits_cpuset() {
        let root = std::env::temp_dir().join(format!(
            "amai-resource-cgroup-root-inherit-{}-{}",
            std::process::id(),
            now_epoch_ms()
        ));
        let mount = root.join("cg");
        let parent = mount.join("user.slice");
        let leaf = parent.join("amai-maintenance.service");
        fs::create_dir_all(&leaf).expect("create synthetic cgroup tree");
        fs::write(mount.join("cgroup.subtree_control"), "cpuset cpu memory\n")
            .expect("enable controllers below the cgroup root");
        fs::write(parent.join("cgroup.subtree_control"), "cpu memory\n")
            .expect("enable controllers below the parent");
        // The cgroup2 root intentionally has no cpu.max/memory.max files.
        fs::write(parent.join("cpu.max"), "max 100000\n").expect("write parent CPU limit");
        fs::write(parent.join("cpu.stat"), "usage_usec 1000\n").expect("write parent CPU usage");
        fs::write(parent.join("memory.max"), "max\n").expect("write parent memory limit");
        fs::write(parent.join("memory.current"), "8589934592\n")
            .expect("write parent memory usage");
        fs::write(parent.join("cpuset.cpus.effective"), "0-7\n")
            .expect("write inherited effective cpuset");
        fs::write(leaf.join("cpu.max"), "150000 100000\n").expect("write leaf CPU quota");
        fs::write(leaf.join("cpu.stat"), "usage_usec 3000\n").expect("write leaf CPU usage");
        fs::write(leaf.join("memory.max"), "6442450944\n").expect("write leaf memory quota");
        fs::write(leaf.join("memory.current"), "2147483648\n").expect("write leaf memory usage");

        let snapshot = read_cgroup_v2_snapshot(&leaf, &mount).expect("cgroup snapshot");
        let process_cpus = process_allowed_cpu_count().unwrap_or(8);
        assert_eq!(snapshot.memory_limit_state, LimitState::Finite);
        assert_eq!(snapshot.effective_memory_max_bytes, Some(6_442_450_944));
        assert_eq!(
            snapshot.effective_memory_headroom_bytes,
            Some(4_294_967_296)
        );
        assert_eq!(snapshot.cpu_quota_state, LimitState::Finite);
        assert_eq!(snapshot.effective_cpu_quota_cores, Some(1.5));
        assert_eq!(snapshot.cpu_quota_levels.len(), 1);
        assert_eq!(snapshot.effective_cpuset_cpus, Some(8.min(process_cpus)));
        assert_eq!(snapshot.capability_state, ProviderState::Available);

        fs::remove_dir_all(root).expect("remove synthetic cgroup tree");
    }

    #[test]
    fn cgroup_snapshot_treats_unexposed_child_controllers_as_unlimited() {
        let root = std::env::temp_dir().join(format!(
            "amai-resource-cgroup-unexposed-{}-{}",
            std::process::id(),
            now_epoch_ms()
        ));
        let mount = root.join("cg");
        let parent = mount.join("user.slice");
        let leaf = parent.join("amai-maintenance.service");
        fs::create_dir_all(&leaf).expect("create synthetic cgroup tree");
        fs::write(mount.join("cgroup.subtree_control"), "cpu memory cpuset\n")
            .expect("enable controllers below the cgroup root");
        fs::write(parent.join("cpu.max"), "max 100000\n")
            .expect("write parent unlimited CPU state");
        fs::write(parent.join("cpu.stat"), "usage_usec 1000\n").expect("write parent CPU usage");
        fs::write(parent.join("memory.max"), "max\n").expect("write parent unlimited memory state");
        fs::write(parent.join("memory.current"), "8589934592\n")
            .expect("write parent memory usage");
        fs::write(parent.join("cgroup.subtree_control"), "")
            .expect("leave child controllers unexposed");
        fs::write(parent.join("cpuset.cpus.effective"), "0-3\n")
            .expect("write inherited effective cpuset");
        // With no CPU/memory delegation from the parent, these leaf control
        // files and usage counters are legitimately absent.
        let snapshot = read_cgroup_v2_snapshot(&leaf, &mount).expect("cgroup snapshot");
        let process_cpus = process_allowed_cpu_count().unwrap_or(4);
        assert_eq!(snapshot.memory_limit_state, LimitState::Unlimited);
        assert_eq!(snapshot.effective_memory_max_bytes, None);
        assert_eq!(snapshot.effective_memory_headroom_bytes, None);
        assert_eq!(snapshot.cpu_quota_state, LimitState::Unlimited);
        assert_eq!(snapshot.effective_cpu_quota_cores, None);
        assert_eq!(snapshot.cpu_usage_usec, None);
        assert_eq!(snapshot.effective_cpuset_cpus, Some(4.min(process_cpus)));
        assert_eq!(snapshot.capability_state, ProviderState::Available);

        fs::remove_dir_all(root).expect("remove synthetic cgroup tree");
    }

    #[test]
    fn missing_expected_cgroup_controller_files_remain_partial() {
        let root = std::env::temp_dir().join(format!(
            "amai-resource-cgroup-missing-expected-{}-{}",
            std::process::id(),
            now_epoch_ms()
        ));
        let mount = root.join("cg");
        let parent = mount.join("user.slice");
        let leaf = parent.join("amai-maintenance.service");
        fs::create_dir_all(&leaf).expect("create synthetic cgroup tree");
        fs::write(mount.join("cgroup.subtree_control"), "cpu memory cpuset\n")
            .expect("enable controllers below the cgroup root");
        fs::write(parent.join("cgroup.subtree_control"), "cpu memory\n")
            .expect("enable controllers below the leaf");
        fs::write(parent.join("cpu.max"), "200000 100000\n")
            .expect("write finite parent CPU state");
        fs::write(parent.join("cpu.stat"), "usage_usec 1000\n").expect("write parent CPU usage");
        fs::write(parent.join("memory.max"), "8589934592\n")
            .expect("write finite parent memory state");
        fs::write(parent.join("memory.current"), "2147483648\n")
            .expect("write parent memory usage");
        fs::write(parent.join("cpuset.cpus.effective"), "0-3\n")
            .expect("write inherited effective cpuset");
        // The parent delegates both controllers, so absence at the leaf is
        // no longer equivalent to an unlimited child.
        let snapshot = read_cgroup_v2_snapshot(&leaf, &mount).expect("partial cgroup snapshot");
        assert_eq!(snapshot.memory_limit_state, LimitState::Partial);
        assert_eq!(snapshot.cpu_quota_state, LimitState::Partial);
        assert_eq!(snapshot.capability_state, ProviderState::Partial);

        fs::remove_dir_all(root).expect("remove synthetic cgroup tree");
    }

    #[test]
    fn parses_unified_cgroup_and_mountinfo_with_escaped_paths() {
        assert_eq!(
            parse_unified_cgroup_path("12:cpu:/legacy\n0::/user.slice/user-1000.slice\n"),
            Some("/user.slice/user-1000.slice".into())
        );
        let mount =
            "29 23 0:26 / /sys/fs/cgroup rw,nosuid,nodev,noexec,relatime - cgroup2 cgroup rw\n";
        assert_eq!(
            parse_cgroup2_mount(mount, "/"),
            Some(("/".into(), PathBuf::from("/sys/fs/cgroup")))
        );
        assert_eq!(
            unescape_mount_field("/sys/fs/cgroup\\040space"),
            "/sys/fs/cgroup space"
        );
    }
}
