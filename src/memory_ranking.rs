//! Config-driven retrieval ranking policy for the memory core.
//!
//! The truth/verification/status evidence ladder stays the DOMINANT ordering
//! key; this module only produces the secondary usage/decay blend and the
//! fail-closed principal-less sensitivity gate. A decayed or stale record can
//! never outrank a current, verified one — truth accuracy is never traded for
//! convenience (project law §13 non-regression).
//!
//! Anti-hardcoding law: weights live in `config/memory_retrieval_ranking.toml`;
//! code keeps defaults as fallback. Values are validated before being rendered
//! into SQL literals, so no untrusted config text reaches PostgreSQL.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::sync::OnceLock;
use tracing::warn;

pub const CONFIG_RELATIVE_PATH: &str = "config/memory_retrieval_ranking.toml";

pub const DEFAULT_CARD_LEXICAL_WEIGHT: f64 = 1.0;
pub const DEFAULT_CARD_STRENGTH_WEIGHT: f64 = 0.35;
pub const DEFAULT_ITEM_LEXICAL_WEIGHT: f64 = 1.0;
pub const DEFAULT_ITEM_FRESHNESS_WEIGHT: f64 = 0.35;
pub const DEFAULT_ITEM_UTILITY_WEIGHT: f64 = 0.25;
pub const DEFAULT_ITEM_RECENCY_HALF_LIFE_DAYS: f64 = 30.0;
pub const DEFAULT_ITEM_TOUCH_UTILITY_GAIN: f64 = 0.25;

/// Sensitivity classes ordered by strictness; only these names are admissible
/// in config. Structural protocol, not a tunable policy.
pub const SENSITIVITY_CLASS_ORDER: &[&str] =
    &["public", "internal", "confidential", "restricted", "secret"];

pub const DEFAULT_PRINCIPAL_LESS_SENSITIVITY_CLASSES: &[&str] = &["public", "internal"];

/// Structural truth ladder: current truth always outranks conflicted/proposed
/// truth, superseded/retracted never outrank live truth. This is an invariant,
/// not a mutable rule, so it intentionally stays in code.
pub const MEMORY_ITEM_TRUTH_LAD_SQL: &str = "CASE mi.truth_state \
    WHEN 'current' THEN 4 WHEN 'conflicted' THEN 3 \
    WHEN 'superseded' THEN 1 WHEN 'retracted' THEN 0 ELSE 2 END";

#[derive(Debug, Clone, PartialEq)]
pub struct MemoryRankingPolicy {
    pub card_lexical_weight: f64,
    pub card_strength_weight: f64,
    pub item_lexical_weight: f64,
    pub item_freshness_weight: f64,
    pub item_utility_weight: f64,
    pub item_freshness_recency_half_life_days: f64,
    pub item_touch_utility_gain: f64,
    pub principal_less_admissible_sensitivity_classes: Vec<String>,
}

impl MemoryRankingPolicy {
    pub fn defaults() -> Self {
        Self {
            card_lexical_weight: DEFAULT_CARD_LEXICAL_WEIGHT,
            card_strength_weight: DEFAULT_CARD_STRENGTH_WEIGHT,
            item_lexical_weight: DEFAULT_ITEM_LEXICAL_WEIGHT,
            item_freshness_weight: DEFAULT_ITEM_FRESHNESS_WEIGHT,
            item_utility_weight: DEFAULT_ITEM_UTILITY_WEIGHT,
            item_freshness_recency_half_life_days: DEFAULT_ITEM_RECENCY_HALF_LIFE_DAYS,
            item_touch_utility_gain: DEFAULT_ITEM_TOUCH_UTILITY_GAIN,
            principal_less_admissible_sensitivity_classes:
                DEFAULT_PRINCIPAL_LESS_SENSITIVITY_CLASSES
                    .iter()
                    .map(|value| (*value).to_string())
                    .collect(),
        }
    }

    pub fn item_freshness_recency_half_life_seconds(&self) -> f64 {
        self.item_freshness_recency_half_life_days * 86_400.0
    }

    /// Secondary blend inside a truth tier for the card lexical lane: strength
    /// already encodes usage reinforcement and time decay, so recently-used,
    /// still-strong cards win inside the tier but never across tiers.
    pub fn card_strength_blend_sql(&self) -> String {
        format!(
            "+ LEAST(1.0, GREATEST(0.0, mc.strength)) * {:.6}",
            self.card_strength_weight
        )
    }

    /// Secondary blend inside a truth tier for the item lexical lane: stored
    /// freshness plus a recency floor derived from freshness_updated_at (so
    /// freshly written rows and legacy zero-score rows rank honestly), and
    /// utility_score saturated by retrieval touch.
    pub fn item_signal_blend_sql(&self) -> String {
        format!(
            "+ LEAST(1.0, GREATEST(COALESCE(mi.freshness_score, 0.0), \
             power(0.5, EXTRACT(EPOCH FROM (now() - mi.freshness_updated_at)) / {:.6}))) \
             * {:.6} \
             + LEAST(1.0, GREATEST(COALESCE(mi.utility_score, 0.0), 0.0)) * {:.6}",
            self.item_freshness_recency_half_life_seconds(),
            self.item_freshness_weight,
            self.item_utility_weight
        )
    }

    /// Fail-closed admission for principal-less reads: NULL sensitivity stays
    /// admitted (legacy rows), classes above the configured ceiling are excluded.
    pub fn principal_less_sensitivity_gate_sql(&self, alias: &str) -> String {
        let classes = self
            .principal_less_admissible_sensitivity_classes
            .iter()
            .map(|class| format!("'{class}'"))
            .collect::<Vec<String>>()
            .join(", ");
        format!("({alias}.sensitivity_class IS NULL OR {alias}.sensitivity_class IN ({classes}))")
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct MemoryRankingConfig {
    contract_version: String,
    card_lexical_weight: Option<f64>,
    card_strength_weight: Option<f64>,
    item_lexical_weight: Option<f64>,
    item_freshness_weight: Option<f64>,
    item_utility_weight: Option<f64>,
    item_freshness_recency_half_life_days: Option<f64>,
    item_touch_utility_gain: Option<f64>,
    principal_less_admissible_sensitivity_classes: Option<Vec<String>>,
}

impl MemoryRankingConfig {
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
            bail!("memory ranking contract_version must not be empty");
        }
        for (name, value) in [
            ("card_lexical_weight", self.card_lexical_weight),
            ("card_strength_weight", self.card_strength_weight),
            ("item_lexical_weight", self.item_lexical_weight),
            ("item_freshness_weight", self.item_freshness_weight),
            ("item_utility_weight", self.item_utility_weight),
        ] {
            if let Some(value) = value {
                if !value.is_finite() || value < 0.0 || value > 100.0 {
                    bail!("{name} must be a finite non-negative number");
                }
            }
        }
        if let Some(value) = self.item_freshness_recency_half_life_days {
            if !value.is_finite() || value <= 0.0 {
                bail!("item_freshness_recency_half_life_days must be a positive finite number");
            }
        }
        if let Some(value) = self.item_touch_utility_gain {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                bail!("item_touch_utility_gain must be a finite number between 0 and 1");
            }
        }
        if let Some(classes) = &self.principal_less_admissible_sensitivity_classes {
            for class in classes {
                if !SENSITIVITY_CLASS_ORDER.contains(&class.as_str()) {
                    bail!("unknown sensitivity class in ranking policy: {class}");
                }
            }
        }
        Ok(())
    }
}

fn policy_from_config(config: MemoryRankingConfig) -> MemoryRankingPolicy {
    let defaults = MemoryRankingPolicy::defaults();
    MemoryRankingPolicy {
        card_lexical_weight: config
            .card_lexical_weight
            .unwrap_or(defaults.card_lexical_weight),
        card_strength_weight: config
            .card_strength_weight
            .unwrap_or(defaults.card_strength_weight),
        item_lexical_weight: config
            .item_lexical_weight
            .unwrap_or(defaults.item_lexical_weight),
        item_freshness_weight: config
            .item_freshness_weight
            .unwrap_or(defaults.item_freshness_weight),
        item_utility_weight: config
            .item_utility_weight
            .unwrap_or(defaults.item_utility_weight),
        item_freshness_recency_half_life_days: config
            .item_freshness_recency_half_life_days
            .unwrap_or(defaults.item_freshness_recency_half_life_days),
        item_touch_utility_gain: config
            .item_touch_utility_gain
            .unwrap_or(defaults.item_touch_utility_gain),
        principal_less_admissible_sensitivity_classes: config
            .principal_less_admissible_sensitivity_classes
            .unwrap_or(defaults.principal_less_admissible_sensitivity_classes),
    }
}

/// Cached ranking policy for the retrieval hot path: no per-request file IO.
pub fn ranking_policy() -> MemoryRankingPolicy {
    static CACHE: OnceLock<MemoryRankingPolicy> = OnceLock::new();
    CACHE
        .get_or_init(|| match MemoryRankingConfig::load() {
            Ok(config) => policy_from_config(config),
            Err(error) => {
                warn!("memory ranking policy unavailable ({error:?}); using built-in defaults");
                MemoryRankingPolicy::defaults()
            }
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranking_defaults_produce_valid_sql_literals() {
        let policy = MemoryRankingPolicy::defaults();
        let card = policy.card_strength_blend_sql();
        assert!(card.contains("mc.strength"));
        assert!(card.contains("* 0.350000"));
        let item = policy.item_signal_blend_sql();
        assert!(item.contains("mi.freshness_score"));
        assert!(item.contains("mi.utility_score"));
        assert!(item.contains("mi.freshness_updated_at"));
        assert!(item.contains("* 0.350000"));
        assert!(item.contains("* 0.250000"));
    }

    #[test]
    fn principal_less_gate_lists_only_valid_classes() {
        let policy = MemoryRankingPolicy::defaults();
        let gate = policy.principal_less_sensitivity_gate_sql("memory_policy");
        assert!(gate.contains("memory_policy.sensitivity_class IS NULL"));
        assert!(gate.contains("'public'"));
        assert!(gate.contains("'internal'"));
        assert!(!gate.contains("'secret'"));
    }

    #[test]
    fn ranking_config_rejects_invalid_values() {
        let bad: MemoryRankingConfig = toml::from_str(
            r#"
contract_version = "memory-retrieval-ranking-policy-v1"
item_utility_weight = -1.0
"#,
        )
        .expect("parseable but invalid ranking config");
        assert!(bad.validate().is_err());

        let bad_class: MemoryRankingConfig = toml::from_str(
            r#"
contract_version = "memory-retrieval-ranking-policy-v1"
principal_less_admissible_sensitivity_classes = ["public", "ultra"]
"#,
        )
        .expect("parseable but invalid sensitivity classes");
        assert!(bad_class.validate().is_err());
    }

    #[test]
    fn ranking_config_override_fills_defaults() {
        let config: MemoryRankingConfig = toml::from_str(
            r#"
contract_version = "memory-retrieval-ranking-policy-v1"
card_strength_weight = 0.5
"#,
        )
        .expect("valid ranking config");
        config.validate().expect("validated ranking config");
        let policy = policy_from_config(config);
        assert_eq!(policy.card_strength_weight, 0.5);
        assert_eq!(
            policy.item_touch_utility_gain,
            DEFAULT_ITEM_TOUCH_UTILITY_GAIN
        );
    }

    #[test]
    fn shipped_ranking_config_parses() {
        let text = include_str!("../config/memory_retrieval_ranking.toml");
        let config: MemoryRankingConfig =
            toml::from_str(text).expect("shipped ranking config must parse");
        config
            .validate()
            .expect("shipped ranking config must validate");
    }

    #[test]
    fn truth_ladder_keeps_current_dominant() {
        // Structural invariant: the ladder must name every truth state and put
        // 'current' first; the blend can never reorder across tiers because the
        // ladder is the leading ORDER BY key.
        assert!(MEMORY_ITEM_TRUTH_LAD_SQL.contains("WHEN 'current' THEN 4"));
        assert!(MEMORY_ITEM_TRUTH_LAD_SQL.contains("WHEN 'retracted' THEN 0"));
    }
}
