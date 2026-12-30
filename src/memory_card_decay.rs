//! Config-driven policy for the memory-card forgetting loop: strength decay,
//! retrieval-touch reinforcement, and consolidation pass caps. PostgreSQL stays
//! the truth source; this module only supplies tunable lifecycle parameters.
//!
//! Anti-hardcoding law: mutable thresholds live in `config/memory_card_decay.toml`;
//! code keeps defaults as fallback so a missing or invalid config never blocks
//! the core memory cycle. This module must not import the postgres layer.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::sync::OnceLock;
use tracing::warn;

pub const CONFIG_RELATIVE_PATH: &str = "config/memory_card_decay.toml";

pub const DEFAULT_DECAY_HALF_LIFE_DAYS: f64 = 90.0;
pub const DEFAULT_ARCHIVE_STRENGTH_THRESHOLD: f64 = 0.05;
pub const DEFAULT_ARCHIVE_MIN_AGE_DAYS: f64 = 180.0;
pub const DEFAULT_ACCESS_STRENGTH_GAIN: f64 = 0.25;
pub const DEFAULT_MAX_DUPLICATES_PER_PASS: i64 = 500;
pub const DEFAULT_MAX_ITEM_DUPLICATES_PER_PASS: i64 = 2000;

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryCardDecayPolicy {
    pub decay_half_life_days: f64,
    pub archive_strength_threshold: f64,
    pub archive_min_age_days: f64,
    pub access_strength_gain: f64,
    pub max_duplicates_per_pass: i64,
    pub max_item_duplicates_per_pass: i64,
}

impl MemoryCardDecayPolicy {
    pub fn defaults() -> Self {
        Self {
            decay_half_life_days: DEFAULT_DECAY_HALF_LIFE_DAYS,
            archive_strength_threshold: DEFAULT_ARCHIVE_STRENGTH_THRESHOLD,
            archive_min_age_days: DEFAULT_ARCHIVE_MIN_AGE_DAYS,
            access_strength_gain: DEFAULT_ACCESS_STRENGTH_GAIN,
            max_duplicates_per_pass: DEFAULT_MAX_DUPLICATES_PER_PASS,
            max_item_duplicates_per_pass: DEFAULT_MAX_ITEM_DUPLICATES_PER_PASS,
        }
    }

    pub fn decay_half_life_seconds(&self) -> f64 {
        self.decay_half_life_days * 86_400.0
    }

    pub fn archive_min_age_seconds(&self) -> f64 {
        self.archive_min_age_days * 86_400.0
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MemoryCardDecayConfig {
    contract_version: String,
    decay_half_life_days: Option<f64>,
    archive_strength_threshold: Option<f64>,
    archive_min_age_days: Option<f64>,
    access_strength_gain: Option<f64>,
    max_duplicates_per_pass: Option<i64>,
    max_item_duplicates_per_pass: Option<i64>,
}

impl MemoryCardDecayConfig {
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
            bail!("memory-card decay contract_version must not be empty");
        }
        if let Some(value) = self.decay_half_life_days {
            if !value.is_finite() || value <= 0.0 {
                bail!("decay_half_life_days must be a positive finite number");
            }
        }
        if let Some(value) = self.archive_strength_threshold {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                bail!("archive_strength_threshold must be a finite number between 0 and 1");
            }
        }
        if let Some(value) = self.archive_min_age_days {
            if !value.is_finite() || value <= 0.0 {
                bail!("archive_min_age_days must be a positive finite number");
            }
        }
        if let Some(value) = self.access_strength_gain {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                bail!("access_strength_gain must be a finite number between 0 and 1");
            }
        }
        if let Some(value) = self.max_duplicates_per_pass {
            if value < 1 {
                bail!("max_duplicates_per_pass must be at least 1");
            }
        }
        if let Some(value) = self.max_item_duplicates_per_pass {
            if value < 1 {
                bail!("max_item_duplicates_per_pass must be at least 1");
            }
        }
        Ok(())
    }
}

fn policy_from_config(config: MemoryCardDecayConfig) -> MemoryCardDecayPolicy {
    let defaults = MemoryCardDecayPolicy::defaults();
    MemoryCardDecayPolicy {
        decay_half_life_days: config
            .decay_half_life_days
            .unwrap_or(defaults.decay_half_life_days),
        archive_strength_threshold: config
            .archive_strength_threshold
            .unwrap_or(defaults.archive_strength_threshold),
        archive_min_age_days: config
            .archive_min_age_days
            .unwrap_or(defaults.archive_min_age_days),
        access_strength_gain: config
            .access_strength_gain
            .unwrap_or(defaults.access_strength_gain),
        max_duplicates_per_pass: config
            .max_duplicates_per_pass
            .unwrap_or(defaults.max_duplicates_per_pass),
        max_item_duplicates_per_pass: config
            .max_item_duplicates_per_pass
            .unwrap_or(defaults.max_item_duplicates_per_pass),
    }
}

/// Cached policy for hot paths (retrieval touch) and maintenance passes.
/// A missing or invalid config falls back to defaults with a warning: the
/// forgetting loop must keep running, never fail an operation on config drift.
pub fn card_decay_policy() -> MemoryCardDecayPolicy {
    static CACHE: OnceLock<MemoryCardDecayPolicy> = OnceLock::new();
    CACHE
        .get_or_init(|| match MemoryCardDecayConfig::load() {
            Ok(config) => policy_from_config(config),
            Err(error) => {
                warn!("memory-card decay policy unavailable ({error:?}); using built-in defaults");
                MemoryCardDecayPolicy::defaults()
            }
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_decay_defaults_are_valid() {
        let policy = MemoryCardDecayPolicy::defaults();
        assert!(policy.decay_half_life_seconds() > 0.0);
        assert!(policy.archive_min_age_seconds() > 0.0);
        assert!((0.0..=1.0).contains(&policy.access_strength_gain));
        assert!((0.0..=1.0).contains(&policy.archive_strength_threshold));
    }

    #[test]
    fn card_decay_config_overrides_and_defaults_fill() {
        let config: MemoryCardDecayConfig = toml::from_str(
            r#"
contract_version = "memory-card-decay-policy-v1"
decay_half_life_days = 60.0
access_strength_gain = 0.4
max_duplicates_per_pass = 250
"#,
        )
        .expect("valid card decay config");
        config.validate().expect("validated card decay config");
        let policy = policy_from_config(config);
        assert_eq!(policy.decay_half_life_days, 60.0);
        assert_eq!(policy.access_strength_gain, 0.4);
        assert_eq!(policy.max_duplicates_per_pass, 250);
        assert_eq!(
            policy.archive_strength_threshold,
            DEFAULT_ARCHIVE_STRENGTH_THRESHOLD
        );
        assert_eq!(
            policy.max_item_duplicates_per_pass,
            DEFAULT_MAX_ITEM_DUPLICATES_PER_PASS
        );
    }

    #[test]
    fn card_decay_config_rejects_invalid_values() {
        let bad: MemoryCardDecayConfig = toml::from_str(
            r#"
contract_version = "memory-card-decay-policy-v1"
decay_half_life_days = 0.0
"#,
        )
        .expect("parseable but invalid card decay config");
        assert!(bad.validate().is_err());

        let bad_gain: MemoryCardDecayConfig = toml::from_str(
            r#"
contract_version = "memory-card-decay-policy-v1"
access_strength_gain = 1.5
"#,
        )
        .expect("parseable but invalid touch gain");
        assert!(bad_gain.validate().is_err());
    }

    #[test]
    fn shipped_card_decay_config_parses() {
        let text = include_str!("../config/memory_card_decay.toml");
        let config: MemoryCardDecayConfig =
            toml::from_str(text).expect("shipped card decay config must parse");
        config
            .validate()
            .expect("shipped card decay config must validate");
    }
}
