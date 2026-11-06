use self::active_agent_support::PersonalKpiSelector;
use self::active_agent_support::{
    ACTIVE_AGENT_RECENT_THREAD_FALLBACK_MAX_AGE_MS, ACTIVE_AGENT_SECONDARY_LIMIT_WINDOW_HOURS,
    active_agent_limit_percent_text, current_workspace_personal_kpi_selector,
    preferred_personal_agent_kpi,
};
#[cfg(test)]
pub(crate) use self::agent_cycle_surfaces::latency_slice_breakdown;
pub(crate) use self::agent_cycle_surfaces::{
    AgentCycleEconomicsInput, baseline_strategy_breakdown, build_agent_cycle_economics,
    latency_slice_json, normalize_latency_state, percent_share, percentile_from_sorted,
    query_slice_breakdown, source_breakdown, temperature_slice_breakdown,
};
pub(crate) use self::client_limit_runtime::{
    build_client_live_meter_json, client_live_meter_with_exact_status_bar,
    collect_client_limit_hourly_burn_surface, collect_default_client_limit_hourly_burn_surface,
    collect_exact_client_limit_hourly_burn, collect_exact_client_limit_trend_analysis,
    discover_local_codex_app_server_executable, query_codex_app_server_rate_limits,
};
#[cfg(test)]
pub(crate) use self::client_limit_runtime::{
    client_limit_trend_direction, exact_client_limit_hourly_burn_value,
};
use self::client_meter_kpi::{
    damp_signed_kpi_percent_for_window_progress, preferred_active_agent_limit_surface,
    preferred_online_limit_surface, signed_kpi_classification,
};
pub(crate) use self::client_rate_limit_surfaces::*;
#[cfg(test)]
use self::context_pack_thread_bindings::merged_context_pack_thread_ids;
use self::context_pack_thread_bindings::{
    latest_working_state_context_pack_metadata, merged_context_pack_rollout_metadata,
    merged_context_pack_thread_ids_with_repo_fallback, repo_fallback_thread_ids_for_context_packs,
};
pub(crate) use self::dashboard_active_agents::collect_active_agent_live_budget_surface;
use self::dashboard_active_agents::user_visible_agent_activity_is_proof_runtime;
pub(crate) use self::dashboard_agent_scope_activity::{
    active_agent_thread_ids_from_activity, collect_agent_scope_activity,
    collect_agent_scope_activity_with_recent_client_threads,
};
#[cfg(test)]
use self::dashboard_assistant_scope::dashboard_assistant_scope_source_signature;
use self::dashboard_assistant_scope::{
    DashboardAssistantScopeDebug, dashboard_assistant_scope_debug_value,
    derive_dashboard_rollout_assistant_generation_scopes,
};
use self::dashboard_current_session_report::active_agent_budget_fields_from_thread_bound_snapshot;
pub(crate) use self::dashboard_current_session_report::{
    collect_dashboard_current_session_budget_report_with_thread_hint_and_base,
    collect_live_current_session_budget_guard,
};
pub(crate) use self::dashboard_event_cache_runtime::{
    bump_dashboard_live_turn_retrieval_invalidation, bump_dashboard_token_events_invalidation,
};
use self::dashboard_event_cache_runtime::{
    cached_dashboard_current_session_events, cached_dashboard_live_turn_retrieval,
    cached_dashboard_token_events, current_dashboard_live_turn_retrieval_invalidation_epoch_ms,
    current_dashboard_token_events_invalidation_epoch_ms, event_shadow_version_key,
    store_dashboard_current_session_events, store_dashboard_live_turn_retrieval,
    store_dashboard_token_events, update_cached_dashboard_token_events_summary,
};
#[cfg(test)]
use self::dashboard_event_cache_runtime::{
    dashboard_token_events_delta_limit, merge_dashboard_token_events,
};
use self::dashboard_event_caches::{
    DashboardCurrentSessionEventsCache, DashboardLiveTurnRetrievalCache, DashboardTokenEventsCache,
    load_shared_dashboard_current_session_events, load_shared_dashboard_live_turn_retrieval_cache,
    load_shared_dashboard_live_turn_retrieval_invalidation, load_shared_dashboard_token_events,
    load_shared_dashboard_token_events_invalidation, write_shared_dashboard_current_session_events,
    write_shared_dashboard_live_turn_retrieval_cache,
    write_shared_dashboard_live_turn_retrieval_invalidation,
    write_shared_dashboard_token_events_invalidation,
    write_shared_dashboard_token_events_with_raw_events,
};
use self::dashboard_exact_client_limits::{
    DashboardExactClientLimitsCache, dashboard_exact_client_rate_limits_resolution,
};
#[cfg(test)]
use self::dashboard_exact_client_limits::{
    best_effort_exact_client_limit_observation_from_result,
    load_shared_dashboard_exact_client_limits_cache,
    write_shared_dashboard_exact_client_limits_cache,
};
use self::dashboard_live_response_latency::{
    LiveResponseLatencySurfaceInput, annotate_live_response_latency_surface,
    build_live_response_latency_surface, current_workspace_live_response_scope,
    live_response_latency_surface_signature,
};
#[cfg(test)]
use self::dashboard_live_response_latency::{
    build_current_thread_live_file_hints, current_session_live_response_turns,
};
use self::dashboard_report_cache_support::{
    dashboard_precache_stage_ms_value, dashboard_report_cache_debug,
    dashboard_same_meter_sync_signature, dashboard_same_meter_sync_signature_from_event_refs,
    record_dashboard_precache_stage_ms, record_dashboard_stage_ms,
    should_run_dashboard_same_meter_sync,
};
#[cfg(test)]
use self::dashboard_report_cache_support::{
    dashboard_same_meter_sync_shared_cache_path, load_shared_dashboard_same_meter_sync_signature,
    write_shared_dashboard_same_meter_sync_signature,
};
use self::dashboard_report_core::{
    DashboardReportCache, DashboardReportSignatureComponents,
    DashboardReportSignatureComponentsInput, cached_dashboard_report_entry,
    dashboard_report_signature, dashboard_report_signature_components,
    refresh_dashboard_report_live_ages, store_dashboard_report,
};
use self::dashboard_report_surface::{
    DashboardReadOnlyStatementSurfaceInput, DashboardReadOnlyStatementSurfaces,
    build_dashboard_current_session_statement_preview,
    build_dashboard_read_only_statement_surfaces,
};
#[cfg(test)]
use self::dashboard_shared_hints::{
    PersistedActiveThreadHintCache, active_thread_hint_shared_cache_path,
};
use self::dashboard_shared_hints::{
    continuity_restore_observed_event_recently_recorded, load_shared_active_thread_hint,
    write_continuity_restore_observed_dedupe_cache,
};
use self::dashboard_statement_preview::{
    build_client_limit_boundary_review_surface, build_dashboard_statement_export_preview,
    build_dashboard_statement_preview, observed_whole_cycle_with_assistant_scope_tokens,
    verified_observed_whole_cycle_with_assistant_scope_tokens,
};
use self::personal_kpi_window::{
    default_agent_scope_label, normalize_token_event_agent_scope,
    personal_kpi_window_event_indices_for_hours, personal_kpi_window_events_for_hours,
    rolling_window_start_index_for_sorted_events,
};
pub use self::token_adjustments::{add_adjustment_entry, print_adjustment_registry};
pub(crate) use self::token_budget_models::*;
pub(crate) use self::token_budget_runtime_analytics::{
    answer_like_from_counts, build_event_payload, build_product_headline_with_target,
    current_epoch_ms, current_live_turn_full_turn_exact_pair, derive_baseline_strategy,
    derive_query_type, derive_traffic_class, event_to_json, excluded_event_code,
    include_traffic_class_in_report, is_answer_like_event, normalize_token_event_traffic_class,
    summarize_events, summarize_events_from_indices_where,
};
#[cfg(test)]
pub(crate) use self::token_budget_runtime_analytics::{
    build_product_headline, derive_quality_verdict, scope_same_meter_exact_pair,
};
#[cfg(test)]
pub(crate) use self::token_budget_runtime_contextual::working_state_retrieval_context_pack_is_live;
pub(crate) use self::token_budget_runtime_contextual::{
    apply_open_turn_pending_activity_surface, build_tokenizer, collect_naive_scope,
    continuity_profile_log, current_live_turn_context_pack_match_bounds,
    current_live_turn_context_pack_match_grace_ms, extract_query_terms, hex_sha256, json_i64,
    ledger_item_relative_path, live_turn_retrieval_context_pack_ids,
    load_agent_display_name_overrides_for_scopes, percent_from_signed,
    preferred_dashboard_thread_binding_hint_with_override,
    preferred_rollout_client_meter_observation, recent_client_thread_json_has_connected_model,
    recent_client_thread_record_has_connected_model,
    recent_thread_live_retrieval_context_pack_ids_after_turn, render_context_pack_prompt,
    render_naive_scope_prompt, shared_tokenizer,
};
pub(crate) use self::token_budget_runtime_dashboard::{
    collect_dashboard_report, collect_default_report,
};
use self::token_budget_runtime_event_flow::*;
pub(crate) use self::token_budget_runtime_event_flow::{
    attach_whole_cycle_observed_for_context_pack, attach_whole_cycle_observed_for_turn_group,
    attach_whole_cycle_observed_to_context_pack,
    attach_whole_cycle_observed_to_turn_group_with_thread_hint,
    collect_default_report_with_overrides, continuity_restore_observed_config,
    observe_cli_context_pack_tool_overhead, observe_context_pack_tool_overhead,
    observe_rollout_assistant_generation, preferred_dashboard_thread_binding_hint,
    prewarm_shared_tokenizer, record_context_pack_event, record_continuity_restore_observed_event,
    record_continuity_restore_observed_event_with_config, record_verify_benchmark_event,
    record_verify_context_pack_event,
};
pub(crate) use self::token_budget_runtime_maintenance::{
    TokenLedgerRepairRequest, print_client_limit_hourly_burn, print_client_limit_trend_analysis,
    print_contractual_sources, print_evidence_pack, print_report, print_statement_export_bundle,
    repair_token_ledger_events, reverify_legacy_live_events,
};
#[cfg(test)]
pub(crate) use self::token_budget_runtime_observed::apply_tool_overhead_observed_and_source_status;
use self::token_budget_runtime_observed::*;
pub(crate) use self::token_budget_runtime_observed::{
    build_continuity_restore_observed_event, count_cli_context_pack_output_overhead_tokens,
    count_tool_overhead_tokens, latest_token_budget_snapshots_for_context_packs,
    mcp_context_pack_tool_overhead_source_status,
};
#[cfg(test)]
pub(crate) use self::token_budget_runtime_reporting::live_turn_token_budget_events;
pub(crate) use self::token_budget_runtime_reporting::{
    build_current_live_turn_surface, collect_report, enrich_live_event_payload,
};
pub(crate) use self::token_budget_runtime_shared::DEFAULT_CLIENT_LIMIT_TREND_ANALYSIS_LOOKBACK_MINUTES;
use self::token_budget_runtime_shared::{
    ACTIVE_THREAD_HINT_MAX_AGE_MS, ACTIVE_THREAD_HINT_SHARED_CACHE_RELATIVE_PATH,
    ACTIVE_THREAD_HINT_SHARED_CACHE_VERSION, AGENT_CYCLE_TIMELINE_MAX_POINTS,
    ASSISTANT_GENERATION_TURN_MATCH_GRACE_MS, ASSISTANT_GENERATION_TURN_OBSERVED_SNAPSHOT_KIND,
    CLI_CONTEXT_PACK_TOOL_OVERHEAD_CONTRACT_VERSION,
    CLI_CONTEXT_PACK_TOOL_OVERHEAD_LEGACY_CONTRACT_VERSION,
    CLIENT_LIMIT_TREND_ANALYSIS_SNAPSHOT_KIND, CONFIG_RELATIVE_PATH,
    CONTINUITY_PRE_AMAI_BASELINE_STRATEGY,
    CONTINUITY_RESTORE_OBSERVED_DEDUPE_SHARED_CACHE_RELATIVE_PATH,
    CONTINUITY_RESTORE_OBSERVED_DEDUPE_SHARED_CACHE_VERSION,
    CONTINUITY_RESTORE_OBSERVED_DEDUPE_TTL_MS, CONTINUITY_SNAPSHOT_QUERY_LABEL,
    DASHBOARD_CURRENT_SESSION_EVENTS_CACHE,
    DASHBOARD_CURRENT_SESSION_EVENTS_SHARED_CACHE_RELATIVE_PATH,
    DASHBOARD_CURRENT_SESSION_EVENTS_SHARED_CACHE_VERSION,
    DASHBOARD_CURRENT_SESSION_RECENT_EVENTS_LIMIT, DASHBOARD_EXACT_CLIENT_LIMITS_CACHE,
    DASHBOARD_EXACT_CLIENT_LIMITS_SHARED_CACHE_RELATIVE_PATH,
    DASHBOARD_EXACT_CLIENT_LIMITS_SHARED_CACHE_VERSION,
    DASHBOARD_EXACT_CLIENT_LIMITS_SOURCE_TTL_MS, DASHBOARD_LIVE_TURN_RETRIEVAL_CACHE,
    DASHBOARD_LIVE_TURN_RETRIEVAL_INVALIDATION_SHARED_CACHE_RELATIVE_PATH,
    DASHBOARD_LIVE_TURN_RETRIEVAL_INVALIDATION_SHARED_CACHE_VERSION,
    DASHBOARD_LIVE_TURN_RETRIEVAL_SHARED_CACHE_RELATIVE_PATH,
    DASHBOARD_LIVE_TURN_RETRIEVAL_SHARED_CACHE_VERSION, DASHBOARD_ROLLOUT_OBSERVATION_CACHE,
    DASHBOARD_SAME_METER_SYNC_CACHE, DASHBOARD_SAME_METER_SYNC_SHARED_CACHE_RELATIVE_PATH,
    DASHBOARD_SAME_METER_SYNC_SHARED_CACHE_VERSION, DASHBOARD_TOKEN_EVENTS_CACHE,
    DASHBOARD_TOKEN_EVENTS_INVALIDATION_SHARED_CACHE_RELATIVE_PATH,
    DASHBOARD_TOKEN_EVENTS_INVALIDATION_SHARED_CACHE_VERSION,
    DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_LEGACY_VERSION,
    DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_RELATIVE_PATH, DASHBOARD_TOKEN_EVENTS_SHARED_CACHE_VERSION,
    DASHBOARD_WORKING_STATE_METADATA_CACHE, DEFAULT_CLIENT_LIMIT_HOURLY_BURN_MAX_LIVE_AGE_SECONDS,
    DEFAULT_CLIENT_LIMIT_HOURLY_BURN_MIN_HISTORY_SPAN_MINUTES,
    DEFAULT_CLIENT_LIMIT_HOURLY_BURN_WINDOW_MINUTES, EXACT_CLIENT_LIMIT_SAMPLE_SNAPSHOT_KIND,
    MAX_PUBLIC_SAVINGS_WINDOW_HOURS, MCP_CONTEXT_PACK_TOOL_OVERHEAD_CONTRACT_VERSION,
    THREAD_BOUND_BUDGET_SNAPSHOT_SHARED_CACHE_VERSION,
    THREAD_BOUND_SNAPSHOT_INVALIDATION_SHARED_CACHE_VERSION, TOKEN_BUDGET_CONFIG_CACHE,
    TOOL_OVERHEAD_SECONDARY_CONTEXT_PACK_MATCH_MAX_DELTA_MS,
};
#[cfg(test)]
pub(crate) use self::token_budget_runtime_support::dashboard_token_events_signature_from_summary;
use self::token_budget_runtime_support::*;
pub(crate) use self::token_budget_runtime_support::{
    active_same_meter_scope_event_refs, cached_dashboard_working_state_metadata,
    current_session_events, current_session_events_shared, dashboard_event_snapshot_kinds,
    dashboard_working_state_metadata_signature, ensure_nested_object, filter_context_pack_metadata,
    followup_event_key, followup_queries_related, load_config,
    load_dashboard_current_session_events, load_dashboard_token_events_shared,
    load_dashboard_token_events_with_summary_shared, load_events,
    matches_token_ledger_repair_selector, needs_live_reverification, parse_snapshot_event,
    reconcile_followup_recovery_owned, repair_legacy_token_event_payload, resolve_profile,
    resolve_session_id, reverify_live_event_payload, rewrite_token_ledger_source_kind_payload,
    store_dashboard_working_state_metadata, usage_backfill_status, usage_dedup_key,
    usage_excluded_reason_code, usage_lifecycle_status, usage_reporting_layer,
};
#[cfg(test)]
pub(crate) use self::token_budget_runtime_support::{
    active_same_meter_scope_events, apply_reverification_metadata,
    dashboard_token_events_signature, filter_cached_dashboard_token_events,
    filter_dashboard_token_events, filter_dashboard_token_events_owned,
    recent_current_session_slice_complete, reconcile_followup_recovery,
    suppress_shadowed_live_events,
};

use self::token_budget_contractual_surfaces::*;
