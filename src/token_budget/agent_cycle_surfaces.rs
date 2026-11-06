use super::*;

pub(crate) struct AgentCycleEconomicsInput<'a> {
    pub(crate) measurement: &'a MeasurementConfig,
    pub(crate) contract: &'a TokenBudgetContractConfig,
    pub(crate) now_epoch_ms: i64,
    pub(crate) current_session_events: &'a [TokenBudgetEvent],
    pub(crate) rolling_window_events: Option<&'a [TokenBudgetEvent]>,
    pub(crate) lifetime_events: &'a [TokenBudgetEvent],
    pub(crate) rolling_window_label: &'a str,
    pub(crate) rollout_observations: &'a [codex_threads::RolloutAssistantGenerationObservation],
    pub(crate) current_session_assistant_scope: &'a AssistantGenerationScopeObservation,
    pub(crate) rolling_window_assistant_scope: Option<&'a AssistantGenerationScopeObservation>,
    pub(crate) lifetime_assistant_scope: Option<&'a AssistantGenerationScopeObservation>,
}

pub(crate) fn build_agent_cycle_economics(input: AgentCycleEconomicsInput<'_>) -> Value {
    let AgentCycleEconomicsInput {
        measurement,
        contract,
        now_epoch_ms,
        current_session_events,
        rolling_window_events,
        lifetime_events,
        rolling_window_label,
        rollout_observations,
        current_session_assistant_scope,
        rolling_window_assistant_scope,
        lifetime_assistant_scope,
    } = input;
    json!({
        "model_version": contract.agent_cycle_model_version.clone(),
        "status": "partial_lower_bound",
        "contract": {
            "scope": "lower_bound_whole_agent_cycle",
            "status": "partial_lower_bound",
            "billing_mode": contract.billing_mode.clone(),
            "coverage_model_version": contract.coverage_model_version.clone(),
            "metering_freshness_model_version": contract.metering_freshness_model_version.clone(),
            "billing_policy_version": contract.billing_policy_version.clone(),
            "client_limit_meter_alignment": {
                "model_version": contract.client_limit_meter_alignment_version.clone(),
                "baseline_equivalence_model_version": contract
                    .client_limit_baseline_equivalence_version
                    .clone(),
                "strict_meter_slice_model_version": contract
                    .client_limit_strict_meter_slice_version
                    .clone(),
                "explicit_boundary_surface_model_version": contract
                    .client_limit_explicit_boundary_surface_version
                    .clone(),
                "continuity_boundary_rollup_model_version": contract
                    .client_limit_continuity_boundary_rollup_version
                    .clone(),
                "pre_amai_baseline_source_model_version": contract
                    .client_limit_pre_amai_baseline_source_version
                    .clone(),
                "frozen_gap_review_surface_model_version": contract
                    .client_limit_frozen_gap_review_surface_version
                    .clone(),
                "alignment_state": "partial_lower_bound_not_meter_equivalent",
                "same_meter_as_client_limit": false,
                "measured_components": [
                    "retrieval_payload",
                    "followup_recovery"
                ],
                "partially_measured_components": [],
                "observable_components": [
                    "client_prompt",
                    "assistant_generation",
                    "tool_overhead_outside_retrieval",
                    "continuity_restore_outside_retrieval"
                ],
                "missing_components": [
                    "client_prompt",
                    "assistant_generation",
                    "tool_overhead_outside_retrieval",
                    "continuity_restore_outside_retrieval"
                ],
                "blocking_reasons": [
                    "client_prompt_unmeasured",
                    "assistant_generation_unmeasured",
                    "tool_overhead_outside_retrieval_unmeasured",
                    "continuity_restore_outside_retrieval_unmeasured"
                ],
                "note": "Даже при высокой measured lower bound current meter ещё не эквивалентен полному клиентскому лимиту сессии. Whole-cycle observed components можно materialize-ить по мере появления event-level evidence, но same-meter claim запрещён раньше baseline-equivalent semantics."
            },
            "rate_card_version": contract.rate_card_version.clone(),
            "currency_profile": contract.currency_profile.clone(),
            "settlement_status": contract.settlement_status.clone(),
            "summary": "Это не весь токеновый бюджет клиента, а подтверждённая нижняя граница полного агентного цикла.",
            "measured_components": [
                {
                    "code": "retrieval_payload",
                    "label": "Контекст, который Amai реально вернул"
                },
                {
                    "code": "followup_recovery",
                    "label": "Доуточнения после неполного ответа, которые уже видно в ledger"
                }
            ],
            "missing_components": [
                {
                    "code": "client_prompt",
                    "label": "Токены исходного запроса клиента"
                },
                {
                    "code": "assistant_generation",
                    "label": "Токены генерации итогового ответа"
                },
                {
                    "code": "tool_overhead_outside_retrieval",
                    "label": "Tool-step и orchestration вне retrieval-контура"
                },
                {
                    "code": "continuity_restore_outside_retrieval",
                    "label": "Восстановление continuity, если оно прошло вне token-ledger retrieval-событий"
                }
            ],
            "reporting_layers": {
                "billable": {
                    "status": "disabled_report_only",
                    "note": "Пока billing policy работает только в report-only режиме, подтверждённая нижняя граница не используется как money-facing начисление."
                },
                "measured_non_billable": {
                    "status": "active",
                    "note": "Подтверждённые live lower-bound измерения уже видны и пригодны для анализа, но ещё не являются contractual billing amount."
                },
                "unmeasured": {
                    "status": "active",
                    "note": "Полный agent-cycle ещё не покрыт: missing components перечислены отдельно и не маскируются под измеренную экономию."
                }
            },
            "note": "Линия 'без Amai' здесь пока означает измеренный baseline retrieval-части цикла, а линия 'с Amai' — retrieval плюс уже зафиксированные доуточнения. Это честная нижняя граница, а не полная стоимость всей агентной сессии."
        },
        "chart_contract": {
            "timeline_type": "event_cumulative",
            "x_axis": "timestamp_epoch_ms",
            "y_axes": [
                "without_amai_measured_tokens",
                "with_amai_measured_tokens",
                "measured_saved_tokens"
            ],
            "series": [
                "all_live_timeline",
                "verified_live_timeline"
            ],
            "point_limit": AGENT_CYCLE_TIMELINE_MAX_POINTS
        },
        "current_session": build_agent_cycle_scope(AgentCycleScopeInput {
            measurement,
            contract,
            now_epoch_ms,
            scope_code: "current_session",
            scope_label: "текущая сессия",
            events: current_session_events,
            max_points: AGENT_CYCLE_TIMELINE_MAX_POINTS / 2,
            rollout_observations,
            assistant_scope: materialized_assistant_scope(current_session_assistant_scope),
        }),
        "rolling_window": rolling_window_events
            .map(|events| {
                build_agent_cycle_scope(AgentCycleScopeInput {
                    measurement,
                    contract,
                    now_epoch_ms,
                    scope_code: "rolling_window",
                    scope_label: &format!("окно {}", rolling_window_label),
                    events,
                    max_points: AGENT_CYCLE_TIMELINE_MAX_POINTS,
                    rollout_observations,
                    assistant_scope: rolling_window_assistant_scope,
                })
            })
            .unwrap_or(Value::Null),
        "lifetime": build_agent_cycle_scope(AgentCycleScopeInput {
            measurement,
            contract,
            now_epoch_ms,
            scope_code: "lifetime",
            scope_label: "всё время записи",
            events: lifetime_events,
            max_points: AGENT_CYCLE_TIMELINE_MAX_POINTS,
            rollout_observations,
            assistant_scope: lifetime_assistant_scope,
        }),
    })
}

struct AgentCycleScopeInput<'a> {
    measurement: &'a MeasurementConfig,
    contract: &'a TokenBudgetContractConfig,
    now_epoch_ms: i64,
    scope_code: &'a str,
    scope_label: &'a str,
    events: &'a [TokenBudgetEvent],
    max_points: usize,
    rollout_observations: &'a [codex_threads::RolloutAssistantGenerationObservation],
    assistant_scope: Option<&'a AssistantGenerationScopeObservation>,
}

fn build_agent_cycle_scope(input: AgentCycleScopeInput<'_>) -> Value {
    let AgentCycleScopeInput {
        measurement,
        contract,
        now_epoch_ms,
        scope_code,
        scope_label,
        events,
        max_points,
        rollout_observations,
        assistant_scope,
    } = input;
    // Scan the canonical source slice by borrowed predicate. Do not clone every live event just
    // to calculate this scope's metrics; the exact selected rows are consumed through repeated
    // passes by the summarizer and meter-alignment helpers.
    let is_live = |event: &TokenBudgetEvent| event.traffic_class == "live";
    let summary = super::token_budget_runtime_analytics::summarize_events_where(
        events,
        now_epoch_ms,
        measurement,
        contract,
        is_live,
    );
    let with_amai_measured_tokens = summary["total_context_tokens"]
        .as_u64()
        .unwrap_or(0)
        .saturating_add(summary["total_recovery_tokens"].as_u64().unwrap_or(0));
    let verified_with_amai_measured_tokens = summary["verified_delivered_tokens"]
        .as_u64()
        .unwrap_or(0)
        .saturating_add(summary["verified_recovery_tokens"].as_u64().unwrap_or(0));
    let observed_whole_cycle_with_amai_tokens =
        observed_whole_cycle_with_assistant_scope_tokens(&summary, assistant_scope)
            .unwrap_or(with_amai_measured_tokens);
    let verified_observed_whole_cycle_with_amai_tokens =
        verified_observed_whole_cycle_with_assistant_scope_tokens(&summary, assistant_scope)
            .unwrap_or(verified_with_amai_measured_tokens);
    let verified_share_pct = percent_share(
        summary["counted_events"].as_u64().unwrap_or(0),
        summary["events_total"].as_u64().unwrap_or(0),
    );
    let client_limit_meter_alignment =
        normalize_agent_cycle_client_limit_meter_alignment(build_client_limit_meter_alignment(
            contract,
            "agent_cycle_scope",
            &summary,
            Some(events),
            Some(rollout_observations),
            assistant_scope,
        ));
    json!({
        "scope_code": scope_code,
        "scope_label": scope_label,
        "status": "partial_lower_bound",
        "events_total": summary["events_total"].as_u64().unwrap_or(0),
        "counted_events": summary["counted_events"].as_u64().unwrap_or(0),
        "excluded_events_count": summary["excluded_events_count"].as_u64().unwrap_or(0),
        "coverage": summary["coverage"].clone(),
        "excluded_breakdown": summary["excluded_breakdown"].clone(),
        "client_limit_meter_alignment": client_limit_meter_alignment,
        "observed_client_prompt_tokens": summary["observed_client_prompt_tokens"].clone(),
        "observed_assistant_generation_tokens": Value::from(
            assistant_scope
                .map(|scope| scope.observed_tokens)
                .unwrap_or_else(|| summary["observed_assistant_generation_tokens"].as_u64().unwrap_or(0))
        ),
        "observed_tool_overhead_tokens": summary["observed_tool_overhead_tokens"].clone(),
        "observed_continuity_restore_tokens": summary["observed_continuity_restore_tokens"].clone(),
        "verified_share_pct": verified_share_pct,
        "without_amai_measured_tokens": summary["total_naive_tokens"].as_u64().unwrap_or(0),
        "with_amai_measured_tokens": with_amai_measured_tokens,
        "observed_whole_cycle_with_amai_tokens": observed_whole_cycle_with_amai_tokens,
        "measured_saved_tokens": summary["total_effective_saved_tokens"].as_i64().unwrap_or(0),
        "measured_saved_pct": summary["effective_savings_pct"].as_f64().unwrap_or(0.0),
        "verified_without_amai_measured_tokens": summary["verified_baseline_tokens"].as_u64().unwrap_or(0),
        "verified_with_amai_measured_tokens": verified_with_amai_measured_tokens,
        "verified_observed_whole_cycle_with_amai_tokens": verified_observed_whole_cycle_with_amai_tokens,
        "verified_measured_saved_tokens": summary["verified_effective_saved_tokens"].as_i64().unwrap_or(0),
        "verified_measured_saved_pct": summary["verified_effective_savings_pct"].as_f64().unwrap_or(0.0),
        "answer_like_counted_events": summary["answer_like_counted_events"].as_u64().unwrap_or(0),
        "answer_like_rate": summary["answer_like_rate"].as_f64().unwrap_or(0.0),
        "started_at_epoch_ms": summary["started_at_epoch_ms"].clone(),
        "ended_at_epoch_ms": summary["ended_at_epoch_ms"].clone(),
        "all_live_timeline": build_agent_cycle_timeline(events, true, false, max_points),
        "verified_live_timeline": build_agent_cycle_timeline(events, true, true, max_points),
    })
}

fn normalize_agent_cycle_client_limit_meter_alignment(mut alignment: Value) -> Value {
    let Some(component_semantics) = alignment["baseline_equivalence"]["component_semantics"]
        .as_array()
        .cloned()
    else {
        return alignment;
    };
    let assistant_component = component_semantics
        .iter()
        .find(|component| component["code"].as_str() == Some("assistant_generation"));
    let assistant_passthrough = assistant_component.is_some_and(|component| {
        component["baseline_semantics_state"].as_str() == Some("observed_tokens_passthrough")
            && component["baseline_measured_tokens"].as_u64().unwrap_or(0) > 0
    });
    let assistant_missing = assistant_component.is_some_and(|component| {
        component["baseline_measured_tokens"].is_null()
            && component["observed_tokens"].as_u64().unwrap_or(0) > 0
    });
    if !assistant_passthrough && !assistant_missing {
        return alignment;
    }

    let countable_codes: &[&str] = if assistant_missing {
        &["client_prompt"]
    } else {
        &["client_prompt", "tool_overhead_outside_retrieval"]
    };
    let measured_component_codes = ["client_prompt", "tool_overhead_outside_retrieval"];
    let measured_components = component_semantics
        .iter()
        .filter(|component| {
            component["code"]
                .as_str()
                .is_some_and(|code| measured_component_codes.contains(&code))
        })
        .filter_map(|component| {
            component["baseline_measured_tokens"]
                .as_u64()
                .filter(|tokens| *tokens > 0)
                .and(component["code"].as_str().map(ToOwned::to_owned))
        })
        .collect::<Vec<_>>();
    let measured_baseline_tokens_lower_bound = component_semantics
        .iter()
        .filter(|component| {
            component["code"]
                .as_str()
                .is_some_and(|code| countable_codes.contains(&code))
        })
        .filter_map(|component| component["baseline_measured_tokens"].as_u64())
        .sum::<u64>();
    let mut missing_components = alignment["baseline_equivalence"]["missing_baseline_components"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| value.as_str().map(ToOwned::to_owned))
        .collect::<Vec<_>>();
    if !missing_components
        .iter()
        .any(|code| code == "assistant_generation")
    {
        missing_components.push("assistant_generation".to_string());
    }

    if let Some(root) = alignment["baseline_equivalence"].as_object_mut() {
        root.insert(
            "measured_baseline_components".to_string(),
            json!(measured_components.clone()),
        );
        root.insert(
            "missing_baseline_components".to_string(),
            json!(missing_components),
        );
        root.insert(
            "measured_baseline_tokens_lower_bound".to_string(),
            json!(measured_baseline_tokens_lower_bound),
        );
        root.insert(
            "state".to_string(),
            json!("baseline_component_semantics_partial"),
        );
    }
    if let Some(root) = alignment["strict_client_meter_slice"].as_object_mut() {
        root.insert(
            "lower_bound_tokens".to_string(),
            json!(measured_baseline_tokens_lower_bound),
        );
        root.insert(
            "measured_baseline_tokens_lower_bound".to_string(),
            json!(measured_baseline_tokens_lower_bound),
        );
        root.insert("components".to_string(), json!(measured_components));
    }
    alignment
}

pub(super) fn build_agent_cycle_timeline(
    events: &[TokenBudgetEvent],
    live_only: bool,
    verified_only: bool,
    max_points: usize,
) -> Value {
    let eligible = |event: &&TokenBudgetEvent| {
        (!live_only || event.traffic_class == "live") && (!verified_only || event.quality_ok)
    };
    let eligible_len = events.iter().filter(eligible).count();
    if eligible_len == 0 {
        return Value::Array(Vec::new());
    }

    // Keep the exact legacy selection formula, but calculate selected ordinals before the
    // cumulative pass. This avoids both the all-event Vec<&TokenBudgetEvent> and the complete
    // Vec<Value> that was previously built only to be downsampled to 128/256 points.
    let selected_ordinals = if eligible_len <= max_points || max_points < 2 {
        None
    } else {
        let last_index = eligible_len - 1;
        let step = last_index as f64 / (max_points - 1) as f64;
        let mut selected = Vec::with_capacity(max_points);
        let mut last_taken = None::<usize>;
        for bucket in 0..max_points {
            let index = if bucket == max_points - 1 {
                last_index
            } else {
                (bucket as f64 * step).round() as usize
            }
            .min(last_index);
            if last_taken == Some(index) {
                continue;
            }
            selected.push(index);
            last_taken = Some(index);
        }
        if last_taken != Some(last_index) {
            selected.push(last_index);
        }
        Some(selected)
    };

    let output_capacity = selected_ordinals
        .as_ref()
        .map_or(eligible_len, |indices| indices.len());
    let mut points = Vec::with_capacity(output_capacity);
    let mut without_amai_cumulative = 0_u64;
    let mut with_amai_cumulative = 0_u64;
    let mut eligible_index = 0_usize;
    for event in events.iter().filter(eligible) {
        without_amai_cumulative = without_amai_cumulative.saturating_add(event.naive_tokens);
        with_amai_cumulative = with_amai_cumulative
            .saturating_add(event.context_tokens)
            .saturating_add(event.recovery_tokens);

        if selected_ordinals
            .as_ref()
            .is_none_or(|indices| indices.binary_search(&eligible_index).is_ok())
        {
            let measured_saved_tokens =
                without_amai_cumulative as i64 - with_amai_cumulative as i64;
            points.push(json!({
                "point_index": eligible_index + 1,
                "timestamp_epoch_ms": event.created_at_epoch_ms,
                "event_id": event.event_id,
                "query_type": event.query_type,
                "cold_warm_state": event.cold_warm_state,
                "answer_like": is_answer_like_event(event),
                "without_amai_measured_tokens": without_amai_cumulative,
                "with_amai_measured_tokens": with_amai_cumulative,
                "measured_saved_tokens": measured_saved_tokens,
                "measured_saved_pct": percent_from_signed(measured_saved_tokens, without_amai_cumulative),
            }));
        }
        eligible_index += 1;
    }
    Value::Array(points)
}

pub(crate) fn percent_share(part: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        part as f64 * 100.0 / total as f64
    }
}

pub(crate) fn source_breakdown(
    events: &[TokenBudgetEvent],
    measurement: &MeasurementConfig,
    contract: &TokenBudgetContractConfig,
) -> Value {
    // Keep only one lightweight key set up front; materialize one bucket at a time. The old
    // grouped BTreeMap held a second full TokenBudgetEvent copy for every source during the
    // entire breakdown calculation, overlapping the authoritative full-history vector.
    let mut grouped = BTreeMap::<&str, Vec<usize>>::new();
    for (index, event) in events.iter().enumerate() {
        grouped
            .entry(event.source_kind.as_str())
            .or_default()
            .push(index);
    }
    Value::Array(
        grouped
            .into_iter()
            .map(|(source_kind, indices)| {
                let now_epoch_ms = indices
                    .last()
                    .map(|index| events[*index].created_at_epoch_ms)
                    .unwrap_or_default();
                let summary =
                    super::token_budget_runtime_analytics::summarize_events_from_indices_where(
                        events,
                        &indices,
                        now_epoch_ms,
                        measurement,
                        contract,
                        |_| true,
                    );
                json!({ "source_kind": source_kind, "summary": summary })
            })
            .collect(),
    )
}

pub(crate) fn query_slice_breakdown(
    events: &[TokenBudgetEvent],
    measurement: &MeasurementConfig,
    contract: &TokenBudgetContractConfig,
) -> Value {
    let mut grouped = BTreeMap::<&str, Vec<usize>>::new();
    for (index, event) in events.iter().enumerate() {
        grouped
            .entry(event.query_type.as_str())
            .or_default()
            .push(index);
    }
    Value::Array(
        grouped
            .into_iter()
            .map(|(query_type, indices)| {
                let now_epoch_ms = indices
                    .last()
                    .map(|index| events[*index].created_at_epoch_ms)
                    .unwrap_or_default();
                let summary =
                    super::token_budget_runtime_analytics::summarize_events_from_indices_where(
                        events,
                        &indices,
                        now_epoch_ms,
                        measurement,
                        contract,
                        |_| true,
                    );
                json!({
                    "query_type": query_type,
                    "events_count": summary["events_count"],
                    "counted_events": summary["counted_events"],
                    "task_success_like_counted_events": summary["task_success_like_counted_events"],
                    "answer_like_counted_events": summary["answer_like_counted_events"],
                    "verified_effective_savings_pct": summary["verified_effective_savings_pct"],
                    "verified_task_like_savings_pct": summary["verified_task_like_savings_pct"],
                    "verified_answer_like_savings_pct": summary["verified_answer_like_savings_pct"],
                    "quality_ok_rate": summary["quality_ok_rate"],
                    "task_success_like_rate": summary["task_success_like_rate"],
                    "answer_like_rate": summary["answer_like_rate"],
                    "fallback_rate": summary["fallback_rate"],
                    "sample_count": summary["sample_count"],
                    "current_latency_ms": summary["current_latency_ms"],
                    "p50_latency_ms": summary["p50_latency_ms"],
                    "p95_latency_ms": summary["p95_latency_ms"],
                    "p99_latency_ms": summary["p99_latency_ms"],
                    "max_latency_ms": summary["max_latency_ms"],
                })
            })
            .collect(),
    )
}

pub(crate) fn baseline_strategy_breakdown(
    events: &[TokenBudgetEvent],
    measurement: &MeasurementConfig,
    contract: &TokenBudgetContractConfig,
) -> Value {
    let allowed = allowed_baseline_classes()
        .into_iter()
        .collect::<HashSet<_>>();
    let mut grouped = BTreeMap::<&str, Vec<usize>>::new();
    for (index, event) in events.iter().enumerate() {
        grouped
            .entry(event.baseline_strategy.as_str())
            .or_default()
            .push(index);
    }
    Value::Array(
        grouped
            .into_iter()
            .map(|(baseline_strategy, indices)| {
                let now_epoch_ms = indices
                    .last()
                    .map(|index| events[*index].created_at_epoch_ms)
                    .unwrap_or_default();
                let summary =
                    super::token_budget_runtime_analytics::summarize_events_from_indices_where(
                        events,
                        &indices,
                        now_epoch_ms,
                        measurement,
                        contract,
                        |_| true,
                    );
                json!({
                    "baseline_strategy": baseline_strategy,
                    "allowed_class": allowed.contains(baseline_strategy),
                    "events_count": summary["events_count"],
                    "counted_events": summary["counted_events"],
                    "verified_effective_savings_pct": summary["verified_effective_savings_pct"],
                    "quality_ok_rate": summary["quality_ok_rate"],
                    "coverage": summary["coverage"],
                })
            })
            .collect(),
    )
}

pub(crate) fn temperature_slice_breakdown(
    events: &[TokenBudgetEvent],
    measurement: &MeasurementConfig,
    contract: &TokenBudgetContractConfig,
) -> Value {
    let mut grouped = BTreeMap::<&str, Vec<usize>>::new();
    for (index, event) in events.iter().enumerate() {
        grouped
            .entry(event.cold_warm_state.as_str())
            .or_default()
            .push(index);
    }
    Value::Array(
        grouped
            .into_iter()
            .map(|(state, indices)| {
                let now_epoch_ms = indices
                    .last()
                    .map(|index| events[*index].created_at_epoch_ms)
                    .unwrap_or_default();
                let summary =
                    super::token_budget_runtime_analytics::summarize_events_from_indices_where(
                        events,
                        &indices,
                        now_epoch_ms,
                        measurement,
                        contract,
                        |_| true,
                    );
                json!({
                    "state": state,
                    "events_count": summary["events_count"],
                    "counted_events": summary["counted_events"],
                    "verified_effective_savings_pct": summary["verified_effective_savings_pct"],
                    "median_recovery_tokens": summary["median_recovery_tokens"],
                    "sample_count": summary["sample_count"],
                    "current_latency_ms": summary["current_latency_ms"],
                    "p50_latency_ms": summary["p50_latency_ms"],
                    "p95_latency_ms": summary["p95_latency_ms"],
                    "p99_latency_ms": summary["p99_latency_ms"],
                    "max_latency_ms": summary["max_latency_ms"],
                })
            })
            .collect(),
    )
}

#[cfg(test)]
pub(crate) fn latency_slice_breakdown(events: &[TokenBudgetEvent]) -> Value {
    latency_slice_breakdown_where(events, &|_| true)
}

#[cfg(test)]
pub(crate) fn latency_slice_breakdown_where<F>(events: &[TokenBudgetEvent], include: &F) -> Value
where
    F: Fn(&TokenBudgetEvent) -> bool,
{
    latency_slice_breakdown_from_iter(|| events.iter(), include)
}

pub(crate) fn latency_slice_breakdown_from_iter<'a, F, Make, I>(
    mut iter_events: Make,
    include: &F,
) -> Value
where
    F: Fn(&TokenBudgetEvent) -> bool,
    Make: FnMut() -> I,
    I: Iterator<Item = &'a TokenBudgetEvent>,
{
    let active_live_origin = [
        "context_pack_token_budget_v13",
        "context_pack_token_budget_v12",
        "context_pack_token_budget_v11",
        "context_pack_token_budget_v10",
        "context_pack_token_budget_v9",
        "context_pack_token_budget_v8",
        "context_pack_token_budget_v7",
        "context_pack_token_budget_v6",
        "context_pack_token_budget_v5",
        "context_pack_token_budget_v4",
        "context_pack_token_budget_v3",
        "context_pack_token_budget_v2",
    ]
    .into_iter()
    .find(|origin| {
        iter_events().any(|event| {
            include(event)
                && event.measurement_scope == "retrieval_lower_bound"
                && event.payload_origin == *origin
        })
    });
    // Keep one numeric value per normalized state. The old "mixed" vector contained all
    // eligible values plus a second copy of every value whose normalized state was also mixed.
    // Compute that aggregate by merging these sorted buckets with weight 2 for the mixed bucket.
    let mut grouped = BTreeMap::<&'static str, Vec<f64>>::new();
    // Source ordinals are needed only for signed-zero samples. Other equal finite f64 values
    // have identical representations, so their cross-bucket ordering cannot change JSON output.
    // Keeping this sparse sidecar preserves legacy stable ties without one usize per latency.
    let mut zero_source_ordinals = BTreeMap::<&'static str, Vec<usize>>::new();
    let mut current_latency = BTreeMap::<&'static str, f64>::new();

    for (source_ordinal, event) in iter_events()
        .enumerate()
        .filter(|(_, event)| include(*event))
    {
        if event.measurement_scope != "retrieval_lower_bound" {
            continue;
        }
        if event.traffic_class == "live" && !event.quality_ok {
            continue;
        }
        if event.traffic_class == "live"
            && active_live_origin.is_some()
            && Some(event.payload_origin.as_str()) != active_live_origin
        {
            continue;
        }
        if !event.latency_ms.is_finite() {
            continue;
        }

        let state = normalize_latency_state(&event.cold_warm_state);
        if event.latency_ms == 0.0 {
            zero_source_ordinals
                .entry(state)
                .or_default()
                .push(source_ordinal);
        }
        grouped.entry(state).or_default().push(event.latency_ms);
        current_latency.insert(state, event.latency_ms);
        // The aggregate mixed latency is the last eligible event, regardless of normalized state.
        current_latency.insert("mixed", event.latency_ms);
    }
    for values in grouped.values_mut() {
        // Stable sort matches the old slice::sort_by ordering for equal values inside a state.
        values.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    }

    let groups = grouped
        .iter()
        .map(|(state, values)| {
            let zero_start = values.iter().position(|value| *value == 0.0);
            let zero_ordinals = zero_source_ordinals
                .get(state)
                .map(Vec::as_slice)
                .unwrap_or_default();
            (*state, values.as_slice(), zero_start, zero_ordinals)
        })
        .collect::<Vec<_>>();
    let order = ["mixed", "hot", "cold", "benchmark"];
    let mut slices = Vec::new();
    if let Some((sample_count, p50, p95, p99, max_latency)) = merged_mixed_latency_stats(&groups) {
        slices.push(latency_slice_json_with_stats(
            "mixed",
            current_latency.get("mixed").copied().unwrap_or_default(),
            sample_count,
            p50,
            p95,
            p99,
            max_latency,
        ));
    }
    for state in ["hot", "cold", "benchmark"] {
        if let Some(values) = grouped.get(state) {
            slices.push(latency_slice_json_sorted(
                state,
                current_latency.get(state).copied().unwrap_or_default(),
                values,
            ));
        }
    }
    for (state, values) in &grouped {
        if order.contains(state) {
            continue;
        }
        slices.push(latency_slice_json_sorted(
            state,
            current_latency.get(state).copied().unwrap_or_default(),
            values,
        ));
    }
    Value::Array(slices)
}

/// Returns statistics for the exact historical "mixed" multiset without materializing another
/// Vec<f64>. Each sorted state bucket contributes once; the normalized "mixed" bucket contributes
/// twice, matching the legacy implementation which pushed into aggregate and state under one key.
fn merged_mixed_latency_stats(
    groups: &[(&str, &[f64], Option<usize>, &[usize])],
) -> Option<(usize, f64, f64, f64, f64)> {
    let mixed_bucket_len = groups
        .iter()
        .find(|(state, _, _, _)| *state == "mixed")
        .map(|(_, values, _, _)| values.len())
        .unwrap_or(0);
    let sample_count = groups
        .iter()
        .map(|(_, values, _, _)| values.len())
        .sum::<usize>()
        .saturating_add(mixed_bucket_len);
    if sample_count == 0 {
        return None;
    }

    let last_index = sample_count - 1;
    let ranks = [
        ((last_index as f64) * 0.50).ceil() as usize,
        ((last_index as f64) * 0.95).ceil() as usize,
        ((last_index as f64) * 0.99).ceil() as usize,
    ];
    let mut percentile_values = [None; 3];
    let mut positions = vec![0_usize; groups.len()];
    let mut logical_index = 0_usize;
    let mut last_value = 0.0_f64;
    while logical_index < sample_count {
        let mut selected: Option<usize> = None;
        for (index, (_, values, _, _)) in groups.iter().enumerate() {
            if positions[index] >= values.len() {
                continue;
            }
            let Some(current) = selected else {
                selected = Some(index);
                continue;
            };
            let current_value = groups[current].1[positions[current]];
            let candidate_value = values[positions[index]];
            let value_order = candidate_value
                .partial_cmp(&current_value)
                .unwrap_or(std::cmp::Ordering::Equal);
            let source_order_breaks_tie = value_order == std::cmp::Ordering::Equal
                && candidate_value == 0.0
                && zero_source_ordinal(groups[index], positions[index])
                    < zero_source_ordinal(groups[current], positions[current]);
            if value_order == std::cmp::Ordering::Less || source_order_breaks_tie {
                selected = Some(index);
            }
        }
        let selected = selected?;
        let (state, values, _, _) = groups[selected];
        let value = values[positions[selected]];
        last_value = value;
        let weight = if state == "mixed" { 2 } else { 1 };
        for (slot, target_rank) in ranks.iter().copied().enumerate() {
            if target_rank >= logical_index && target_rank < logical_index + weight {
                percentile_values[slot] = Some(value);
            }
        }
        positions[selected] += 1;
        logical_index += weight;
    }

    // The final item in the stable merge supplies max_latency too, preserving the original
    // representation when the maximum is a tie between -0.0 and +0.0.
    Some((
        sample_count,
        percentile_values[0].unwrap_or_default(),
        percentile_values[1].unwrap_or_default(),
        percentile_values[2].unwrap_or_default(),
        last_value,
    ))
}

fn zero_source_ordinal(
    group: (&str, &[f64], Option<usize>, &[usize]),
    value_index: usize,
) -> usize {
    let (_, _, zero_start, source_ordinals) = group;
    let zero_start = zero_start.expect("zero value requires a zero bucket");
    source_ordinals[value_index - zero_start]
}

pub(crate) fn latency_slice_json(state: &str, current_latency_ms: f64, values: &[f64]) -> Value {
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal));
    latency_slice_json_sorted(state, current_latency_ms, &sorted)
}

fn latency_slice_json_sorted(state: &str, current_latency_ms: f64, sorted: &[f64]) -> Value {
    latency_slice_json_with_stats(
        state,
        current_latency_ms,
        sorted.len(),
        percentile_from_sorted(sorted, 0.50),
        percentile_from_sorted(sorted, 0.95),
        percentile_from_sorted(sorted, 0.99),
        sorted.last().copied().unwrap_or_default(),
    )
}

fn latency_slice_json_with_stats(
    state: &str,
    current_latency_ms: f64,
    sample_count: usize,
    p50_latency_ms: f64,
    p95_latency_ms: f64,
    p99_latency_ms: f64,
    max_latency_ms: f64,
) -> Value {
    json!({
        "state": state,
        "display_name": latency_state_display_name(state),
        "sample_count": sample_count,
        "current_latency_ms": current_latency_ms,
        "p50_latency_ms": p50_latency_ms,
        "p95_latency_ms": p95_latency_ms,
        "p99_latency_ms": p99_latency_ms,
        "max_latency_ms": max_latency_ms,
    })
}

pub(crate) fn normalize_latency_state(state: &str) -> &'static str {
    match state {
        "warm" => "hot",
        "cold" => "cold",
        "benchmark" => "benchmark",
        _ => "mixed",
    }
}

fn latency_state_display_name(state: &str) -> &'static str {
    match state {
        "mixed" => "mix",
        "hot" => "hot",
        "cold" => "cold",
        "benchmark" => "benchmark",
        _ => "other",
    }
}

pub(crate) fn percentile_from_sorted(values: &[f64], percentile: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let percentile = percentile.clamp(0.0, 1.0);
    let index = ((values.len() - 1) as f64 * percentile).ceil() as usize;
    values[index.min(values.len() - 1)]
}
