use crate::resource_governor::{
    AcceleratorSnapshot, CgroupV2Snapshot, HostCpuSnapshot, HostMemorySnapshot, LimitState,
    ProviderState, ResourceSnapshot, cpu_usage_percent,
};
pub(crate) use crate::resource_governor_config::{ResourceGovernorConfig, ResourceGovernorMode};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct AcceleratorBudget {
    pub device_uuid: String,
    pub name: String,
    pub available_vram_budget_bytes: Option<u64>,
    pub admission_open: bool,
    pub execution_provider_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) enum InfrastructureProbeState {
    Healthy,
    Pressured,
    Unavailable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct InfrastructureProbe {
    pub state: InfrastructureProbeState,
    pub latency_ms: Option<f64>,
    pub reason: Option<String>,
    pub metrics: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct InfrastructureSnapshot {
    pub schema_version: u32,
    pub captured_at_epoch_ms: u64,
    pub consecutive_healthy_samples: u32,
    pub postgres: InfrastructureProbe,
    pub qdrant: InfrastructureProbe,
    pub nats: InfrastructureProbe,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub(crate) struct ResourceBudgetDecision {
    pub schema_version: u16,
    pub captured_at_epoch_ms: u64,
    #[serde(default)]
    pub resource_sample_captured_at_epoch_ms: u64,
    #[serde(default)]
    pub resource_sample_valid_until_epoch_ms: u64,
    pub valid_until_epoch_ms: u64,
    pub mode: ResourceGovernorMode,
    pub status: String,
    pub enforcement_state: String,
    pub sample_age_ms: Option<u64>,
    pub host_cpu_usage_percent: Option<f64>,
    pub cpu_budget_cores: Option<f64>,
    pub memory_budget_bytes: Option<u64>,
    pub heavy_task_admission_open: bool,
    pub io_admission_open: bool,
    pub io_budget_ratio: Option<f64>,
    pub infrastructure_admission_open: bool,
    pub infrastructure_pressure_state: String,
    pub cuda_execution_provider_available: bool,
    pub gpu_embedding_runtime_configured: bool,
    pub accelerators: Vec<AcceleratorBudget>,
    pub reasons: Vec<String>,
}

impl ResourceBudgetDecision {
    pub(crate) fn unavailable(now_epoch_ms: u64, reason: impl Into<String>) -> Self {
        Self {
            schema_version: 2,
            captured_at_epoch_ms: now_epoch_ms,
            resource_sample_captured_at_epoch_ms: 0,
            resource_sample_valid_until_epoch_ms: now_epoch_ms,
            valid_until_epoch_ms: now_epoch_ms,
            mode: ResourceGovernorMode::Adaptive,
            status: "degraded".into(),
            enforcement_state: "enforced".into(),
            sample_age_ms: None,
            host_cpu_usage_percent: None,
            cpu_budget_cores: None,
            memory_budget_bytes: None,
            heavy_task_admission_open: false,
            io_admission_open: false,
            io_budget_ratio: None,
            infrastructure_admission_open: false,
            infrastructure_pressure_state: "unavailable".into(),
            cuda_execution_provider_available: false,
            gpu_embedding_runtime_configured: false,
            accelerators: Vec::new(),
            reasons: vec![reason.into()],
        }
    }
}

static CUDA_EP_AVAILABLE: OnceLock<bool> = OnceLock::new();

fn cuda_execution_provider_available() -> bool {
    *CUDA_EP_AVAILABLE.get_or_init(|| {
        use ort::execution_providers::ExecutionProvider;
        ort::ep::CUDA::default().is_available().unwrap_or(false)
    })
}

fn apply_recovery_hysteresis(
    computed: f64,
    previous: Option<f64>,
    capacity: f64,
    increase_percent_per_sample: f64,
) -> f64 {
    let Some(previous) = previous else {
        return computed.max(0.0);
    };
    if computed <= previous {
        return computed.max(0.0);
    }
    let maximum_increase = capacity.max(0.0) * increase_percent_per_sample / 100.0;
    computed.min(previous + maximum_increase).max(0.0)
}

fn apply_recovery_hysteresis_u64(
    computed: u64,
    previous: Option<u64>,
    capacity: u64,
    increase_percent_per_sample: f64,
) -> u64 {
    let Some(previous) = previous else {
        return computed;
    };
    if computed <= previous {
        return computed;
    }
    let maximum_increase = (capacity as f64 * increase_percent_per_sample / 100.0).floor() as u64;
    computed.min(previous.saturating_add(maximum_increase))
}

fn psi_avg10(value: Option<crate::resource_governor::PsiSnapshot>) -> Option<f64> {
    value.and_then(|psi| psi.avg10)
}

fn cgroup_remaining_cores(
    previous: Option<&CgroupV2Snapshot>,
    current: Option<&CgroupV2Snapshot>,
    elapsed_ms: Option<u64>,
) -> Option<f64> {
    let current = current?;
    let previous = previous?;
    let elapsed_ms = elapsed_ms.filter(|elapsed| *elapsed > 0)?;
    match current.cpu_quota_state {
        LimitState::Finite => {
            let mut remaining = f64::INFINITY;
            if current.cpu_quota_levels.is_empty() {
                return None;
            }
            for level in &current.cpu_quota_levels {
                let prior = previous
                    .cpu_quota_levels
                    .iter()
                    .find(|prior| prior.relative_path == level.relative_path)?;
                let used_usec = level.usage_usec?.checked_sub(prior.usage_usec?)?;
                let used_cores = used_usec as f64 / (elapsed_ms as f64 * 1000.0);
                remaining = remaining.min((level.quota_cores - used_cores).max(0.0));
            }
            let cpuset = current.effective_cpuset_cpus? as f64;
            let leaf_used_cores = match (current.cpu_usage_usec, previous.cpu_usage_usec) {
                (Some(current), Some(previous)) => {
                    let used_usec = current.checked_sub(previous)?;
                    used_usec as f64 / (elapsed_ms as f64 * 1000.0)
                }
                // The CPU controller may legitimately not be delegated to this
                // leaf. A finite ancestor quota is already accounted for above;
                // host CPU pressure supplies the remaining live-load signal.
                (None, None) => 0.0,
                _ => return None,
            };
            remaining = remaining.min((cpuset - leaf_used_cores).max(0.0));
            remaining.is_finite().then_some(remaining)
        }
        LimitState::Unlimited => {
            let cpuset = current.effective_cpuset_cpus? as f64;
            match (current.cpu_usage_usec, previous.cpu_usage_usec) {
                (Some(current), Some(previous)) => {
                    let used_usec = current.checked_sub(previous)?;
                    let used_cores = used_usec as f64 / (elapsed_ms as f64 * 1000.0);
                    Some((cpuset - used_cores).max(0.0))
                }
                // No delegated CPU controller means there is no per-leaf
                // cpu.stat. Host CPU usage still bounds the available capacity.
                (None, None) => Some(cpuset),
                _ => None,
            }
        }
        LimitState::Partial | LimitState::Unknown => None,
    }
}

fn host_cpu_capacity(current: Option<HostCpuSnapshot>, usage_percent: Option<f64>) -> Option<f64> {
    let cpu_count = current?.online_cpus? as f64;
    let usage = usage_percent?;
    (usage.is_finite() && (0.0..=100.0).contains(&usage))
        .then_some(cpu_count * (1.0 - usage / 100.0))
}

fn host_memory_budget(
    memory: Option<HostMemorySnapshot>,
    reserve_percent: f64,
    absolute_headroom: u64,
) -> Option<u64> {
    let memory = memory?;
    let reserve = ((memory.total_bytes as f64 * reserve_percent / 100.0).ceil() as u64)
        .saturating_add(absolute_headroom);
    Some(memory.available_bytes.saturating_sub(reserve))
}

fn cgroup_memory_budget(
    host_budget: Option<u64>,
    cgroup: Option<&CgroupV2Snapshot>,
    reserve_percent: f64,
    absolute_headroom: u64,
) -> Option<u64> {
    let host_budget = host_budget?;
    let Some(cgroup) = cgroup else {
        return None;
    };
    match cgroup.memory_limit_state {
        LimitState::Unlimited => Some(host_budget),
        LimitState::Finite => {
            let limit = cgroup.effective_memory_max_bytes?;
            let headroom = cgroup.effective_memory_headroom_bytes?;
            let reserve = ((limit as f64 * reserve_percent / 100.0).ceil() as u64)
                .saturating_add(absolute_headroom);
            Some(host_budget.min(headroom.saturating_sub(reserve)))
        }
        LimitState::Partial | LimitState::Unknown => None,
    }
}

fn accelerator_budgets(
    snapshot: &ResourceSnapshot,
    config: &ResourceGovernorConfig,
    cuda_available: bool,
    gpu_runtime_configured: bool,
    previous: Option<&ResourceBudgetDecision>,
) -> Vec<AcceleratorBudget> {
    if snapshot.accelerator_provider_state != ProviderState::Available {
        return Vec::new();
    }
    snapshot
        .accelerators
        .iter()
        .map(|device: &AcceleratorSnapshot| {
            let raw_budget = device
                .total_memory_bytes
                .zip(device.free_memory_bytes)
                .map(|(total, free)| {
                    let reserve = ((total as f64 * config.reserve_percent / 100.0).ceil() as u64)
                        .saturating_add(config.minimum_vram_headroom_bytes);
                    free.saturating_sub(reserve)
                })
                .map(|budget| {
                    config
                        .manual_gpu_vram_bytes_cap
                        .map_or(budget, |cap| budget.min(cap))
                });
            let previous_budget = previous.and_then(|prior| {
                prior
                    .accelerators
                    .iter()
                    .find(|prior_device| prior_device.device_uuid == device.device_uuid)
                    .and_then(|prior_device| prior_device.available_vram_budget_bytes)
            });
            let budget = raw_budget.map(|computed| {
                apply_recovery_hysteresis_u64(
                    computed,
                    previous_budget,
                    device.total_memory_bytes.unwrap_or_default(),
                    config.recovery_increase_percent_per_sample,
                )
            });
            let gpu_pressure = device
                .gpu_utilization_percent
                .is_some_and(|value| value >= 95);
            let admission_open = budget.is_some_and(|value| value > 0)
                && cuda_available
                && gpu_runtime_configured
                && !gpu_pressure
                && !(config.mode == ResourceGovernorMode::Manual
                    && config.manual_gpu_vram_bytes_cap.is_none());
            AcceleratorBudget {
                device_uuid: device.device_uuid.clone(),
                name: device.name.clone(),
                available_vram_budget_bytes: budget,
                admission_open,
                execution_provider_available: cuda_available,
            }
        })
        .collect()
}

pub(crate) fn evaluate_resource_budget(
    current: &ResourceSnapshot,
    previous: Option<&ResourceSnapshot>,
    previous_decision: Option<&ResourceBudgetDecision>,
    config: &ResourceGovernorConfig,
    now_epoch_ms: u64,
) -> ResourceBudgetDecision {
    evaluate_resource_budget_with_infrastructure(
        current,
        previous,
        previous_decision,
        None,
        config,
        now_epoch_ms,
    )
}

pub(crate) fn evaluate_resource_budget_with_infrastructure(
    current: &ResourceSnapshot,
    previous: Option<&ResourceSnapshot>,
    previous_decision: Option<&ResourceBudgetDecision>,
    infrastructure: Option<&InfrastructureSnapshot>,
    config: &ResourceGovernorConfig,
    now_epoch_ms: u64,
) -> ResourceBudgetDecision {
    let sample_age_ms = now_epoch_ms.checked_sub(current.captured_at_epoch_ms);
    let mut reasons = Vec::new();
    let stale = sample_age_ms.is_none_or(|age| age > config.maximum_sample_age_ms);
    let infrastructure_age_ms =
        infrastructure.and_then(|snapshot| now_epoch_ms.checked_sub(snapshot.captured_at_epoch_ms));
    let infrastructure_fresh =
        infrastructure_age_ms.is_some_and(|age| age <= config.maximum_infrastructure_sample_age_ms);
    let infrastructure_states = infrastructure.map(|snapshot| {
        [
            snapshot.postgres.state.clone(),
            snapshot.qdrant.state.clone(),
            snapshot.nats.state.clone(),
        ]
    });
    let infrastructure_all_healthy = infrastructure_fresh
        && infrastructure_states.as_ref().is_some_and(|states| {
            states
                .iter()
                .all(|state| *state == InfrastructureProbeState::Healthy)
        });
    let infrastructure_admission_open = infrastructure_all_healthy
        && infrastructure.is_some_and(|snapshot| {
            snapshot.consecutive_healthy_samples >= config.infrastructure_recovery_healthy_samples
        });
    let infrastructure_pressure_state = if !infrastructure_fresh {
        "unavailable"
    } else if infrastructure_states.as_ref().is_some_and(|states| {
        states
            .iter()
            .any(|state| *state == InfrastructureProbeState::Pressured)
    }) {
        "pressured"
    } else if infrastructure_admission_open {
        "healthy"
    } else if infrastructure_all_healthy {
        "recovering"
    } else {
        "unavailable"
    };
    let cuda_available = cuda_execution_provider_available();
    // FastEmbed currently creates its ONNX session without registering CUDA EP.
    // Keep GPU admission closed even if the linked runtime later exposes the provider.
    let gpu_runtime_configured = false;
    if stale {
        return ResourceBudgetDecision {
            schema_version: 2,
            captured_at_epoch_ms: now_epoch_ms,
            resource_sample_captured_at_epoch_ms: 0,
            resource_sample_valid_until_epoch_ms: now_epoch_ms,
            valid_until_epoch_ms: now_epoch_ms,
            mode: config.mode,
            status: "stale_telemetry".into(),
            enforcement_state: if config.enforcement_enabled { "enforced" } else { "observe_only" }.into(),
            sample_age_ms,
            host_cpu_usage_percent: None,
            cpu_budget_cores: None,
            memory_budget_bytes: None,
            heavy_task_admission_open: false,
            io_admission_open: false,
            io_budget_ratio: None,
            infrastructure_admission_open: false,
            infrastructure_pressure_state: infrastructure_pressure_state.into(),
            cuda_execution_provider_available: cuda_available,
            gpu_embedding_runtime_configured: gpu_runtime_configured,
            accelerators: Vec::new(),
            reasons: vec![
                "Resource telemetry is stale or system clock moved backwards; all admission is closed.".into(),
            ],
        };
    }

    let cpu_usage = previous
        .and_then(|prior| prior.host_cpu)
        .zip(current.host_cpu)
        .and_then(|(prior, now)| cpu_usage_percent(prior, now));
    let elapsed_ms = previous
        .map(|prior| {
            current
                .captured_at_monotonic_ms
                .saturating_sub(prior.captured_at_monotonic_ms)
        })
        .filter(|elapsed| *elapsed > 0);
    let host_free_cores = host_cpu_capacity(current.host_cpu, cpu_usage);
    let cgroup_free_cores = cgroup_remaining_cores(
        previous.and_then(|prior| prior.cgroup_v2.as_ref()),
        current.cgroup_v2.as_ref(),
        elapsed_ms,
    );
    let mut cpu_budget = host_free_cores
        .zip(cgroup_free_cores)
        .map(|(host, cgroup)| host.min(cgroup) * (1.0 - config.reserve_percent / 100.0));
    if let Some(percent_cap) = config.manual_cpu_percent_cap {
        let host_capacity = current
            .host_cpu
            .and_then(|cpu| cpu.online_cpus)
            .unwrap_or_default() as f64;
        cpu_budget = cpu_budget.map(|budget| budget.min(host_capacity * percent_cap / 100.0));
    }
    if let Some(cap) = config.manual_cpu_cores_cap {
        cpu_budget = cpu_budget.map(|budget| budget.min(cap));
    }
    if config.mode == ResourceGovernorMode::Manual
        && config.manual_cpu_percent_cap.is_none()
        && config.manual_cpu_cores_cap.is_none()
    {
        cpu_budget = Some(0.0);
        reasons.push("Manual mode has no CPU cap configured; CPU admission is closed.".into());
    }
    if psi_avg10(current.cpu_pressure)
        .is_some_and(|value| value >= config.cpu_psi_some_throttle_percent)
    {
        cpu_budget = cpu_budget.map(|budget| budget * 0.5);
        reasons.push(
            "CPU PSI crossed the throttle threshold; computed CPU budget reduced by 50%.".into(),
        );
    }

    let host_ram_budget = host_memory_budget(
        current.host_memory.clone(),
        config.reserve_percent,
        config.minimum_ram_headroom_bytes,
    );
    let mut memory_budget = cgroup_memory_budget(
        host_ram_budget,
        current.cgroup_v2.as_ref(),
        config.reserve_percent,
        config.minimum_ram_headroom_bytes,
    );
    if let Some(cap) = config.manual_ram_bytes_cap {
        memory_budget = memory_budget.map(|budget| budget.min(cap));
    }
    let memory_psi_some = psi_avg10(current.memory_pressure);
    let memory_psi_full = current.memory_pressure.and_then(|psi| psi.full_avg10);
    let memory_pressure_critical = memory_psi_some
        .is_some_and(|value| value >= config.memory_psi_some_critical_percent)
        || memory_psi_full.is_some_and(|value| value >= config.memory_psi_full_critical_percent);
    if memory_pressure_critical {
        memory_budget = Some(0);
        reasons.push(format!(
            "Critical memory PSI (some={memory_psi_some:?}%, full={memory_psi_full:?}%); heavy-task admission is closed."
        ));
    }

    let reclaim_deltas = previous
        .and_then(|prior| prior.memory_reclaim)
        .zip(current.memory_reclaim)
        .and_then(|(prior, now)| {
            Some((
                now.pgscan_direct_pages
                    .checked_sub(prior.pgscan_direct_pages)?,
                now.pgscan_kswapd_pages
                    .checked_sub(prior.pgscan_kswapd_pages)?,
                now.pswpin_pages
                    .checked_sub(prior.pswpin_pages)?
                    .checked_add(now.pswpout_pages.checked_sub(prior.pswpout_pages)?)?,
            ))
        });
    let swap_growth_bytes = previous
        .and_then(|prior| prior.host_memory.as_ref())
        .zip(current.host_memory.as_ref())
        .map(|(prior, now)| prior.swap_free_bytes.saturating_sub(now.swap_free_bytes));
    let reclaim_unknown = reclaim_deltas.is_none() || swap_growth_bytes.is_none();
    let reclaim_critical = reclaim_deltas.is_some_and(|(direct, kswapd, swap_io)| {
        direct >= config.direct_reclaim_pages_critical_per_sample
            || kswapd >= config.kswapd_reclaim_pages_critical_per_sample
            || swap_io >= config.swap_io_pages_critical_per_sample
    }) || swap_growth_bytes
        .is_some_and(|growth| growth >= config.swap_growth_critical_bytes_per_sample);
    if reclaim_unknown {
        memory_budget = None;
        reasons.push("Memory reclaim/swap deltas are unavailable or counters reset; memory admission is fail-closed.".into());
    } else if reclaim_critical {
        memory_budget = Some(0);
        reasons.push(format!(
            "Direct/background reclaim or swap growth crossed a fast pressure threshold (deltas={reclaim_deltas:?}, swap_growth_bytes={swap_growth_bytes:?}); memory admission is closed."
        ));
    }

    let host_memory_below_reserve = current.host_memory.as_ref().is_some_and(|memory| {
        let reserve = ((memory.total_bytes as f64 * config.reserve_percent / 100.0).ceil() as u64)
            .saturating_add(config.minimum_ram_headroom_bytes);
        memory.available_bytes <= reserve
    });
    if host_memory_below_reserve {
        memory_budget = Some(0);
        reasons.push("Host MemAvailable is at or below the configured RAM reserve.".into());
    }

    let io_pressure = psi_avg10(current.io_pressure);
    let io_pressure_critical =
        io_pressure.is_some_and(|value| value >= config.io_psi_some_throttle_percent);
    let io_admission_open = io_pressure.is_some() && !io_pressure_critical;
    let io_budget_ratio = io_pressure
        .map(|pressure| (1.0 - pressure / config.io_psi_some_throttle_percent).clamp(0.0, 1.0));
    if memory_psi_some.is_none() {
        memory_budget = None;
        reasons.push("Memory PSI is unavailable; memory admission is closed rather than assuming no pressure.".into());
    }
    if io_pressure_critical {
        reasons
            .push("I/O PSI crossed the throttle threshold; I/O-heavy admission is closed.".into());
    }

    let accelerators = accelerator_budgets(
        current,
        config,
        cuda_available,
        gpu_runtime_configured,
        previous_decision,
    );
    if !cuda_available && !current.accelerators.is_empty() {
        reasons.push("NVML detects GPU hardware, but the linked ONNX Runtime has no available CUDA Execution Provider; GPU inference admission is closed.".into());
    } else if cuda_available && !gpu_runtime_configured {
        reasons.push("CUDA Execution Provider is available, but FastEmbed session registration is not implemented; GPU inference admission remains closed.".into());
    }
    if current.accelerator_provider_state != ProviderState::Available {
        reasons.push(
            "Per-device GPU telemetry is partial or unavailable; no GPU capacity is inferred."
                .into(),
        );
    }

    if !infrastructure_fresh {
        reasons.push("Infrastructure pressure snapshot is missing or stale; heavy-task admission remains closed.".into());
    } else if let Some(snapshot) = infrastructure {
        for (name, probe) in [
            ("PostgreSQL", &snapshot.postgres),
            ("Qdrant", &snapshot.qdrant),
            ("NATS", &snapshot.nats),
        ] {
            match probe.state {
                InfrastructureProbeState::Healthy => {}
                InfrastructureProbeState::Pressured => reasons.push(format!(
                    "{name} reports resource pressure: {}",
                    probe
                        .reason
                        .as_deref()
                        .unwrap_or("configured pressure threshold crossed")
                )),
                InfrastructureProbeState::Unavailable => reasons.push(format!(
                    "{name} pressure probe unavailable: {}",
                    probe.reason.as_deref().unwrap_or("no valid sample")
                )),
            }
        }
    }
    if infrastructure_all_healthy && !infrastructure_admission_open {
        let healthy_samples = infrastructure
            .map(|snapshot| snapshot.consecutive_healthy_samples)
            .unwrap_or_default();
        reasons.push(format!(
            "Infrastructure probes are healthy for {healthy_samples}/{} consecutive samples; admission remains closed until recovery hysteresis completes.",
            config.infrastructure_recovery_healthy_samples
        ));
    }
    let mut heavy_task_admission_open = !memory_pressure_critical
        && !host_memory_below_reserve
        && io_admission_open
        && infrastructure_admission_open
        && psi_avg10(current.cpu_pressure).is_some()
        && cpu_budget.is_some_and(|budget| budget > 0.0)
        && memory_budget.is_some_and(|budget| budget > 0);
    if cpu_budget.is_none() {
        reasons.push(
            "CPU budget is unknown until valid host and cgroup counter deltas are available."
                .into(),
        );
    }
    if memory_budget.is_none() {
        reasons.push(
            "RAM budget is unknown because host or effective cgroup headroom is unavailable."
                .into(),
        );
    }

    if let Some(previous) = previous_decision {
        let cpu_capacity = current
            .host_cpu
            .and_then(|cpu| cpu.online_cpus)
            .unwrap_or_default() as f64;
        cpu_budget = cpu_budget.map(|computed| {
            apply_recovery_hysteresis(
                computed,
                previous.cpu_budget_cores,
                cpu_capacity,
                config.recovery_increase_percent_per_sample,
            )
        });
        let memory_capacity = current
            .host_memory
            .as_ref()
            .map(|memory| memory.total_bytes)
            .unwrap_or_default();
        memory_budget = memory_budget.map(|computed| {
            apply_recovery_hysteresis_u64(
                computed,
                previous.memory_budget_bytes,
                memory_capacity,
                config.recovery_increase_percent_per_sample,
            )
        });
        heavy_task_admission_open = heavy_task_admission_open
            && cpu_budget.is_some_and(|budget| budget > 0.0)
            && memory_budget.is_some_and(|budget| budget > 0);
    }

    if reasons.is_empty() {
        reasons.push(
            "Telemetry is fresh; no configured critical pressure threshold is crossed.".into(),
        );
    }

    let resource_valid_until = current
        .captured_at_epoch_ms
        .saturating_add(config.maximum_sample_age_ms);
    let infrastructure_valid_until = infrastructure
        .map(|snapshot| {
            snapshot
                .captured_at_epoch_ms
                .saturating_add(config.maximum_infrastructure_sample_age_ms)
        })
        .unwrap_or(now_epoch_ms);
    ResourceBudgetDecision {
        schema_version: 2,
        captured_at_epoch_ms: now_epoch_ms,
        resource_sample_captured_at_epoch_ms: current.captured_at_epoch_ms,
        resource_sample_valid_until_epoch_ms: resource_valid_until,
        valid_until_epoch_ms: resource_valid_until.min(infrastructure_valid_until),
        mode: config.mode,
        status: if heavy_task_admission_open {
            "computed"
        } else {
            "throttled"
        }
        .into(),
        enforcement_state: if config.enforcement_enabled {
            "enforced"
        } else {
            "observe_only"
        }
        .into(),
        sample_age_ms,
        host_cpu_usage_percent: cpu_usage,
        cpu_budget_cores: cpu_budget,
        memory_budget_bytes: memory_budget,
        heavy_task_admission_open,
        io_admission_open,
        io_budget_ratio,
        infrastructure_admission_open,
        infrastructure_pressure_state: infrastructure_pressure_state.into(),
        cuda_execution_provider_available: cuda_available,
        gpu_embedding_runtime_configured: gpu_runtime_configured,
        accelerators,
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource_governor::{
        AcceleratorSnapshot, HostCpuSnapshot, HostMemorySnapshot, PsiSnapshot,
    };

    fn config() -> ResourceGovernorConfig {
        ResourceGovernorConfig {
            mode: ResourceGovernorMode::Adaptive,
            enforcement_enabled: false,
            reserve_percent: 10.0,
            minimum_ram_headroom_bytes: 0,
            minimum_vram_headroom_bytes: 0,
            maximum_sample_age_ms: 2500,
            maximum_infrastructure_sample_age_ms: 2500,
            infrastructure_probe_timeout_ms: 1000,
            postgres_connection_pressure_ratio: 0.85,
            postgres_lock_wait_pressure_count: 1,
            qdrant_update_queue_pressure: 1,
            nats_slow_consumers_pressure: 1,
            infrastructure_recovery_healthy_samples: 3,
            memory_psi_some_critical_percent: 5.0,
            memory_psi_full_critical_percent: 1.0,
            cpu_psi_some_throttle_percent: 10.0,
            io_psi_some_throttle_percent: 10.0,
            direct_reclaim_pages_critical_per_sample: 1,
            kswapd_reclaim_pages_critical_per_sample: 65_536,
            swap_io_pages_critical_per_sample: 16_384,
            swap_growth_critical_bytes_per_sample: 67_108_864,
            recovery_increase_percent_per_sample: 2.0,
            manual_cpu_percent_cap: None,
            manual_cpu_cores_cap: None,
            manual_ram_bytes_cap: None,
            manual_gpu_vram_bytes_cap: None,
        }
    }

    fn snapshot(epoch: u64, mono: u64, busy: u64, cpu_usage: u64) -> ResourceSnapshot {
        ResourceSnapshot {
            schema_version: 4,
            provider_id: "test",
            captured_at_epoch_ms: epoch,
            captured_at_monotonic_ms: mono,
            provider_state: ProviderState::Available,
            host_cpu: Some(HostCpuSnapshot {
                online_cpus: Some(8),
                total_jiffies: busy * 10,
                busy_jiffies: busy,
            }),
            host_memory: Some(HostMemorySnapshot {
                total_bytes: 32 * 1024 * 1024 * 1024,
                available_bytes: 16 * 1024 * 1024 * 1024,
                swap_total_bytes: 8 * 1024 * 1024 * 1024,
                swap_free_bytes: 8 * 1024 * 1024 * 1024,
            }),
            memory_reclaim: Some(crate::resource_governor::MemoryReclaimSnapshot {
                pgscan_direct_pages: 0,
                pgscan_kswapd_pages: 0,
                pswpin_pages: 0,
                pswpout_pages: 0,
            }),
            memory_pressure: Some(PsiSnapshot {
                avg10: Some(0.0),
                avg60: Some(0.0),
                avg300: Some(0.0),
                total_us: Some(0),
                full_avg10: Some(0.0),
                full_avg60: Some(0.0),
                full_avg300: Some(0.0),
                full_total_us: Some(0),
            }),
            cpu_pressure: Some(PsiSnapshot {
                avg10: Some(0.0),
                avg60: Some(0.0),
                avg300: Some(0.0),
                total_us: Some(0),
                full_avg10: None,
                full_avg60: None,
                full_avg300: None,
                full_total_us: None,
            }),
            io_pressure: Some(PsiSnapshot {
                avg10: Some(0.0),
                avg60: Some(0.0),
                avg300: Some(0.0),
                total_us: Some(0),
                full_avg10: None,
                full_avg60: None,
                full_avg300: None,
                full_total_us: None,
            }),
            cgroup_v2: Some(CgroupV2Snapshot {
                memory_current_bytes: Some(1024 * 1024 * 1024),
                effective_memory_max_bytes: Some(8 * 1024 * 1024 * 1024),
                effective_memory_headroom_bytes: Some(7 * 1024 * 1024 * 1024),
                memory_limit_state: LimitState::Finite,
                effective_cpu_quota_cores: Some(4.0),
                cpu_quota_levels: vec![crate::resource_governor::CgroupCpuQuotaLevel {
                    relative_path: "service".into(),
                    quota_cores: 4.0,
                    usage_usec: Some(cpu_usage),
                }],
                cpu_quota_state: LimitState::Finite,
                effective_cpuset_cpus: Some(8),
                cpu_usage_usec: Some(cpu_usage),
                capability_state: ProviderState::Available,
            }),
            accelerator_provider_state: ProviderState::Available,
            accelerators: vec![AcceleratorSnapshot {
                device_uuid: "GPU-1".into(),
                name: "GPU test".into(),
                total_memory_bytes: Some(16 * 1024 * 1024 * 1024),
                used_memory_bytes: Some(4 * 1024 * 1024 * 1024),
                free_memory_bytes: Some(12 * 1024 * 1024 * 1024),
                gpu_utilization_percent: Some(20),
                memory_utilization_percent: Some(25),
            }],
            notes: Vec::new(),
        }
    }

    #[test]
    fn config_loader_accepts_the_canonical_profile_and_rejects_unsafe_values() {
        let text = include_str!("../config/resource_governor.toml");
        let parsed: ResourceGovernorConfig = toml::from_str(text).expect("canonical policy TOML");
        parsed.validate().expect("canonical policy values");
        let mut invalid = parsed;
        invalid.reserve_percent = 90.0;
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn stale_or_clock_reversed_telemetry_closes_every_admission() {
        let current = snapshot(10_000, 10_000, 200, 1_000_000);
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 20_000);
        assert_eq!(decision.status, "stale_telemetry");
        assert!(!decision.heavy_task_admission_open);
        assert!(!decision.io_admission_open);
        assert!(decision.cpu_budget_cores.is_none());
        let reversed = evaluate_resource_budget(&current, Some(&previous), None, &config(), 9_000);
        assert_eq!(reversed.status, "stale_telemetry");
    }

    #[test]
    fn computes_cpu_and_memory_budget_from_host_and_strict_cgroup_limits() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let current = snapshot(10_000, 10_000, 200, 1_500_000);
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(decision.host_cpu_usage_percent, Some(10.0));
        assert_eq!(decision.cpu_budget_cores, Some(2.7));
        assert_eq!(decision.memory_budget_bytes, Some(4_509_715_660));
        assert!(!decision.infrastructure_admission_open);
        assert!(!decision.heavy_task_admission_open);
        assert!(
            decision.accelerators[0]
                .available_vram_budget_bytes
                .unwrap()
                > 0
        );
        assert!(!decision.accelerators[0].admission_open);
        assert!(!decision.gpu_embedding_runtime_configured);
        assert_eq!(decision.enforcement_state, "observe_only");
    }

    #[test]
    fn unlimited_cgroup_without_leaf_cpu_controller_uses_inherited_cpuset() {
        let mut previous = snapshot(9_000, 9_000, 100, 500_000);
        let mut current = snapshot(10_000, 10_000, 200, 1_500_000);
        for sample in [&mut previous, &mut current] {
            let cgroup = sample.cgroup_v2.as_mut().unwrap();
            cgroup.cpu_quota_state = LimitState::Unlimited;
            cgroup.effective_cpu_quota_cores = None;
            cgroup.cpu_quota_levels.clear();
            cgroup.effective_cpuset_cpus = Some(4);
            cgroup.cpu_usage_usec = None;
        }

        assert_eq!(
            cgroup_remaining_cores(
                previous.cgroup_v2.as_ref(),
                current.cgroup_v2.as_ref(),
                Some(1_000),
            ),
            Some(4.0)
        );
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(decision.cpu_budget_cores, Some(3.6));
        assert!(decision.memory_budget_bytes.unwrap() > 0);
        assert!(!decision.heavy_task_admission_open);
    }

    #[test]
    fn shared_ancestor_cpu_quota_usage_is_subtracted_not_just_leaf_usage() {
        let mut previous = snapshot(9_000, 9_000, 100, 500_000);
        let mut current = snapshot(10_000, 10_000, 200, 1_500_000);
        previous.cgroup_v2.as_mut().unwrap().cpu_quota_levels.push(
            crate::resource_governor::CgroupCpuQuotaLevel {
                relative_path: "user.slice".into(),
                quota_cores: 2.0,
                usage_usec: Some(1_500_000),
            },
        );
        current.cgroup_v2.as_mut().unwrap().cpu_quota_levels.push(
            crate::resource_governor::CgroupCpuQuotaLevel {
                relative_path: "user.slice".into(),
                quota_cores: 2.0,
                usage_usec: Some(2_500_000),
            },
        );
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(decision.cpu_budget_cores, Some(0.9));
    }

    #[test]
    fn direct_reclaim_and_swap_growth_close_memory_admission_immediately() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let mut current = snapshot(10_000, 10_000, 200, 1_500_000);
        current.memory_reclaim.as_mut().unwrap().pgscan_direct_pages = 10;
        let direct_reclaim =
            evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(direct_reclaim.memory_budget_bytes, Some(0));
        assert!(
            direct_reclaim
                .reasons
                .iter()
                .any(|reason| reason.contains("reclaim or swap growth"))
        );

        let mut swap_growth = snapshot(10_000, 10_000, 200, 1_500_000);
        swap_growth.host_memory.as_mut().unwrap().swap_free_bytes -= 128 * 1024 * 1024;
        let swap_decision =
            evaluate_resource_budget(&swap_growth, Some(&previous), None, &config(), 10_000);
        assert_eq!(swap_decision.memory_budget_bytes, Some(0));
    }

    #[test]
    fn missing_reclaim_counters_fail_closed() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let mut current = snapshot(10_000, 10_000, 200, 1_500_000);
        current.memory_reclaim = None;
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(decision.memory_budget_bytes, None);
        assert!(!decision.heavy_task_admission_open);
    }

    #[test]
    fn memory_pressure_closes_heavy_admission_immediately() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let mut current = snapshot(10_000, 10_000, 200, 1_500_000);
        current.memory_pressure.as_mut().unwrap().full_avg10 = Some(2.0);
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(decision.memory_budget_bytes, Some(0));
        assert!(!decision.heavy_task_admission_open);
        assert!(
            decision
                .reasons
                .iter()
                .any(|reason| reason.contains("Critical memory PSI"))
        );
    }

    #[test]
    fn cpu_pressure_reduces_budget_and_io_pressure_closes_io_admission() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let mut current = snapshot(10_000, 10_000, 200, 1_500_000);
        current.cpu_pressure.as_mut().unwrap().avg10 = Some(12.0);
        current.io_pressure.as_mut().unwrap().avg10 = Some(12.0);
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(decision.cpu_budget_cores, Some(1.35));
        assert!(!decision.io_admission_open);
        assert_eq!(decision.io_budget_ratio, Some(0.0));

        let mut moderate_io = snapshot(10_000, 10_000, 200, 1_500_000);
        moderate_io.io_pressure.as_mut().unwrap().avg10 = Some(5.0);
        let moderate_decision =
            evaluate_resource_budget(&moderate_io, Some(&previous), None, &config(), 10_000);
        assert_eq!(moderate_decision.io_budget_ratio, Some(0.5));
        assert!(!decision.heavy_task_admission_open);
    }

    #[test]
    fn manual_caps_are_upper_bounds_and_missing_manual_caps_fail_closed() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let current = snapshot(10_000, 10_000, 200, 1_500_000);
        let mut cfg = config();
        cfg.manual_cpu_percent_cap = Some(20.0);
        cfg.manual_cpu_cores_cap = Some(1.0);
        cfg.manual_ram_bytes_cap = Some(512 * 1024 * 1024);
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &cfg, 10_000);
        assert_eq!(decision.cpu_budget_cores, Some(1.0));
        assert_eq!(decision.memory_budget_bytes, Some(512 * 1024 * 1024));
        cfg.manual_cpu_cores_cap = None;
        let percent_only = evaluate_resource_budget(&current, Some(&previous), None, &cfg, 10_000);
        assert_eq!(percent_only.cpu_budget_cores, Some(1.6));
        cfg.mode = ResourceGovernorMode::Manual;
        cfg.manual_cpu_percent_cap = None;
        cfg.manual_cpu_cores_cap = None;
        cfg.manual_ram_bytes_cap = None;
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &cfg, 10_000);
        assert_eq!(decision.cpu_budget_cores, Some(0.0));
        assert!(decision.memory_budget_bytes.unwrap() > 0);
        assert!(!decision.heavy_task_admission_open);
    }

    #[test]
    fn budget_drops_immediately_but_recovers_at_a_bounded_rate() {
        let prior = ResourceBudgetDecision {
            schema_version: 2,
            captured_at_epoch_ms: 9_000,
            resource_sample_captured_at_epoch_ms: 9_000,
            resource_sample_valid_until_epoch_ms: 11_500,
            valid_until_epoch_ms: 11_500,
            mode: ResourceGovernorMode::Adaptive,
            status: "computed".into(),
            enforcement_state: "observe_only".into(),
            sample_age_ms: Some(0),
            host_cpu_usage_percent: Some(20.0),
            cpu_budget_cores: Some(1.0),
            memory_budget_bytes: Some(1024),
            heavy_task_admission_open: true,
            io_admission_open: true,
            io_budget_ratio: Some(1.0),
            infrastructure_admission_open: false,
            infrastructure_pressure_state: "unavailable".into(),
            cuda_execution_provider_available: false,
            gpu_embedding_runtime_configured: false,
            accelerators: Vec::new(),
            reasons: Vec::new(),
        };
        assert_eq!(apply_recovery_hysteresis(0.5, Some(1.0), 8.0, 2.0), 0.5);
        assert_eq!(apply_recovery_hysteresis(4.0, Some(1.0), 8.0, 2.0), 1.16);
        assert_eq!(
            apply_recovery_hysteresis_u64(200, Some(100), 1000, 2.0),
            120
        );
        assert_eq!(prior.enforcement_state, "observe_only");
    }

    #[test]
    fn legacy_budget_decision_without_resource_sample_timestamps_deserializes_fail_closed() {
        let mut value = serde_json::to_value(ResourceBudgetDecision::unavailable(
            10_000,
            "legacy fixture",
        ))
        .expect("serialize current decision");
        let object = value.as_object_mut().expect("decision JSON object");
        object.remove("resource_sample_captured_at_epoch_ms");
        object.remove("resource_sample_valid_until_epoch_ms");

        let restored: ResourceBudgetDecision =
            serde_json::from_value(value).expect("legacy decision remains readable");
        assert_eq!(restored.resource_sample_captured_at_epoch_ms, 0);
        assert_eq!(restored.resource_sample_valid_until_epoch_ms, 0);
    }

    fn healthy_infrastructure(epoch: u64) -> InfrastructureSnapshot {
        let healthy_probe = || InfrastructureProbe {
            state: InfrastructureProbeState::Healthy,
            latency_ms: Some(1.0),
            reason: None,
            metrics: BTreeMap::new(),
        };
        InfrastructureSnapshot {
            schema_version: 1,
            captured_at_epoch_ms: epoch,
            consecutive_healthy_samples: 3,
            postgres: healthy_probe(),
            qdrant: healthy_probe(),
            nats: healthy_probe(),
        }
    }

    #[test]
    fn infrastructure_probes_are_required_for_heavy_task_admission() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let current = snapshot(10_000, 10_000, 200, 1_500_000);
        let infra = healthy_infrastructure(10_000);
        let decision = evaluate_resource_budget_with_infrastructure(
            &current,
            Some(&previous),
            None,
            Some(&infra),
            &config(),
            10_000,
        );
        assert!(decision.infrastructure_admission_open);
        assert_eq!(decision.infrastructure_pressure_state, "healthy");
        assert!(decision.heavy_task_admission_open);

        let mut recovering = healthy_infrastructure(10_000);
        recovering.consecutive_healthy_samples = 2;
        let decision = evaluate_resource_budget_with_infrastructure(
            &current,
            Some(&previous),
            None,
            Some(&recovering),
            &config(),
            10_000,
        );
        assert!(!decision.infrastructure_admission_open);
        assert_eq!(decision.infrastructure_pressure_state, "recovering");
        assert!(!decision.heavy_task_admission_open);
    }

    #[test]
    fn infrastructure_pressure_or_stale_probe_closes_heavy_admission() {
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let current = snapshot(10_000, 10_000, 200, 1_500_000);
        let mut pressured = healthy_infrastructure(10_000);
        pressured.qdrant.state = InfrastructureProbeState::Pressured;
        pressured.qdrant.reason = Some("update queue is above its configured threshold".into());
        let decision = evaluate_resource_budget_with_infrastructure(
            &current,
            Some(&previous),
            None,
            Some(&pressured),
            &config(),
            10_000,
        );
        assert!(!decision.infrastructure_admission_open);
        assert_eq!(decision.infrastructure_pressure_state, "pressured");
        assert!(!decision.heavy_task_admission_open);
        assert!(
            decision
                .reasons
                .iter()
                .any(|reason| reason.contains("Qdrant reports resource pressure"))
        );

        let stale = healthy_infrastructure(7_000);
        let decision = evaluate_resource_budget_with_infrastructure(
            &current,
            Some(&previous),
            None,
            Some(&stale),
            &config(),
            10_000,
        );
        assert!(!decision.infrastructure_admission_open);
        assert_eq!(decision.infrastructure_pressure_state, "unavailable");
        assert!(!decision.heavy_task_admission_open);
    }

    #[test]
    fn unknown_cgroup_memory_limit_does_not_turn_into_unbounded_capacity() {
        let mut current = snapshot(10_000, 10_000, 200, 1_500_000);
        current.cgroup_v2.as_mut().unwrap().memory_limit_state = LimitState::Partial;
        current
            .cgroup_v2
            .as_mut()
            .unwrap()
            .effective_memory_headroom_bytes = None;
        let previous = snapshot(9_000, 9_000, 100, 500_000);
        let decision = evaluate_resource_budget(&current, Some(&previous), None, &config(), 10_000);
        assert_eq!(decision.memory_budget_bytes, None);
        assert!(!decision.heavy_task_admission_open);
    }
}
