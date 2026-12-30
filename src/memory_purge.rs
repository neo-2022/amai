//! Bounded-growth policy for physically disposing already-forgotten item rows.
//!
//! Only rows that are logically forgotten (`consolidation_status='pruned'` or
//! `'compacted'`) and past their grace window are deleted; cards are a
//! permanent truth archive and are never physically purged. Immutable
//! protections (raw_capture / operator_write / verified_write_back,
//! durable / legal_hold / retain_forever) must be re-checked at delete time.
//! Physical disposal is deliberately not wired into maintenance yet: the
//! current audit log still has a foreign key to live memory_items rows, so a
//! durable tombstone/migration contract must be implemented before any delete.
//!
//! Anti-hardcoding law: grace windows and batch caps live in
//! `config/memory_forgetting_purge.toml`; code keeps defaults. `enabled=false`
//! is the rollback kill-switch.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::sync::OnceLock;
use tracing::warn;

pub const CONFIG_RELATIVE_PATH: &str = "config/memory_forgetting_purge.toml";

pub const DEFAULT_PURGE_ENABLED: bool = false;
pub const DEFAULT_PRUNED_GRACE_DAYS: f64 = 30.0;
pub const DEFAULT_COMPACTED_GRACE_DAYS: f64 = 45.0;
pub const DEFAULT_PURGE_BATCH_LIMIT: i64 = 2000;

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryPurgePolicy {
    pub enabled: bool,
    pub pruned_grace_days: f64,
    pub compacted_grace_days: f64,
    pub batch_limit: i64,
}

impl MemoryPurgePolicy {
    pub fn defaults() -> Self {
        Self {
            enabled: DEFAULT_PURGE_ENABLED,
            pruned_grace_days: DEFAULT_PRUNED_GRACE_DAYS,
            compacted_grace_days: DEFAULT_COMPACTED_GRACE_DAYS,
            batch_limit: DEFAULT_PURGE_BATCH_LIMIT,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MemoryPurgeConfig {
    contract_version: String,
    enabled: Option<bool>,
    pruned_grace_days: Option<f64>,
    compacted_grace_days: Option<f64>,
    batch_limit: Option<i64>,
}

impl MemoryPurgeConfig {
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
            bail!("memory purge contract_version must not be empty");
        }
        if let Some(value) = self.pruned_grace_days {
            if !value.is_finite() || value < 0.0 {
                bail!("pruned_grace_days must be a finite non-negative number");
            }
        }
        if let Some(value) = self.compacted_grace_days {
            if !value.is_finite() || value < 0.0 {
                bail!("compacted_grace_days must be a finite non-negative number");
            }
        }
        if let Some(value) = self.batch_limit {
            if value < 1 {
                bail!("batch_limit must be at least 1");
            }
        }
        Ok(())
    }
}

fn policy_from_config(config: MemoryPurgeConfig) -> MemoryPurgePolicy {
    let defaults = MemoryPurgePolicy::defaults();
    MemoryPurgePolicy {
        enabled: config.enabled.unwrap_or(defaults.enabled),
        pruned_grace_days: config
            .pruned_grace_days
            .unwrap_or(defaults.pruned_grace_days),
        compacted_grace_days: config
            .compacted_grace_days
            .unwrap_or(defaults.compacted_grace_days),
        batch_limit: config.batch_limit.unwrap_or(defaults.batch_limit),
    }
}

/// Cached purge policy for the periodic maintenance chain.
pub fn purge_policy() -> MemoryPurgePolicy {
    static CACHE: OnceLock<MemoryPurgePolicy> = OnceLock::new();
    CACHE
        .get_or_init(|| match MemoryPurgeConfig::load() {
            Ok(config) => policy_from_config(config),
            Err(error) => {
                warn!("memory purge policy unavailable ({error:?}); using built-in defaults");
                MemoryPurgePolicy::defaults()
            }
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn purge_defaults_are_fail_closed() {
        let policy = MemoryPurgePolicy::defaults();
        assert!(!policy.enabled);
        assert!(policy.pruned_grace_days > 0.0);
        assert!(policy.compacted_grace_days >= policy.pruned_grace_days);
        assert!(policy.batch_limit >= 1);
    }

    #[test]
    fn purge_kill_switch_is_respected() {
        let config: MemoryPurgeConfig = toml::from_str(
            r#"
contract_version = "memory-forgetting-purge-policy-v1"
enabled = false
"#,
        )
        .expect("valid purge config");
        config.validate().expect("validated purge config");
        let policy = policy_from_config(config);
        assert!(!policy.enabled);
        assert_eq!(policy.batch_limit, DEFAULT_PURGE_BATCH_LIMIT);
    }

    #[test]
    fn purge_config_rejects_invalid_values() {
        let bad: MemoryPurgeConfig = toml::from_str(
            r#"
contract_version = "memory-forgetting-purge-policy-v1"
batch_limit = 0
"#,
        )
        .expect("parseable but invalid purge config");
        assert!(bad.validate().is_err());
    }

    #[test]
    fn shipped_purge_config_parses() {
        let text = include_str!("../config/memory_forgetting_purge.toml");
        let config: MemoryPurgeConfig =
            toml::from_str(text).expect("shipped purge config must parse");
        config
            .validate()
            .expect("shipped purge config must validate");
    }
}
