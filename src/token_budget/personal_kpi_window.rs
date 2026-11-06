use super::*;

pub(super) fn default_agent_scope_label(project_code: &str, namespace_code: &str) -> String {
    let project_code = project_code.trim();
    let namespace_code = namespace_code.trim();
    if project_code.is_empty() || namespace_code.is_empty() {
        "shared".to_string()
    } else {
        format!("{project_code}::{namespace_code}::default")
    }
}

pub(super) fn normalize_token_event_agent_scope(
    raw_agent_scope: Option<&str>,
    project_code: &str,
    namespace_code: &str,
) -> String {
    raw_agent_scope
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| default_agent_scope_label(project_code, namespace_code))
}

fn event_matches_personal_kpi_selector(
    event: &TokenBudgetEvent,
    selector: &PersonalKpiSelector,
) -> bool {
    if event.project != selector.project_code || event.namespace != selector.namespace_code {
        return false;
    }
    if let Some(thread_id) = selector.thread_id.as_deref() {
        return event.thread_id.as_deref() == Some(thread_id);
    }
    event.agent_scope == selector.agent_scope
}

#[cfg(test)]
pub(super) fn filter_events_for_personal_kpi_selector(
    events: &[TokenBudgetEvent],
    selector: &PersonalKpiSelector,
) -> Vec<TokenBudgetEvent> {
    events
        .iter()
        .filter(|event| event_matches_personal_kpi_selector(event, selector))
        .cloned()
        .collect()
}

pub(super) fn personal_kpi_window_events_for_hours(
    events: &[TokenBudgetEvent],
    selector: Option<&PersonalKpiSelector>,
    now_epoch_ms: i64,
    hours: u64,
) -> Vec<TokenBudgetEvent> {
    let Some(selector) = selector else {
        return Vec::new();
    };
    let lower_bound = now_epoch_ms.saturating_sub((hours as i64).saturating_mul(3_600_000));
    // Combine scope and time predicates in one pass; only the returned window events are cloned.
    events
        .iter()
        .filter(|event| {
            event.created_at_epoch_ms >= lower_bound
                && event_matches_personal_kpi_selector(event, selector)
        })
        .cloned()
        .collect()
}

/// Select the same ordered personal-KPI window without copying large TokenBudgetEvent payloads.
/// The indices remain stable because this function preserves the original event-slice order.
pub(super) fn personal_kpi_window_event_indices_for_hours(
    events: &[TokenBudgetEvent],
    selector: Option<&PersonalKpiSelector>,
    now_epoch_ms: i64,
    hours: u64,
) -> Vec<usize> {
    let Some(selector) = selector else {
        return Vec::new();
    };
    let lower_bound = now_epoch_ms.saturating_sub((hours as i64).saturating_mul(3_600_000));
    events
        .iter()
        .enumerate()
        .filter(|(_, event)| {
            event.created_at_epoch_ms >= lower_bound
                && event_matches_personal_kpi_selector(event, selector)
        })
        .map(|(index, _)| index)
        .collect()
}

/// Return the start index of the rolling-window suffix in events already sorted by
/// created_at_epoch_ms. Unlike rolling_window_events_for_duration, this never clones events.
pub(super) fn rolling_window_start_index_for_sorted_events(
    events: &[TokenBudgetEvent],
    now_epoch_ms: i64,
    hours: i64,
) -> usize {
    let lower_bound = now_epoch_ms.saturating_sub(hours.saturating_mul(3_600_000));
    events.partition_point(|event| event.created_at_epoch_ms < lower_bound)
}

#[cfg(test)]
pub(super) fn rolling_window_events_for_duration(
    events: &[TokenBudgetEvent],
    now_epoch_ms: i64,
    hours: i64,
) -> Vec<TokenBudgetEvent> {
    let lower_bound = now_epoch_ms.saturating_sub(hours.saturating_mul(3_600_000));
    events
        .iter()
        .filter(|event| event.created_at_epoch_ms >= lower_bound)
        .cloned()
        .collect()
}
