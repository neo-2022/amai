//! Logical forgetting thresholds (prune / cold-tier / revalidate passes).
//!
//! Anti-hardcoding law: thresholds live in `config/memory_forgetting_policy.toml`;
//! code keeps validated defaults as fallback so the core memory loop never blocks
//! on config availability.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::sync::OnceLock;
use tracing::warn;

pub const CONFIG_RELATIVE_PATH: &str = "config/memory_forgetting_policy.toml";

pub const DEFAULT_LOW_UTILITY_THRESHOLD: f64 = 0.05;
pub const DEFAULT_LOW_UTILITY_FRESHNESS_THRESHOLD: f64 = 0.30;
pub const DEFAULT_COLD_TIER_FRESHNESS_THRESHOLD: f64 = 0.10;
pub const DEFAULT_COLD_TIER_STALE_DAYS: f64 = 30.0;
pub const DEFAULT_REVALIDATION_FRESHNESS_THRESHOLD: f64 = 0.05;

#[derive(Debug, Clone, PartialEq)]
pub struct ForgettingThresholdPolicy {
    pub low_utility_threshold: f64,
    pub low_utility_freshness_threshold: f64,
    pub cold_tier_freshness_threshold: f64,
    pub cold_tier_stale_days: f64,
    pub revalidation_freshness_threshold: f64,
}

impl ForgettingThresholdPolicy {
    pub fn defaults() -> Self {
        Self {
            low_utility_threshold: DEFAULT_LOW_UTILITY_THRESHOLD,
            low_utility_freshness_threshold: DEFAULT_LOW_UTILITY_FRESHNESS_THRESHOLD,
            cold_tier_freshness_threshold: DEFAULT_COLD_TIER_FRESHNESS_THRESHOLD,
            cold_tier_stale_days: DEFAULT_COLD_TIER_STALE_DAYS,
            revalidation_freshness_threshold: DEFAULT_REVALIDATION_FRESHNESS_THRESHOLD,
        }
    }

    pub fn cold_tier_stale_epoch_ms(&self, now_epoch_ms: i64) -> i64 {
        now_epoch_ms - (self.cold_tier_stale_days * 86_400_000.0) as i64
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForgettingThresholdConfig {
    contract_version: String,
    low_utility_threshold: Option<f64>,
    low_utility_freshness_threshold: Option<f64>,
    cold_tier_freshness_threshold: Option<f64>,
    cold_tier_stale_days: Option<f64>,
    revalidation_freshness_threshold: Option<f64>,
}

impl ForgettingThresholdConfig {
    fn load() -> Result<Self> {
        let root = crate::config::discover_repo_root(None)?;
        let path = root.join(CONFIG_RELATIVE_PATH);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let config: Self =
            toml::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        if self.contract_version.trim().is_empty() {
            bail!("forgetting policy contract_version must not be empty");
        }
        for name in [
            "low_utility_threshold",
            "low_utility_freshness_threshold",
            "cold_tier_freshness_threshold",
            "revalidation_freshness_threshold",
        ] {
            let Some(value) = self.field(name) else {
                continue;
            };
            if !value.is_finite() || value < 0.0 || value > 1.0 {
                bail!("{name} must be a finite number within [0, 1]");
            }
        }
        if let Some(value) = self.cold_tier_stale_days {
            if !value.is_finite() || value <= 0.0 {
                bail!("cold_tier_stale_days must be a finite positive number");
            }
        }
        Ok(())
    }

    fn field(&self, name: &str) -> Option<f64> {
        match name {
            "low_utility_threshold" => self.low_utility_threshold,
            "low_utility_freshness_threshold" => self.low_utility_freshness_threshold,
            "cold_tier_freshness_threshold" => self.cold_tier_freshness_threshold,
            "revalidation_freshness_threshold" => self.revalidation_freshness_threshold,
            _ => None,
        }
    }
}

fn policy_from_config(config: ForgettingThresholdConfig) -> ForgettingThresholdPolicy {
    let defaults = ForgettingThresholdPolicy::defaults();
    ForgettingThresholdPolicy {
        low_utility_threshold: config
            .low_utility_threshold
            .unwrap_or(defaults.low_utility_threshold),
        low_utility_freshness_threshold: config
            .low_utility_freshness_threshold
            .unwrap_or(defaults.low_utility_freshness_threshold),
        cold_tier_freshness_threshold: config
            .cold_tier_freshness_threshold
            .unwrap_or(defaults.cold_tier_freshness_threshold),
        cold_tier_stale_days: config
            .cold_tier_stale_days
            .unwrap_or(defaults.cold_tier_stale_days),
        revalidation_freshness_threshold: config
            .revalidation_freshness_threshold
            .unwrap_or(defaults.revalidation_freshness_threshold),
    }
}

/// Cached forgetting thresholds for the periodic maintenance chain.
pub fn forgetting_threshold_policy() -> ForgettingThresholdPolicy {
    static CACHE: OnceLock<ForgettingThresholdPolicy> = OnceLock::new();
    CACHE
        .get_or_init(|| match ForgettingThresholdConfig::load() {
            Ok(config) => policy_from_config(config),
            Err(error) => {
                warn!("forgetting threshold policy unavailable ({error:?}); using built-in defaults");
                ForgettingThresholdPolicy::defaults()
            }
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forgetting_defaults_are_ordered() {
        let policy = ForgettingThresholdPolicy::defaults();
        assert!(policy.low_utility_threshold < policy.low_utility_freshness_threshold);
        assert!(policy.cold_tier_freshness_threshold <= policy.low_utility_freshness_threshold);
        assert!(policy.cold_tier_stale_days > 0.0);
    }

    #[test]
    fn cold_tier_stale_epoch_math() {
        let policy = ForgettingThresholdPolicy::defaults();
        let now = 1_700_000_000_000_i64;
        let stale = policy.cold_tier_stale_epoch_ms(now);
        assert_eq!(stale, now - 30 * 86_400_000);
    }

    #[test]
    fn forgetting_config_rejects_out_of_range_threshold() {
        let bad: ForgettingThresholdConfig = toml::from_str(
            r#"
contract_version = "memory-forgetting-policy-v1"
low_utility_threshold = 1.5
"#,
        )
        .expect("parseable but invalid forgetting config");
        assert!(bad.validate().is_err());
    }

    #[test]
    fn shipped_forgetting_config_parses() {
        let text = include_str!("../config/memory_forgetting_policy.toml");
        let config: ForgettingThresholdConfig =
            toml::from_str(text).expect("shipped forgetting config must parse");
        config
            .validate()
            .expect("shipped forgetting config must validate");
    }
}
