use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ResourceGovernorMode {
    Adaptive,
    Manual,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ResourceGovernorConfig {
    pub mode: ResourceGovernorMode,
    pub enforcement_enabled: bool,
    pub reserve_percent: f64,
    pub minimum_ram_headroom_bytes: u64,
    pub minimum_vram_headroom_bytes: u64,
    pub maximum_sample_age_ms: u64,
    pub maximum_infrastructure_sample_age_ms: u64,
    pub infrastructure_probe_timeout_ms: u64,
    pub postgres_connection_pressure_ratio: f64,
    pub postgres_lock_wait_pressure_count: u64,
    pub qdrant_update_queue_pressure: u64,
    pub nats_slow_consumers_pressure: u64,
    pub infrastructure_recovery_healthy_samples: u32,
    pub memory_psi_some_critical_percent: f64,
    pub memory_psi_full_critical_percent: f64,
    pub cpu_psi_some_throttle_percent: f64,
    pub io_psi_some_throttle_percent: f64,
    pub direct_reclaim_pages_critical_per_sample: u64,
    pub kswapd_reclaim_pages_critical_per_sample: u64,
    pub swap_io_pages_critical_per_sample: u64,
    pub swap_growth_critical_bytes_per_sample: u64,
    pub recovery_increase_percent_per_sample: f64,
    #[serde(default)]
    pub manual_cpu_percent_cap: Option<f64>,
    #[serde(default)]
    pub manual_cpu_cores_cap: Option<f64>,
    #[serde(default)]
    pub manual_ram_bytes_cap: Option<u64>,
    #[serde(default)]
    pub manual_gpu_vram_bytes_cap: Option<u64>,
}

impl ResourceGovernorConfig {
    pub(crate) fn load(repo_root: &Path) -> Result<Self> {
        let path = repo_root.join("config/resource_governor.toml");
        let content = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let config: Self = toml::from_str(&content)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    pub(crate) fn validate(&self) -> Result<()> {
        if !self.reserve_percent.is_finite() || !(0.0..50.0).contains(&self.reserve_percent) {
            bail!("resource governor reserve_percent must be finite and in [0, 50)");
        }
        // Absolute floors are optional operator guardrails. The portable default is
        // percentage reserve only; do not force a workstation-sized floor onto a small VPS.

        if !(500..=10_000).contains(&self.maximum_sample_age_ms) {
            bail!("resource governor maximum_sample_age_ms must be in 500..=10000");
        }
        if !(500..=30_000).contains(&self.maximum_infrastructure_sample_age_ms) {
            bail!("resource governor maximum_infrastructure_sample_age_ms must be in 500..=30000");
        }
        if !(100..=5_000).contains(&self.infrastructure_probe_timeout_ms) {
            bail!("resource governor infrastructure_probe_timeout_ms must be in 100..=5000");
        }
        if !self.postgres_connection_pressure_ratio.is_finite()
            || !(0.0..=1.0).contains(&self.postgres_connection_pressure_ratio)
            || self.postgres_lock_wait_pressure_count == 0
            || self.qdrant_update_queue_pressure == 0
            || self.nats_slow_consumers_pressure == 0
            || !(1..=30).contains(&self.infrastructure_recovery_healthy_samples)
        {
            bail!("resource governor infrastructure pressure thresholds are invalid");
        }
        for (name, value) in [
            (
                "memory_psi_some_critical_percent",
                self.memory_psi_some_critical_percent,
            ),
            (
                "memory_psi_full_critical_percent",
                self.memory_psi_full_critical_percent,
            ),
            (
                "cpu_psi_some_throttle_percent",
                self.cpu_psi_some_throttle_percent,
            ),
            (
                "io_psi_some_throttle_percent",
                self.io_psi_some_throttle_percent,
            ),
        ] {
            if !value.is_finite() || !(0.0..=100.0).contains(&value) {
                bail!("resource governor {name} must be finite and in [0, 100]");
            }
        }
        if self.direct_reclaim_pages_critical_per_sample == 0
            || self.kswapd_reclaim_pages_critical_per_sample == 0
            || self.swap_io_pages_critical_per_sample == 0
            || self.swap_growth_critical_bytes_per_sample == 0
        {
            bail!("resource governor reclaim/swap thresholds must be non-zero");
        }
        if !self.recovery_increase_percent_per_sample.is_finite()
            || !(0.0..=20.0).contains(&self.recovery_increase_percent_per_sample)
        {
            bail!("resource governor recovery increase must be in [0, 20]");
        }
        if self
            .manual_cpu_percent_cap
            .is_some_and(|value| !value.is_finite() || value <= 0.0 || value > 100.0)
        {
            bail!("manual_cpu_percent_cap must be finite and in (0, 100]");
        }
        if self
            .manual_cpu_cores_cap
            .is_some_and(|value| !value.is_finite() || value <= 0.0)
        {
            bail!("manual_cpu_cores_cap must be finite and positive when set");
        }
        if self.manual_ram_bytes_cap == Some(0) || self.manual_gpu_vram_bytes_cap == Some(0) {
            bail!("manual RAM/GPU caps must be positive when set");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::ResourceGovernorConfig;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_repo_root(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "amai-resource-governor-config-{label}-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create isolated temporary repository root");
        path
    }

    #[test]
    fn missing_resource_governor_config_fails_closed() {
        let repo_root = temporary_repo_root("missing");
        let error = ResourceGovernorConfig::load(&repo_root)
            .expect_err("missing canonical policy must not default to observe-only");
        assert!(format!("{error:#}").contains("failed to read"));
        fs::remove_dir_all(repo_root).expect("remove isolated temporary repository root");
    }

    #[test]
    fn malformed_resource_governor_config_fails_closed() {
        let repo_root = temporary_repo_root("malformed");
        let config_dir = repo_root.join("config");
        fs::create_dir_all(&config_dir).expect("create isolated config directory");
        fs::write(
            config_dir.join("resource_governor.toml"),
            "enforcement_enabled = false\\n",
        )
        .expect("write incomplete policy file");
        let error = ResourceGovernorConfig::load(&repo_root)
            .expect_err("incomplete policy must not default to observe-only");
        assert!(format!("{error:#}").contains("failed to parse"));
        fs::remove_dir_all(repo_root).expect("remove isolated temporary repository root");
    }
}
