use super::*;

#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn current_session_live_response_turns(
    turns: &[LiveResponseTurnObservation],
    current_thread_id: Option<&str>,
    session_gap_minutes: u64,
) -> Vec<LiveResponseTurnObservation> {
    let Some(current_thread_id) = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Vec::new();
    };
    let mut thread_turns = turns
        .iter()
        .filter(|turn| turn.thread_id == current_thread_id)
        .cloned()
        .collect::<Vec<_>>();
    if thread_turns.is_empty() {
        return Vec::new();
    }
    thread_turns.sort_by_key(|turn| (turn.started_at_epoch_ms, turn.ended_at_epoch_ms));
    let session_gap_ms = session_gap_minutes as i64 * 60_000;
    let mut start_index = thread_turns.len().saturating_sub(1);
    while start_index > 0 {
        let previous_ended_at = thread_turns[start_index - 1]
            .ended_at_epoch_ms
            .max(thread_turns[start_index - 1].started_at_epoch_ms);
        let current_started_at = thread_turns[start_index].started_at_epoch_ms;
        if current_started_at.saturating_sub(previous_ended_at) > session_gap_ms.max(0) {
            break;
        }
        start_index -= 1;
    }
    thread_turns.split_off(start_index)
}

fn live_response_latency_slice_breakdown_where<F>(
    turns: &[LiveResponseTurnObservation],
    include: F,
) -> Value
where
    F: Fn(&LiveResponseTurnObservation) -> bool,
{
    let mut grouped = BTreeMap::<String, Vec<f64>>::new();
    let mut current_latency = BTreeMap::<String, f64>::new();

    for turn in turns.iter().filter(|turn| include(turn)) {
        grouped
            .entry("mixed".to_string())
            .or_default()
            .push(turn.latency_ms);
        current_latency.insert("mixed".to_string(), turn.latency_ms);
        grouped
            .entry(turn.state.clone())
            .or_default()
            .push(turn.latency_ms);
        current_latency.insert(turn.state.clone(), turn.latency_ms);
    }

    let order = ["mixed", "hot", "cold"];
    let mut slices = Vec::new();
    for state in order {
        if let Some(values) = grouped.get(state) {
            slices.push(latency_slice_json(
                state,
                current_latency.get(state).copied().unwrap_or_default(),
                values,
            ));
        }
    }

    Value::Array(slices)
}

fn live_response_turn_json(turn: Option<&LiveResponseTurnObservation>) -> Value {
    let Some(turn) = turn else {
        return Value::Null;
    };
    json!({
        "thread_id": turn.thread_id,
        "turn_id": turn.turn_id,
        "state": turn.state,
        "latency_ms": turn.latency_ms,
        "started_at_epoch_ms": turn.started_at_epoch_ms,
        "ended_at_epoch_ms": turn.ended_at_epoch_ms,
    })
}

fn live_response_latency_scope(turns: &[LiveResponseTurnObservation]) -> Value {
    live_response_latency_scope_where(turns, |_| true)
}

fn live_response_latency_scope_where<F>(turns: &[LiveResponseTurnObservation], include: F) -> Value
where
    F: Fn(&LiveResponseTurnObservation) -> bool,
{
    // The input timeline is already sorted. Find the first/last selected turn without cloning
    // a current-thread Vec; run the numeric slice reducer over the same borrowed selection.
    let mut sample_count = 0_u64;
    let mut first = None;
    let mut last = None;
    for turn in turns.iter().filter(|turn| include(turn)) {
        sample_count = sample_count.saturating_add(1);
        first.get_or_insert(turn);
        last = Some(turn);
    }
    let started_at_epoch_ms = first
        .map(|turn| turn.started_at_epoch_ms)
        .unwrap_or_default();
    let ended_at_epoch_ms = last.map(|turn| turn.ended_at_epoch_ms).unwrap_or_default();
    json!({
        "sample_count": sample_count,
        "started_at_epoch_ms": started_at_epoch_ms,
        "ended_at_epoch_ms": ended_at_epoch_ms,
        "latency_slices": live_response_latency_slice_breakdown_where(turns, |turn| include(turn)),
        "latest_turn": live_response_turn_json(last),
    })
}

pub(super) fn live_response_latency_surface_signature(surface: &Value) -> String {
    hex_sha256(&serde_json::to_vec(surface).unwrap_or_else(|_| surface.to_string().into_bytes()))
}

pub(super) fn annotate_live_response_latency_surface(
    surface: &mut Value,
    current_live_turn: &Value,
) {
    let current_session = &surface["current_session"];
    let current_sample_count = current_session["sample_count"].as_u64().unwrap_or_default();
    let current_thread_id = surface["current_thread_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let current_turn_status = current_live_turn["status"].as_str().unwrap_or("missing");
    let current_turn_thread_id = current_live_turn["thread_id"]
        .as_str()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let same_thread = current_thread_id.is_some() && current_thread_id == current_turn_thread_id;
    let current_thread_id_value = current_thread_id.map(str::to_string);
    let current_turn_thread_id_value = current_turn_thread_id.map(str::to_string);
    let latest_turn_ended_at_epoch_ms =
        current_session["latest_turn"]["ended_at_epoch_ms"].as_i64();
    let current_turn_started_at_epoch_ms = current_live_turn["started_at_epoch_ms"].as_i64();
    let current_turn_started_after_latest_series = matches!(
        (current_turn_started_at_epoch_ms, latest_turn_ended_at_epoch_ms),
        (Some(started_at), Some(latest_ended_at)) if started_at > latest_ended_at
    );

    let (status, note) = if current_sample_count == 0 {
        (
            "no_current_series",
            "В текущем чате пока нет накопленной серии ответов Amai, поэтому online-карточка ждёт первый реальный ответ.",
        )
    } else if same_thread
        && current_turn_status == "no_amai_activity_in_current_live_turn"
        && current_turn_started_after_latest_series
    {
        (
            "recent_same_chat_series_previous_turn",
            "Текущий live-turn уже начался, но в нём пока нет новых Amai-событий. Показанная текущая серия относится к недавним ответам этого же чата из предыдущего turn.",
        )
    } else if same_thread
        && matches!(
            current_turn_status,
            "exact_pair_materialized"
                | "activity_observed_exact_pair_unavailable"
                | "thread_activity_observed_turn_open"
        )
    {
        (
            "current_turn_activity_visible",
            "Показанная текущая серия уже совпадает с live-turn этого чата и растёт по мере новых ответов Amai.",
        )
    } else if current_turn_status == "current_thread_unbound" {
        (
            "current_turn_unbound",
            "Текущая серия уже видна по thread-окну Amai, но rollout meter для текущего turn ещё не materialized как current-thread bound.",
        )
    } else {
        (
            "recent_series_without_turn_alignment",
            "Показанная текущая серия относится к свежим ответам Amai этого чата, но текущий live-turn snapshot пока не совпал с ней по turn-границе.",
        )
    };

    if let Some(object) = surface.as_object_mut() {
        object.insert(
            "current_session_relation".to_string(),
            json!({
                "status": status,
                "note": note,
                "current_sample_count": current_sample_count,
                "current_thread_id": current_thread_id_value,
                "current_live_turn_status": current_turn_status,
                "current_live_turn_thread_id": current_turn_thread_id_value,
                "current_turn_started_after_latest_series": current_turn_started_after_latest_series,
            }),
        );
    }
}

fn file_hint_label_from_query(query: &str) -> Option<String> {
    let query = query.trim();
    if query.is_empty() {
        return None;
    }
    let label = Path::new(query)
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(query)
        .trim();
    (!label.is_empty()).then(|| label.to_string())
}

#[derive(Clone, Copy, Debug)]
struct BorrowedFileHintKey<'a> {
    label: &'a str,
    query: &'a str,
}

impl BorrowedFileHintKey<'_> {
    fn joined_bytes(&self) -> impl Iterator<Item = u8> + '_ {
        self.label
            .as_bytes()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .chain(self.query.as_bytes().iter().copied())
    }
}

impl PartialEq for BorrowedFileHintKey<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.joined_bytes().eq(other.joined_bytes())
    }
}

impl Eq for BorrowedFileHintKey<'_> {}

impl PartialOrd for BorrowedFileHintKey<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BorrowedFileHintKey<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.joined_bytes().cmp(other.joined_bytes())
    }
}

fn file_hint_label_from_query_borrowed(query: &str) -> Option<&str> {
    let query = query.trim();
    if query.is_empty() {
        return None;
    }
    let label = Path::new(query)
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(query)
        .trim();
    (!label.is_empty()).then_some(label)
}

fn current_thread_file_hints_from_sorted_queries(
    thread_id: &str,
    file_events: &[(i64, &str)],
    session_gap_minutes: u64,
) -> Value {
    if file_events.is_empty() {
        return json!({
            "thread_id": thread_id,
            "sample_count": 0,
            "hints": [],
            "note": "Для текущего thread ещё нет живых file-target hints от Amai."
        });
    }
    let session_gap_ms = session_gap_minutes as i64 * 60_000;
    let mut start_index = file_events.len().saturating_sub(1);
    while start_index > 0 {
        let previous_ts = file_events[start_index - 1].0;
        let current_ts = file_events[start_index].0;
        if current_ts.saturating_sub(previous_ts) > session_gap_ms.max(0) {
            break;
        }
        start_index -= 1;
    }
    let current_session = &file_events[start_index..];
    let mut unique_hints = Vec::new();
    // Preserve the exact legacy label + NUL + query identity without allocating the joined
    // String for each event. Labels and query slices borrow the event-backed candidate strings.
    let mut seen = BTreeSet::<BorrowedFileHintKey<'_>>::new();
    for (_, query) in current_session.iter().rev() {
        let Some(hint) = file_hint_label_from_query_borrowed(query) else {
            continue;
        };
        if !seen.insert(BorrowedFileHintKey { label: hint, query }) {
            continue;
        }
        unique_hints.push(json!({
            "label": hint,
            "query": query,
        }));
        if unique_hints.len() >= 3 {
            break;
        }
    }
    unique_hints.reverse();
    json!({
        "thread_id": thread_id,
        "sample_count": current_session.len(),
        "hints": unique_hints,
        "note": "Живые file-target hints собираются из последних same-thread retrieval_lower_bound file-событий Amai и нужны только как ранняя операторская подсказка до полного working-state snapshot."
    })
}

pub(super) async fn current_workspace_live_response_scope(
    db: &Client,
    repo_root: &Path,
) -> Result<Option<(String, String)>> {
    let repo_root_display = repo_root.display().to_string();
    let Ok(project) = postgres::get_project_by_repo_root(db, &repo_root_display).await else {
        return Ok(None);
    };
    let snapshot =
        postgres::latest_working_state_restore_snapshot_for_project(db, &project.code).await?;
    let namespace_code = snapshot
        .as_ref()
        .and_then(|value| value["working_state_restore"]["namespace"]["code"].as_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("continuity")
        .to_string();
    Ok(Some((project.code, namespace_code)))
}

pub(super) fn build_current_thread_live_file_hints(
    rolling_window_events: &[TokenBudgetEvent],
    project_code: Option<&str>,
    namespace_code: Option<&str>,
    current_thread_id: Option<&str>,
    session_gap_minutes: u64,
) -> Value {
    let Some(current_thread_id) = current_thread_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return json!({
            "thread_id": Value::Null,
            "sample_count": 0,
            "hints": [],
            "note": "Для текущего thread ещё нет живых file-target hints от Amai."
        });
    };
    // Keep just a timestamp and a borrowed query slice per candidate. The previous path cloned
    // both the display label and full query string for every event before selecting the last
    // contiguous session; only up to three distinct labels are needed in the final surface.
    let mut file_events = rolling_window_events
        .iter()
        .filter(|event| {
            project_code.is_none_or(|value| event.project == value)
                && namespace_code.is_none_or(|value| event.namespace == value)
        })
        .filter(|event| event.thread_id.as_deref().map(str::trim) == Some(current_thread_id))
        .filter(|event| event.traffic_class == "live")
        .filter(|event| event.target_kind == "file")
        .filter(|event| event.measurement_scope == "retrieval_lower_bound")
        .filter(|event| event.quality_ok)
        .filter_map(|event| {
            let query = event.query.as_str();
            (!query.trim().is_empty()).then_some((
                event.occurred_at_epoch_ms.max(event.created_at_epoch_ms),
                query,
            ))
        })
        .collect::<Vec<_>>();
    file_events.sort_by_key(|(ts, _)| *ts);
    current_thread_file_hints_from_sorted_queries(
        current_thread_id,
        &file_events,
        session_gap_minutes,
    )
}

pub(super) struct LiveResponseLatencySurfaceInput<'a> {
    pub(super) repo_root: &'a Path,
    pub(super) project_code: Option<&'a str>,
    pub(super) namespace_code: Option<&'a str>,
    pub(super) rolling_window_events: &'a [TokenBudgetEvent],
    pub(super) rolling_window_hours: Option<u64>,
    pub(super) session_gap_minutes: u64,
    pub(super) current_series_minutes: u64,
    pub(super) now_epoch_ms: i64,
}

pub(super) fn build_live_response_latency_surface(
    input: LiveResponseLatencySurfaceInput<'_>,
) -> Result<Value> {
    let LiveResponseLatencySurfaceInput {
        repo_root,
        project_code,
        namespace_code,
        rolling_window_events,
        rolling_window_hours,
        session_gap_minutes,
        current_series_minutes,
        now_epoch_ms,
    } = input;

    let repo_root_str = repo_root.to_str().unwrap_or_default();
    let env_thread_id = codex_threads::current_thread_id_result()?;
    let current_thread_id = match env_thread_id {
        Some(thread_id) => Some(thread_id),
        None => codex_threads::preferred_thread_id_for_repo(repo_root_str)
            .ok()
            .flatten(),
    };
    let mut missing_thread_id = 0u64;
    let mut quality_rejected = 0u64;
    let mut invalid_latency = 0u64;
    let mut rolling_window_turns = Vec::new();
    for event in rolling_window_events.iter().filter(|event| {
        project_code.is_none_or(|value| event.project == value)
            && namespace_code.is_none_or(|value| event.namespace == value)
    }) {
        if event.measurement_scope != "retrieval_lower_bound" {
            continue;
        }
        if !event.latency_ms.is_finite() {
            invalid_latency = invalid_latency.saturating_add(1);
            continue;
        }
        if event.traffic_class == "live" && !event.quality_ok {
            quality_rejected = quality_rejected.saturating_add(1);
            continue;
        }
        let thread_id = event.thread_id.as_deref().map(str::trim).unwrap_or("");
        if thread_id.is_empty() {
            missing_thread_id = missing_thread_id.saturating_add(1);
            continue;
        }
        let turn_id = event.turn_id.as_deref().unwrap_or("").trim().to_string();
        let state = normalize_latency_state(&event.cold_warm_state).to_string();
        rolling_window_turns.push(LiveResponseTurnObservation {
            thread_id: thread_id.to_string(),
            turn_id,
            state,
            started_at_epoch_ms: event.occurred_at_epoch_ms.max(event.created_at_epoch_ms),
            ended_at_epoch_ms: event.created_at_epoch_ms.max(event.occurred_at_epoch_ms),
            latency_ms: event.latency_ms,
        });
    }
    rolling_window_turns.sort_by_key(|turn| (turn.started_at_epoch_ms, turn.ended_at_epoch_ms));
    let current_series_window_ms = current_series_minutes.saturating_mul(60_000) as i64;
    let current_session = current_thread_id
        .as_deref()
        .map(|thread_id| {
            let lower_bound = now_epoch_ms.saturating_sub(current_series_window_ms);
            live_response_latency_scope_where(&rolling_window_turns, |turn| {
                turn.thread_id == thread_id && turn.ended_at_epoch_ms >= lower_bound
            })
        })
        .unwrap_or_else(|| live_response_latency_scope(&[]));
    let current_thread_turn_count = current_thread_id
        .as_deref()
        .map(|thread| {
            rolling_window_turns
                .iter()
                .filter(|turn| turn.thread_id == thread)
                .count() as u64
        })
        .unwrap_or_default();
    let current_session_count = current_session["sample_count"].as_u64().unwrap_or_default();
    let outside_current_series_window =
        current_thread_turn_count.saturating_sub(current_session_count);
    let current_thread_live_file_hints = build_current_thread_live_file_hints(
        rolling_window_events,
        project_code,
        namespace_code,
        current_thread_id.as_deref(),
        session_gap_minutes,
    );
    let excluded_total = missing_thread_id
        .saturating_add(quality_rejected)
        .saturating_add(invalid_latency);
    let current_session_exclusions = json!({
        "total": excluded_total.saturating_add(outside_current_series_window),
        "missing_thread_id": missing_thread_id,
        "quality_rejected": quality_rejected,
        "invalid_latency": invalid_latency,
        "outside_current_series_window": outside_current_series_window,
        "current_series_minutes": current_series_minutes,
    });
    Ok(json!({
        "source": "amai_retrieval_lower_bound_thread_window_v1",
        "rolling_window_hours": rolling_window_hours.unwrap_or(24),
        "current_thread_id": current_thread_id,
        "rolling_window": live_response_latency_scope(&rolling_window_turns),
        "current_session": current_session,
        "current_session_exclusions": current_session_exclusions,
        "current_thread_live_file_hints": current_thread_live_file_hints,
        "note": format!(
            "Время считается по Amai retrieval_lower_bound событиям текущего проекта. Текущая серия = последние {} минут текущего thread, а окно 24 часов показывает накопительный Amai-only тренд по проекту.",
            current_series_minutes
        )
    }))
}

#[cfg(test)]
mod borrowed_current_session_scope_tests {
    use super::*;

    fn turn(
        thread_id: &str,
        turn_id: &str,
        state: &str,
        started_at_epoch_ms: i64,
        ended_at_epoch_ms: i64,
        latency_ms: f64,
    ) -> LiveResponseTurnObservation {
        LiveResponseTurnObservation {
            thread_id: thread_id.to_string(),
            turn_id: turn_id.to_string(),
            state: state.to_string(),
            started_at_epoch_ms,
            ended_at_epoch_ms,
            latency_ms,
        }
    }

    #[test]
    fn borrowed_current_thread_scope_matches_legacy_cloned_subset_json() {
        let now_ms = 10_000_000_i64;
        let lower_bound = now_ms - 60 * 60_000;
        let turns = vec![
            turn(
                "thread-a",
                "turn-old",
                "hot",
                lower_bound - 10,
                lower_bound - 5,
                12.0,
            ),
            turn(
                "thread-b",
                "turn-other",
                "cold",
                now_ms - 4_000,
                now_ms - 3_000,
                18.0,
            ),
            turn(
                "thread-a",
                "turn-a1",
                "hot",
                now_ms - 2_000,
                now_ms - 1_500,
                7.0,
            ),
            turn(
                "thread-a",
                "turn-a2",
                "cold",
                now_ms - 1_000,
                now_ms - 750,
                9.0,
            ),
            turn(
                "thread-c",
                "turn-latest",
                "mixed",
                now_ms - 200,
                now_ms - 100,
                3.0,
            ),
        ];
        let selected = turns
            .iter()
            .filter(|turn| turn.thread_id == "thread-a" && turn.ended_at_epoch_ms >= lower_bound)
            .cloned()
            .collect::<Vec<_>>();
        let legacy = live_response_latency_scope(&selected);
        let borrowed = live_response_latency_scope_where(&turns, |turn| {
            turn.thread_id == "thread-a" && turn.ended_at_epoch_ms >= lower_bound
        });
        assert_eq!(
            serde_json::to_string(&borrowed).expect("serialize borrowed scope"),
            serde_json::to_string(&legacy).expect("serialize legacy selected scope")
        );
    }

    #[test]
    #[ignore = "manual RSS stress; run root test binary with AMAI_CURRENT_THREAD_SCOPE_STRESS_MODE=legacy|borrowed"]
    fn borrowed_current_thread_scope_memory_stress_manual() {
        let rows = std::env::var("AMAI_CURRENT_THREAD_SCOPE_STRESS_ROWS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|rows| (1_000..=250_000).contains(rows))
            .unwrap_or(100_000);
        let mode = std::env::var("AMAI_CURRENT_THREAD_SCOPE_STRESS_MODE")
            .unwrap_or_else(|_| "borrowed".to_string());
        assert!(mode == "legacy" || mode == "borrowed");
        let now_ms = 10_000_000_000_i64;
        let turns = (0..rows)
            .map(|index| LiveResponseTurnObservation {
                thread_id: if index % 3 == 0 {
                    "thread-a".to_string()
                } else {
                    "thread-b".to_string()
                },
                turn_id: format!("turn-{index:08}-{}", "t".repeat(240)),
                state: if index % 2 == 0 { "hot" } else { "cold" }.to_string(),
                started_at_epoch_ms: now_ms - (rows - index) as i64 * 10,
                ended_at_epoch_ms: now_ms - (rows - index) as i64 * 10 + 5,
                latency_ms: (index % 10_000) as f64 / 10.0,
            })
            .collect::<Vec<_>>();
        let lower_bound = now_ms - rows as i64 * 10 - 10;
        let started = Instant::now();
        let result = if mode == "legacy" {
            let selected = turns
                .iter()
                .filter(|turn| {
                    turn.thread_id == "thread-a" && turn.ended_at_epoch_ms >= lower_bound
                })
                .cloned()
                .collect::<Vec<_>>();
            live_response_latency_scope(&selected)
        } else {
            live_response_latency_scope_where(&turns, |turn| {
                turn.thread_id == "thread-a" && turn.ended_at_epoch_ms >= lower_bound
            })
        };
        let hash = hex_sha256(&serde_json::to_vec(&result).expect("serialize scope stress output"));
        eprintln!(
            "[amai-current-thread-scope-stress] mode={mode} input_rows={rows} selected_rows={} output_hash={hash} elapsed_ms={}",
            result["sample_count"].as_u64().unwrap_or_default(),
            started.elapsed().as_millis()
        );
    }

    #[test]
    fn borrowed_current_thread_scope_matches_legacy_for_empty_selection() {
        let turns = vec![turn("thread-other", "turn-x", "cold", 100, 200, 4.0)];
        let legacy = live_response_latency_scope(&[]);
        let borrowed =
            live_response_latency_scope_where(&turns, |turn| turn.thread_id == "thread-missing");
        assert_eq!(
            serde_json::to_string(&borrowed).expect("serialize borrowed empty scope"),
            serde_json::to_string(&legacy).expect("serialize legacy empty scope")
        );
    }
}

#[cfg(test)]
mod borrowed_file_hint_candidate_tests {
    use super::*;

    fn legacy_file_hint_result(
        thread_id: &str,
        candidates: &[(i64, &str)],
        session_gap_minutes: u64,
    ) -> Value {
        let mut events = candidates
            .iter()
            .filter_map(|(timestamp, query)| {
                file_hint_label_from_query(query)
                    .map(|hint| (*timestamp, hint, (*query).to_string()))
            })
            .collect::<Vec<_>>();
        events.sort_by_key(|(timestamp, _, _)| *timestamp);
        if events.is_empty() {
            return json!({
                "thread_id": thread_id,
                "sample_count": 0,
                "hints": [],
                "note": "Для текущего thread ещё нет живых file-target hints от Amai."
            });
        }
        let gap = session_gap_minutes as i64 * 60_000;
        let mut start = events.len().saturating_sub(1);
        while start > 0 {
            if events[start].0.saturating_sub(events[start - 1].0) > gap.max(0) {
                break;
            }
            start -= 1;
        }
        let selected = &events[start..];
        let mut hints = Vec::new();
        let mut seen = BTreeSet::new();
        for (_, label, query) in selected.iter().rev() {
            let key = format!("{label}\u{0}{query}");
            if seen.insert(key) {
                hints.push(json!({"label": label, "query": query}));
            }
            if hints.len() >= 3 {
                break;
            }
        }
        hints.reverse();
        json!({
            "thread_id": thread_id,
            "sample_count": selected.len(),
            "hints": hints,
            "note": "Живые file-target hints собираются из последних same-thread retrieval_lower_bound file-событий Amai и нужны только как ранняя операторская подсказка до полного working-state snapshot."
        })
    }

    #[test]
    fn borrowed_file_hint_window_matches_legacy_with_ties_and_repeated_queries() {
        let candidates = vec![
            (10_i64, "src/a.rs"),
            (10_i64, "src/b.rs"),
            (20_i64, "src/a.rs"),
            (30_i64, "src/a.rs"),
            (30_i64, "src/c.rs"),
            (100_000_i64, "src/late.rs"),
            (160_000_i64, "src/later.rs"),
            (220_000_i64, "src/later.rs"),
            (280_000_i64, "src/final.rs"),
        ];
        let expected = legacy_file_hint_result("thread-a", &candidates, 1);
        let actual = current_thread_file_hints_from_sorted_queries("thread-a", &candidates, 1);
        assert_eq!(
            serde_json::to_string(&actual).expect("serialize borrowed file hints"),
            serde_json::to_string(&expected).expect("serialize legacy file hints")
        );
    }

    #[test]
    #[ignore = "manual RSS stress; run root test binary with AMAI_FILE_HINT_STRESS_MODE=legacy|borrowed"]
    fn borrowed_file_hint_candidate_memory_stress_manual() {
        let rows = std::env::var("AMAI_FILE_HINT_STRESS_ROWS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .filter(|rows| (1_000..=250_000).contains(rows))
            .unwrap_or(100_000);
        let mode =
            std::env::var("AMAI_FILE_HINT_STRESS_MODE").unwrap_or_else(|_| "borrowed".to_string());
        assert!(mode == "legacy" || mode == "borrowed");
        let long_query = format!("/repo/{}.rs", "m".repeat(512));
        // Model query storage already resident in TokenBudgetEvents; the point of the comparison
        // is whether the candidate/hint index adds copied query and display-label strings.
        let queries = vec![long_query; rows];
        let candidates = queries
            .iter()
            .enumerate()
            .map(|(index, query)| (index as i64, query.as_str()))
            .collect::<Vec<_>>();
        let started = Instant::now();
        let result = if mode == "legacy" {
            legacy_file_hint_result("thread-a", &candidates, 24)
        } else {
            current_thread_file_hints_from_sorted_queries("thread-a", &candidates, 24)
        };
        let hash = hex_sha256(&serde_json::to_vec(&result).expect("serialize hint stress output"));
        eprintln!(
            "[amai-file-hint-stress] mode={mode} input_rows={rows} output_sample_count={} output_hash={hash} elapsed_ms={}",
            result["sample_count"].as_u64().unwrap_or_default(),
            started.elapsed().as_millis()
        );
    }

    #[test]
    fn borrowed_file_hint_key_matches_legacy_joined_nul_identity() {
        // The old String key is intentionally an unescaped concatenation. Preserve its exact
        // equality semantics even for strings containing NUL, rather than silently changing it
        // to tuple equality during the zero-copy refactor.
        let left = BorrowedFileHintKey {
            label: "a\u{0}b",
            query: "c",
        };
        let right = BorrowedFileHintKey {
            label: "a",
            query: "b\u{0}c",
        };
        assert_eq!(left, right);
        assert_eq!(
            left.cmp(&right),
            std::cmp::Ordering::Equal,
            "borrowed key must match the old joined String key semantics"
        );
    }

    #[test]
    fn borrowed_file_hint_window_matches_legacy_when_empty() {
        let candidates: Vec<(i64, &str)> = Vec::new();
        let expected = legacy_file_hint_result("thread-a", &candidates, 24);
        let actual = current_thread_file_hints_from_sorted_queries("thread-a", &candidates, 24);
        assert_eq!(
            serde_json::to_string(&actual).expect("serialize empty borrowed hints"),
            serde_json::to_string(&expected).expect("serialize empty legacy hints")
        );
    }
}
