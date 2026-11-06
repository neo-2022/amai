use super::*;

pub(super) struct DashboardReadOnlyStatementSurfaces {
    pub(super) current_session_statement_preview: Value,
    pub(super) rolling_window_statement_preview: Value,
    pub(super) lifetime_statement_preview: Value,
    pub(super) current_session_statement_export_preview: Value,
    pub(super) rolling_window_statement_export_preview: Value,
    pub(super) lifetime_statement_export_preview: Value,
    pub(super) headline_summary: Value,
}

pub(super) fn build_dashboard_current_session_statement_preview(
    current_session_summary: &Value,
    session_events: &[TokenBudgetEvent],
    contract: &TokenBudgetContractConfig,
    rollout_observations: &[codex_threads::RolloutAssistantGenerationObservation],
    current_session_assistant_scope: Option<&AssistantGenerationScopeObservation>,
) -> Value {
    build_dashboard_statement_preview(
        "current_session",
        "текущая сессия",
        current_session_summary,
        session_events,
        contract,
        rollout_observations,
        current_session_assistant_scope,
    )
}

pub(super) struct DashboardReadOnlyStatementSurfaceInput<'a> {
    pub(super) profile: &'a ResolvedProfile,
    pub(super) contract: &'a TokenBudgetContractConfig,
    pub(super) rollout_observations: &'a [codex_threads::RolloutAssistantGenerationObservation],
    pub(super) current_session_summary: &'a Value,
    pub(super) session_events: &'a [TokenBudgetEvent],
    pub(super) current_session_assistant_scope: Option<&'a AssistantGenerationScopeObservation>,
    pub(super) rolling_window_summary: &'a Value,
    pub(super) rolling_window_events: &'a [TokenBudgetEvent],
    pub(super) rolling_window_assistant_scope: Option<&'a AssistantGenerationScopeObservation>,
    pub(super) lifetime_summary: &'a Value,
    pub(super) lifetime_events: &'a [TokenBudgetEvent],
    pub(super) lifetime_assistant_scope: Option<&'a AssistantGenerationScopeObservation>,
    pub(super) client_budget_target_percent: u64,
}

pub(super) fn build_dashboard_read_only_statement_surfaces(
    input: DashboardReadOnlyStatementSurfaceInput<'_>,
) -> DashboardReadOnlyStatementSurfaces {
    let DashboardReadOnlyStatementSurfaceInput {
        profile,
        contract,
        rollout_observations,
        current_session_summary,
        session_events,
        current_session_assistant_scope,
        rolling_window_summary,
        rolling_window_events,
        rolling_window_assistant_scope,
        lifetime_summary,
        lifetime_events,
        lifetime_assistant_scope,
        client_budget_target_percent,
    } = input;
    let current_session_statement_preview = build_dashboard_current_session_statement_preview(
        current_session_summary,
        session_events,
        contract,
        rollout_observations,
        current_session_assistant_scope,
    );
    let rolling_window_statement_preview = if profile.rolling_window_hours.is_some() {
        build_dashboard_statement_preview(
            "rolling_window",
            &format!("окно {}", profile.display_name),
            rolling_window_summary,
            rolling_window_events,
            contract,
            rollout_observations,
            rolling_window_assistant_scope,
        )
    } else {
        Value::Null
    };
    let lifetime_statement_preview = build_dashboard_statement_preview(
        "lifetime",
        "всё время записи",
        lifetime_summary,
        lifetime_events,
        contract,
        rollout_observations,
        lifetime_assistant_scope,
    );
    let current_session_statement_export_preview =
        build_dashboard_statement_export_preview(&current_session_statement_preview, contract);
    let rolling_window_statement_export_preview = if profile.rolling_window_hours.is_some() {
        build_dashboard_statement_export_preview(&rolling_window_statement_preview, contract)
    } else {
        Value::Null
    };
    let lifetime_statement_export_preview =
        build_dashboard_statement_export_preview(&lifetime_statement_preview, contract);
    let headline_boundary = if profile.rolling_window_hours.is_some() {
        build_client_limit_boundary_review_surface(&rolling_window_statement_preview)
    } else {
        build_client_limit_boundary_review_surface(&lifetime_statement_preview)
    };
    let headline_summary = if profile.rolling_window_hours.is_some() {
        build_product_headline_with_target(
            rolling_window_summary,
            &format!("окно {}", profile.display_name),
            Some(&headline_boundary),
            client_budget_target_percent,
        )
    } else {
        build_product_headline_with_target(
            lifetime_summary,
            "всё время записи",
            Some(&headline_boundary),
            client_budget_target_percent,
        )
    };
    DashboardReadOnlyStatementSurfaces {
        current_session_statement_preview,
        rolling_window_statement_preview,
        lifetime_statement_preview,
        current_session_statement_export_preview,
        rolling_window_statement_export_preview,
        lifetime_statement_export_preview,
        headline_summary,
    }
}
