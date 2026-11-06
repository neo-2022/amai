use super::*;
use anyhow::Error;
use futures_util::TryStreamExt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ObservabilityInsertErrorPhase {
    BeforeWrite,
    OutcomeUnknownAfterWrite,
}

pub(crate) struct ObservabilityInsertError {
    pub(crate) phase: ObservabilityInsertErrorPhase,
    pub(crate) snapshot_kind: String,
    pub(crate) event_key: String,
    pub(crate) sqlstate_code: Option<String>,
    pub(crate) error: Error,
}

impl std::fmt::Debug for ObservabilityInsertError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ObservabilityInsertError")
            .field("phase", &self.phase)
            .field("snapshot_kind", &self.snapshot_kind)
            .field("event_key", &self.event_key)
            .field("sqlstate_code", &self.sqlstate_code)
            .field("error", &self.error)
            .finish()
    }
}

impl ObservabilityInsertError {
    fn before_write(snapshot_kind: &str, event_key: &str, error: Error) -> Self {
        let sqlstate_code = extract_sqlstate_code(&error);
        Self {
            phase: ObservabilityInsertErrorPhase::BeforeWrite,
            snapshot_kind: snapshot_kind.to_string(),
            event_key: event_key.to_string(),
            sqlstate_code,
            error,
        }
    }

    #[cfg(test)]
    fn before_write_with_sqlstate(
        snapshot_kind: &str,
        event_key: &str,
        sqlstate_code: Option<String>,
        error: Error,
    ) -> Self {
        Self {
            phase: ObservabilityInsertErrorPhase::BeforeWrite,
            snapshot_kind: snapshot_kind.to_string(),
            event_key: event_key.to_string(),
            sqlstate_code,
            error,
        }
    }

    #[cfg(test)]
    fn outcome_unknown_after_write(
        snapshot_kind: &str,
        event_key: &str,
        sqlstate_code: Option<String>,
        error: Error,
    ) -> Self {
        Self {
            phase: ObservabilityInsertErrorPhase::OutcomeUnknownAfterWrite,
            snapshot_kind: snapshot_kind.to_string(),
            event_key: event_key.to_string(),
            sqlstate_code,
            error,
        }
    }
}

pub async fn insert_observability_snapshot(
    client: &Client,
    snapshot_kind: &str,
    payload: &Value,
) -> Result<Uuid> {
    insert_observability_snapshot_detailed(client, snapshot_kind, payload)
        .await
        .map_err(|error| error.error)
}

pub(crate) async fn lookup_observability_snapshot_id_for_payload(
    client: &Client,
    snapshot_kind: &str,
    payload: &Value,
) -> Result<Option<Uuid>> {
    let (_, meta) = prepare_observability_payload(snapshot_kind, payload)?;
    lookup_observability_snapshot_id_by_event_key(client, snapshot_kind, &meta.event_key).await
}

pub(crate) async fn insert_observability_snapshot_detailed(
    client: &Client,
    snapshot_kind: &str,
    payload: &Value,
) -> std::result::Result<Uuid, ObservabilityInsertError> {
    let prepare_started = Instant::now();
    let (stored_payload, meta) =
        prepare_observability_payload(snapshot_kind, payload).map_err(|error| {
            ObservabilityInsertError::before_write(snapshot_kind, "prepare_failed", error)
        })?;
    observability_profile_log(
        "insert_observability_snapshot.prepare_payload",
        prepare_started.elapsed().as_millis(),
        &format!("snapshot_kind={snapshot_kind}"),
    );
    #[cfg(test)]
    if let Some(forced_error) =
        forced_observability_insert_error_for_tests(snapshot_kind, &meta.event_key, false)
    {
        return Err(forced_error);
    }
    let insert_started = Instant::now();
    let row = client
        .query_opt(
            r#"
            INSERT INTO ami.observability_snapshots(
                snapshot_kind,
                payload,
                event_key,
                source_event_id,
                source_kind,
                source_class,
                scope_project_code,
                scope_namespace_code,
                captured_at_epoch_ms,
                payload_sha256,
                last_seen_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, now())
            ON CONFLICT (snapshot_kind, event_key) DO UPDATE
            SET payload = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.payload
                    ELSE EXCLUDED.payload
                END,
                source_event_id = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.source_event_id
                    ELSE EXCLUDED.source_event_id
                END,
                source_kind = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.source_kind
                    ELSE EXCLUDED.source_kind
                END,
                source_class = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.source_class
                    ELSE EXCLUDED.source_class
                END,
                scope_project_code = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.scope_project_code
                    ELSE EXCLUDED.scope_project_code
                END,
                scope_namespace_code = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.scope_namespace_code
                    ELSE EXCLUDED.scope_namespace_code
                END,
                captured_at_epoch_ms = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.captured_at_epoch_ms
                    ELSE EXCLUDED.captured_at_epoch_ms
                END,
                payload_sha256 = CASE
                    WHEN $1 = 'working_state_restore'
                     AND ami.observability_snapshots.source_event_id IS NOT NULL
                     AND EXCLUDED.source_event_id IS NOT NULL
                     AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                     AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                     AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                     AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
                    THEN ami.observability_snapshots.payload_sha256
                    ELSE EXCLUDED.payload_sha256
                END,
                replay_count = ami.observability_snapshots.replay_count + 1,
                last_seen_at = now()
            WHERE ami.observability_snapshots.payload_sha256 = EXCLUDED.payload_sha256
               OR (
                    ami.observability_snapshots.source_event_id IS NOT NULL
                    AND EXCLUDED.source_event_id IS NOT NULL
                    AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                    AND EXCLUDED.captured_at_epoch_ms IS NOT NULL
                    AND ami.observability_snapshots.captured_at_epoch_ms IS NOT NULL
                    AND EXCLUDED.captured_at_epoch_ms <= ami.observability_snapshots.captured_at_epoch_ms
               )
               OR (
                    $1 = 'working_state_restore'
                    AND ami.observability_snapshots.source_event_id IS NOT NULL
                    AND EXCLUDED.source_event_id IS NOT NULL
                    AND ami.observability_snapshots.source_event_id = EXCLUDED.source_event_id
                    AND (
                        EXCLUDED.captured_at_epoch_ms IS NULL
                        OR ami.observability_snapshots.captured_at_epoch_ms IS NULL
                        OR EXCLUDED.captured_at_epoch_ms >= ami.observability_snapshots.captured_at_epoch_ms
                    )
               )
            RETURNING snapshot_id
            "#,
            &[
                &snapshot_kind,
                &stored_payload,
                &meta.event_key,
                &meta.source_event_id,
                &meta.source_kind,
                &meta.source_class,
                &meta.scope_project_code,
                &meta.scope_namespace_code,
                &meta.captured_at_epoch_ms,
                &meta.payload_sha256,
            ],
        )
        .await
        .context("failed to insert observability snapshot")
        .map_err(|error| {
            ObservabilityInsertError::before_write(snapshot_kind, &meta.event_key, error)
        })?;
    observability_profile_log(
        "insert_observability_snapshot.sql_insert",
        insert_started.elapsed().as_millis(),
        &format!("snapshot_kind={snapshot_kind} conflict={}", row.is_none()),
    );
    if let Some(row) = row {
        #[cfg(test)]
        if let Some(forced_error) =
            forced_observability_insert_error_for_tests(snapshot_kind, &meta.event_key, true)
        {
            return Err(forced_error);
        }
        return Ok(row.get(0));
    }

    let inspect_started = Instant::now();
    let existing = client
        .query_opt(
            r#"
            SELECT snapshot_id, source_event_id, captured_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
              AND event_key = $2
            "#,
            &[&snapshot_kind, &meta.event_key],
        )
        .await
        .context("failed to inspect conflicting observability snapshot")
        .map_err(|error| {
            ObservabilityInsertError::before_write(snapshot_kind, &meta.event_key, error)
        })?
        .ok_or_else(|| {
            ObservabilityInsertError::before_write(
                snapshot_kind,
                &meta.event_key,
                anyhow!(
                    "observability snapshot conflict vanished unexpectedly for {} :: {}",
                    snapshot_kind,
                    meta.event_key
                ),
            )
        })?;
    observability_profile_log(
        "insert_observability_snapshot.inspect_conflict",
        inspect_started.elapsed().as_millis(),
        &format!("snapshot_kind={snapshot_kind}"),
    );
    let existing_snapshot_id: Uuid = existing.get(0);
    let existing_source_event_id: Option<String> = existing.get(1);
    let existing_captured_at_epoch_ms: Option<i64> = existing.get(2);

    if meta.source_event_id.is_some()
        && meta.source_event_id == existing_source_event_id
        && meta
            .captured_at_epoch_ms
            .zip(existing_captured_at_epoch_ms)
            .is_some_and(|(incoming, existing)| incoming > existing)
    {
        return Err(ObservabilityInsertError::before_write(
            snapshot_kind,
            &meta.event_key,
            observability_conflict_error(
                snapshot_kind,
                &meta,
                existing_snapshot_id,
                existing_source_event_id.as_deref(),
                existing_captured_at_epoch_ms,
            ),
        ));
    }

    Err(ObservabilityInsertError::before_write(
        snapshot_kind,
        &meta.event_key,
        observability_conflict_error(
            snapshot_kind,
            &meta,
            existing_snapshot_id,
            existing_source_event_id.as_deref(),
            existing_captured_at_epoch_ms,
        ),
    ))
}

async fn lookup_observability_snapshot_id_by_event_key(
    client: &Client,
    snapshot_kind: &str,
    event_key: &str,
) -> Result<Option<Uuid>> {
    client
        .query_opt(
            r#"
            SELECT snapshot_id
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
              AND event_key = $2
            "#,
            &[&snapshot_kind, &event_key],
        )
        .await
        .context("failed to lookup observability snapshot by event_key")
        .map(|row| row.map(|row| row.get(0)))
}

pub async fn insert_execctl_task_ledger_entry(
    client: &Client,
    entry: &ExecCtlTaskLedgerEntryInsert<'_>,
) -> Result<Uuid> {
    if entry.source_event_id.trim().is_empty() {
        return Err(anyhow!(
            "execctl task ledger source_event_id must not be empty"
        ));
    }
    if entry.agent_scope.trim().is_empty() {
        return Err(anyhow!("execctl task ledger agent_scope must not be empty"));
    }
    let inserted = client
        .query_opt(
            r#"
            INSERT INTO ami.execctl_task_ledger_entries(
                project_id,
                namespace_id,
                agent_scope,
                session_id,
                thread_id,
                source_snapshot_id,
                source_event_id,
                event_kind,
                source_kind,
                headline,
                next_step,
                summary,
                active_files,
                open_questions,
                materialized_notes,
                pending_return_queue,
                local_path,
                recorded_at_epoch_ms
            )
            VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18
            )
            ON CONFLICT (source_event_id) DO NOTHING
            RETURNING ledger_entry_id
            "#,
            &[
                &entry.project_id,
                &entry.namespace_id,
                &entry.agent_scope,
                &entry.session_id,
                &entry.thread_id,
                &entry.source_snapshot_id,
                &entry.source_event_id,
                &entry.event_kind,
                &entry.source_kind,
                &entry.headline,
                &entry.next_step,
                &entry.summary,
                entry.active_files,
                entry.open_questions,
                entry.materialized_notes,
                entry.pending_return_queue,
                &entry.local_path,
                &entry.recorded_at_epoch_ms,
            ],
        )
        .await
        .context("failed to insert execctl task ledger entry")?;
    if let Some(row) = inserted {
        return Ok(row.get(0));
    }

    let existing = client
        .query_one(
            r#"
            SELECT ledger_entry_id
            FROM ami.execctl_task_ledger_entries
            WHERE source_event_id = $1
            "#,
            &[&entry.source_event_id],
        )
        .await
        .context("failed to resolve existing execctl task ledger entry")?;
    Ok(existing.get(0))
}

pub async fn list_execctl_task_ledger_entries(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    agent_scope: &str,
    limit: Option<i64>,
) -> Result<Vec<ExecCtlTaskLedgerEntryRecord>> {
    let limit = limit.unwrap_or(i64::MAX);
    let rows = client
        .query(
            r#"
            SELECT
                ledger_entry_id,
                source_snapshot_id,
                source_event_id,
                event_kind,
                source_kind,
                agent_scope,
                session_id,
                thread_id,
                headline,
                next_step,
                summary,
                active_files,
                open_questions,
                materialized_notes,
                pending_return_queue,
                local_path,
                recorded_at_epoch_ms,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.execctl_task_ledger_entries
            WHERE project_id = $1
              AND namespace_id = $2
              AND agent_scope = $3
            ORDER BY recorded_at_epoch_ms DESC, created_at DESC
            LIMIT $4
            "#,
            &[&project_id, &namespace_id, &agent_scope, &limit],
        )
        .await
        .context("failed to list execctl task ledger entries")?;
    Ok(rows
        .into_iter()
        .map(|row| ExecCtlTaskLedgerEntryRecord {
            ledger_entry_id: row.get(0),
            source_snapshot_id: row.get(1),
            source_event_id: row.get(2),
            event_kind: row.get(3),
            source_kind: row.get(4),
            agent_scope: row.get(5),
            session_id: row.get(6),
            thread_id: row.get(7),
            headline: row.get(8),
            next_step: row.get(9),
            summary: row.get(10),
            active_files: row.get(11),
            open_questions: row.get(12),
            materialized_notes: row.get(13),
            pending_return_queue: row.get(14),
            local_path: row.get(15),
            recorded_at_epoch_ms: row.get(16),
            created_at_epoch_ms: row.get(17),
        })
        .collect())
}

pub async fn upsert_execctl_task_lease(
    client: &Client,
    lease: &ExecCtlTaskLeaseInsert<'_>,
) -> Result<Uuid> {
    if lease.agent_scope.trim().is_empty() {
        return Err(anyhow!("execctl task lease agent_scope must not be empty"));
    }
    if lease.source_event_id.trim().is_empty() {
        return Err(anyhow!(
            "execctl task lease source_event_id must not be empty"
        ));
    }
    let row = client
        .query_one(
            r#"
            INSERT INTO ami.execctl_task_leases(
                project_id,
                namespace_id,
                agent_scope,
                owner_session_id,
                owner_thread_id,
                source_snapshot_id,
                source_event_id,
                source_kind,
                lease_state,
                headline,
                next_step,
                local_path,
                acquired_at_epoch_ms,
                heartbeat_at_epoch_ms,
                expires_at_epoch_ms
            )
            VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15
            )
            ON CONFLICT (project_id, namespace_id, agent_scope) DO UPDATE
            SET owner_session_id = EXCLUDED.owner_session_id,
                owner_thread_id = EXCLUDED.owner_thread_id,
                source_snapshot_id = EXCLUDED.source_snapshot_id,
                source_event_id = EXCLUDED.source_event_id,
                source_kind = EXCLUDED.source_kind,
                lease_state = EXCLUDED.lease_state,
                headline = EXCLUDED.headline,
                next_step = EXCLUDED.next_step,
                local_path = EXCLUDED.local_path,
                acquired_at_epoch_ms = EXCLUDED.acquired_at_epoch_ms,
                heartbeat_at_epoch_ms = EXCLUDED.heartbeat_at_epoch_ms,
                expires_at_epoch_ms = EXCLUDED.expires_at_epoch_ms,
                updated_at = now()
            RETURNING lease_id
            "#,
            &[
                &lease.project_id,
                &lease.namespace_id,
                &lease.agent_scope,
                &lease.owner_session_id,
                &lease.owner_thread_id,
                &lease.source_snapshot_id,
                &lease.source_event_id,
                &lease.source_kind,
                &lease.lease_state,
                &lease.headline,
                &lease.next_step,
                &lease.local_path,
                &lease.acquired_at_epoch_ms,
                &lease.heartbeat_at_epoch_ms,
                &lease.expires_at_epoch_ms,
            ],
        )
        .await
        .context("failed to upsert execctl task lease")?;
    Ok(row.get(0))
}

pub async fn get_execctl_task_lease(
    client: &Client,
    project_id: Uuid,
    namespace_id: Uuid,
    agent_scope: &str,
    min_expires_at_epoch_ms: i64,
) -> Result<Option<ExecCtlTaskLeaseRecord>> {
    let row = client
        .query_opt(
            r#"
            SELECT
                lease_id,
                source_snapshot_id,
                source_event_id,
                source_kind,
                agent_scope,
                owner_session_id,
                owner_thread_id,
                lease_state,
                headline,
                next_step,
                local_path,
                acquired_at_epoch_ms,
                heartbeat_at_epoch_ms,
                expires_at_epoch_ms,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms,
                (EXTRACT(EPOCH FROM updated_at) * 1000)::bigint AS updated_at_epoch_ms
            FROM ami.execctl_task_leases
            WHERE project_id = $1
              AND namespace_id = $2
              AND agent_scope = $3
              AND expires_at_epoch_ms >= $4
            ORDER BY updated_at DESC
            LIMIT 1
            "#,
            &[
                &project_id,
                &namespace_id,
                &agent_scope,
                &min_expires_at_epoch_ms,
            ],
        )
        .await
        .context("failed to fetch execctl task lease")?;
    Ok(row.map(|row| ExecCtlTaskLeaseRecord {
        lease_id: row.get(0),
        source_snapshot_id: row.get(1),
        source_event_id: row.get(2),
        source_kind: row.get(3),
        agent_scope: row.get(4),
        owner_session_id: row.get(5),
        owner_thread_id: row.get(6),
        lease_state: row.get(7),
        headline: row.get(8),
        next_step: row.get(9),
        local_path: row.get(10),
        acquired_at_epoch_ms: row.get(11),
        heartbeat_at_epoch_ms: row.get(12),
        expires_at_epoch_ms: row.get(13),
        created_at_epoch_ms: row.get(14),
        updated_at_epoch_ms: row.get(15),
    }))
}

pub async fn delete_observability_snapshots_by_scope(
    client: &Client,
    snapshot_kind: &str,
    payload_root: &str,
    project_code: &str,
    namespace_code: &str,
) -> Result<u64> {
    let sql = format!(
        r#"
        DELETE FROM ami.observability_snapshots
        WHERE snapshot_kind = $1
          AND payload->'{payload_root}'->'project'->>'code' = $2
          AND payload->'{payload_root}'->'namespace'->>'code' = $3
        "#
    );
    client
        .execute(&sql, &[&snapshot_kind, &project_code, &namespace_code])
        .await
        .context("failed to delete scoped observability snapshots")
}

pub async fn latest_observability_snapshot(
    client: &Client,
    snapshot_kind: &str,
) -> Result<Option<Value>> {
    let row = client
        .query_opt(
            r#"
            SELECT payload
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
            ORDER BY created_at DESC
            LIMIT 1
            "#,
            &[&snapshot_kind],
        )
        .await?;
    Ok(row.map(|row| row.get(0)))
}

pub(crate) const LATEST_WORKING_STATE_RESTORE_SCOPED_SQL: &str = r#"
    SELECT payload
    FROM ami.observability_snapshots
    WHERE snapshot_kind = 'working_state_restore'
      AND scope_project_code = $1
    ORDER BY created_at DESC
    LIMIT 1
"#;

pub(crate) const LATEST_WORKING_STATE_RESTORE_LEGACY_SQL: &str = r#"
    SELECT payload
    FROM ami.observability_snapshots
    WHERE snapshot_kind = 'working_state_restore'
      AND scope_project_code IS NULL
      AND scope_namespace_code IS NULL
      AND payload #>> '{working_state_restore,project,code}' = $1
    ORDER BY created_at DESC
    LIMIT 1
"#;

pub async fn latest_working_state_restore_snapshot_for_project(
    client: &Client,
    project_code: &str,
) -> Result<Option<Value>> {
    // Scoped working_state_restore rows are authoritative once available. Legacy null-scope rows
    // only exist for compatibility with pre-scope snapshots, so they remain a bounded fallback
    // when no scoped row exists for the project.
    let scoped_row = client
        .query_opt(LATEST_WORKING_STATE_RESTORE_SCOPED_SQL, &[&project_code])
        .await?;
    if let Some(row) = scoped_row {
        return Ok(Some(row.get(0)));
    }

    // Legacy working_state_restore rows predate scoped observability metadata. Keep the fallback
    // bounded to those rows so a miss for an unrelated project does not scan every restore snapshot.
    let legacy_row = client
        .query_opt(LATEST_WORKING_STATE_RESTORE_LEGACY_SQL, &[&project_code])
        .await?;
    Ok(legacy_row.map(|row| row.get(0)))
}

pub async fn list_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    let mut records = Vec::new();
    visit_observability_snapshots_by_kinds(client, kinds, limit, |record| {
        records.push(record);
        Ok(())
    })
    .await
    .context("failed to list observability snapshots by kinds")?;
    Ok(records)
}

/// Visit snapshot records as the PostgreSQL row stream arrives, without first retaining a
/// history-sized Vec of payload-bearing ObservabilitySnapshotRecord values.
pub async fn visit_observability_snapshots_by_kinds<F>(
    client: &Client,
    kinds: &[&str],
    limit: Option<i64>,
    mut visitor: F,
) -> Result<usize>
where
    F: FnMut(ObservabilitySnapshotRecord) -> Result<()>,
{
    if kinds.is_empty() {
        return Ok(0);
    }
    let limit = limit.unwrap_or(i64::MAX);
    let params: [&(dyn tokio_postgres::types::ToSql + Sync); 2] = [&kinds, &limit];
    let rows = client
        .query_raw(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_kind = ANY($1::text[])
            ORDER BY created_at DESC
            LIMIT $2
            "#,
            params,
        )
        .await
        .context("failed to start streaming observability snapshots by kinds")?;
    futures_util::pin_mut!(rows);
    let mut row_count = 0_usize;
    let mut visitor_error = None;
    while let Some(row) = rows
        .try_next()
        .await
        .context("failed while streaming observability snapshots by kinds")?
    {
        row_count += 1;
        // Drain the response even if parsing/caller logic fails, so the connection does not
        // get abandoned with an unread result stream.
        if visitor_error.is_none() {
            visitor_error = visitor(ObservabilitySnapshotRecord {
                snapshot_id: row.get(0),
                snapshot_kind: row.get(1),
                payload: row.get(2),
                created_at_epoch_ms: row.get(3),
            })
            .err();
        }
    }
    if let Some(error) = visitor_error {
        return Err(error).context("failed to process a streamed observability snapshot");
    }
    Ok(row_count)
}

/// Stream all token-event rows and compute the corresponding summary/fingerprint from the
/// very same PostgreSQL statement snapshot. This is used on cache misses so the payload vector
/// cannot be stored under a content signature observed by a different statement snapshot.
pub async fn visit_token_event_snapshots_with_summary<F>(
    client: &Client,
    kinds: &[&str],
    mut visitor: F,
) -> Result<(usize, Vec<ObservabilitySnapshotKindSummary>)>
where
    F: FnMut(ObservabilitySnapshotRecord) -> Result<()>,
{
    if kinds.is_empty() {
        return Ok((0, Vec::new()));
    }
    if kinds
        .iter()
        .any(|kind| !is_token_event_fingerprint_kind(kind))
    {
        anyhow::bail!("snapshot fingerprint stream only supports token event kinds");
    }

    let params: [&(dyn tokio_postgres::types::ToSql + Sync); 1] = [&kinds];
    // Keep the fingerprint's canonical UUID order. The report path sorts parsed events by
    // created_at before use, so this ordering does not alter report semantics.
    let rows = client
        .query_raw(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms,
                payload_sha256
            FROM ami.observability_snapshots
            WHERE snapshot_kind = ANY($1::text[])
            ORDER BY snapshot_kind ASC, snapshot_id ASC
            "#,
            params,
        )
        .await
        .context("failed to start consistent token event snapshot stream")?;
    futures_util::pin_mut!(rows);

    let mut row_count = 0_usize;
    let mut visitor_error = None;
    let mut summaries = Vec::new();
    let mut current_kind: Option<String> = None;
    let mut current_count = 0_i64;
    let mut current_latest: Option<i64> = None;
    let mut current_hasher = Sha256::new();
    let mut current_fingerprint_row_seen = false;

    while let Some(row) = rows
        .try_next()
        .await
        .context("failed while streaming consistent token event snapshot")?
    {
        row_count += 1;
        let snapshot_id: Uuid = row.get(0);
        let snapshot_id_text = snapshot_id.to_string();
        let snapshot_kind: String = row.get(1);
        let created_at_epoch_ms: i64 = row.get(3);
        let payload_sha256: String = row.get(4);

        if current_kind
            .as_deref()
            .is_some_and(|kind| kind != snapshot_kind)
        {
            finish_observability_snapshot_summary(
                &mut summaries,
                current_kind.take().expect("checked current kind"),
                current_count,
                current_latest,
                &current_hasher,
                current_fingerprint_row_seen,
            );
            current_count = 0;
            current_latest = None;
            current_hasher = Sha256::new();
            current_fingerprint_row_seen = false;
        }
        if current_kind.is_none() {
            current_kind = Some(snapshot_kind.clone());
        }
        current_count = current_count.saturating_add(1);
        current_latest = Some(
            current_latest
                .map(|latest| latest.max(created_at_epoch_ms))
                .unwrap_or(created_at_epoch_ms),
        );
        update_observability_content_fingerprint(
            &mut current_hasher,
            &mut current_fingerprint_row_seen,
            &snapshot_id_text,
            created_at_epoch_ms,
            &payload_sha256,
        );

        // Drain the result stream even after a visitor error to keep the PostgreSQL connection
        // usable. Do not accumulate payload-bearing records when parsing has already failed.
        if visitor_error.is_none() {
            visitor_error = visitor(ObservabilitySnapshotRecord {
                snapshot_id,
                snapshot_kind,
                payload: row.get(2),
                created_at_epoch_ms,
            })
            .err();
        }
    }

    if let Some(error) = visitor_error {
        return Err(error).context("failed to parse a consistent token event snapshot");
    }
    if let Some(kind) = current_kind {
        finish_observability_snapshot_summary(
            &mut summaries,
            kind,
            current_count,
            current_latest,
            &current_hasher,
            current_fingerprint_row_seen,
        );
    }
    summaries.sort_by(|left, right| left.snapshot_kind.cmp(&right.snapshot_kind));
    Ok((row_count, summaries))
}

/// Stream all token-event metadata in one statement snapshot, attaching payloads only for the
/// newest recent_limit rows. The full metadata stream supplies an exact content fingerprint;
/// the bounded payload subset can be used for the current-session fast path without mixing a
/// separately queried fingerprint with event rows from another snapshot.
pub async fn visit_token_event_metadata_with_recent_payloads<F>(
    client: &Client,
    kinds: &[&str],
    recent_limit: i64,
    mut visitor: F,
) -> Result<(usize, usize, Vec<ObservabilitySnapshotKindSummary>)>
where
    F: FnMut(ObservabilitySnapshotRecord, i64) -> Result<()>,
{
    if kinds.is_empty() {
        return Ok((0, 0, Vec::new()));
    }
    if kinds
        .iter()
        .any(|kind| !is_token_event_fingerprint_kind(kind))
    {
        anyhow::bail!("recent-payload metadata stream only supports token event kinds");
    }

    let params: [&(dyn tokio_postgres::types::ToSql + Sync); 2] = [&kinds, &recent_limit.max(0)];
    let rows = client
        .query_raw(
            r#"
            WITH recent_unranked AS MATERIALIZED (
                SELECT snapshot_id, snapshot_kind, payload, created_at
                FROM ami.observability_snapshots
                WHERE snapshot_kind = ANY($1::text[])
                ORDER BY created_at DESC, snapshot_kind ASC, snapshot_id ASC
                LIMIT $2
            ),
            recent AS MATERIALIZED (
                SELECT
                    snapshot_id,
                    snapshot_kind,
                    payload,
                    ROW_NUMBER() OVER (
                        ORDER BY created_at DESC, snapshot_kind ASC, snapshot_id ASC
                    )::bigint AS recent_rank
                FROM recent_unranked
            ),
            metadata AS MATERIALIZED (
                SELECT
                    snapshot_id,
                    snapshot_kind,
                    (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms,
                    payload_sha256
                FROM ami.observability_snapshots
                WHERE snapshot_kind = ANY($1::text[])
            )
            SELECT
                metadata.snapshot_id,
                metadata.snapshot_kind,
                metadata.created_at_epoch_ms,
                metadata.payload_sha256,
                recent.payload,
                recent.recent_rank
            FROM metadata
            LEFT JOIN recent USING (snapshot_id)
            ORDER BY metadata.snapshot_kind ASC, metadata.snapshot_id ASC
            "#,
            params,
        )
        .await
        .context("failed to start consistent recent-session token event stream")?;
    futures_util::pin_mut!(rows);

    let mut row_count = 0_usize;
    let mut recent_row_count = 0_usize;
    let mut visitor_error = None;
    let mut summaries = Vec::new();
    let mut current_kind: Option<String> = None;
    let mut current_count = 0_i64;
    let mut current_latest: Option<i64> = None;
    let mut current_hasher = Sha256::new();
    let mut current_fingerprint_row_seen = false;

    while let Some(row) = rows
        .try_next()
        .await
        .context("failed while streaming consistent recent-session token metadata")?
    {
        row_count += 1;
        let snapshot_id: Uuid = row.get(0);
        let snapshot_id_text = snapshot_id.to_string();
        let snapshot_kind: String = row.get(1);
        let created_at_epoch_ms: i64 = row.get(2);
        let payload_sha256: String = row.get(3);

        if current_kind
            .as_deref()
            .is_some_and(|kind| kind != snapshot_kind)
        {
            finish_observability_snapshot_summary(
                &mut summaries,
                current_kind.take().expect("checked current kind"),
                current_count,
                current_latest,
                &current_hasher,
                current_fingerprint_row_seen,
            );
            current_count = 0;
            current_latest = None;
            current_hasher = Sha256::new();
            current_fingerprint_row_seen = false;
        }
        if current_kind.is_none() {
            current_kind = Some(snapshot_kind.clone());
        }
        current_count = current_count.saturating_add(1);
        current_latest = Some(
            current_latest
                .map(|latest| latest.max(created_at_epoch_ms))
                .unwrap_or(created_at_epoch_ms),
        );
        update_observability_content_fingerprint(
            &mut current_hasher,
            &mut current_fingerprint_row_seen,
            &snapshot_id_text,
            created_at_epoch_ms,
            &payload_sha256,
        );

        let recent_rank: Option<i64> = row.get(5);
        if let Some(recent_rank) = recent_rank {
            recent_row_count += 1;
            if visitor_error.is_none() {
                let payload: Value = row
                    .get::<_, Option<Value>>(4)
                    .ok_or_else(|| anyhow!("recent rank row missing its payload"))?;
                visitor_error = visitor(
                    ObservabilitySnapshotRecord {
                        snapshot_id,
                        snapshot_kind,
                        payload,
                        created_at_epoch_ms,
                    },
                    recent_rank,
                )
                .err();
            }
        }
    }

    if let Some(error) = visitor_error {
        return Err(error).context("failed to parse recent token event payload");
    }
    if let Some(kind) = current_kind {
        finish_observability_snapshot_summary(
            &mut summaries,
            kind,
            current_count,
            current_latest,
            &current_hasher,
            current_fingerprint_row_seen,
        );
    }
    summaries.sort_by(|left, right| left.snapshot_kind.cmp(&right.snapshot_kind));
    Ok((row_count, recent_row_count, summaries))
}

pub async fn list_observability_snapshots_by_kind_for_scope(
    client: &Client,
    snapshot_kind: &str,
    payload_root: &str,
    project_code: &str,
    namespace_code: &str,
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    let limit = limit.unwrap_or(i64::MAX);
    let scoped_rows = query_observability_snapshots_by_kind_for_scope_index_only(
        client,
        snapshot_kind,
        project_code,
        namespace_code,
        limit,
    )
    .await
    .with_context(|| {
        format!(
            "failed to list scoped observability snapshots (indexed scope path) for {}::{}::{}",
            snapshot_kind, project_code, namespace_code
        )
    })?;
    if !scoped_rows.is_empty() {
        return Ok(scoped_rows);
    }
    let fallback_rows = client
        .query(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
              AND (
                    (scope_project_code = $2 AND scope_namespace_code = $3)
                    OR (
                        payload #>> ARRAY[$4, 'project', 'code'] = $2
                        AND payload #>> ARRAY[$4, 'namespace', 'code'] = $3
                    )
                  )
            ORDER BY COALESCE(
                        captured_at_epoch_ms,
                        NULLIF(payload #>> ARRAY[$4, 'captured_at_epoch_ms'], '')::bigint,
                        NULLIF(payload #>> ARRAY[$4, 'imported_at_epoch_ms'], '')::bigint,
                        CASE
                            WHEN NULLIF(payload #>> ARRAY[$4, 'created_at_epoch_s'], '') IS NULL
                                THEN NULL
                            ELSE (NULLIF(payload #>> ARRAY[$4, 'created_at_epoch_s'], '')::bigint * 1000)
                        END,
                        (EXTRACT(EPOCH FROM created_at) * 1000)::bigint
                     ) DESC,
                     created_at DESC
            LIMIT $5
            "#,
            &[
                &snapshot_kind,
                &project_code,
                &namespace_code,
                &payload_root,
                &limit,
            ],
        )
        .await
        .with_context(|| {
            format!(
                "failed to list scoped observability snapshots (payload fallback path) for {}::{}::{}",
                snapshot_kind, project_code, namespace_code
            )
        })?;
    Ok(fallback_rows
        .into_iter()
        .map(|row| ObservabilitySnapshotRecord {
            snapshot_id: row.get(0),
            snapshot_kind: row.get(1),
            payload: row.get(2),
            created_at_epoch_ms: row.get(3),
        })
        .collect())
}

pub async fn list_observability_snapshots_by_kind_for_scope_index_only(
    client: &Client,
    snapshot_kind: &str,
    project_code: &str,
    namespace_code: &str,
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    let limit = limit.unwrap_or(i64::MAX);
    let rows = query_observability_snapshots_by_kind_for_scope_index_only(
        client,
        snapshot_kind,
        project_code,
        namespace_code,
        limit,
    )
    .await
    .with_context(|| {
        format!(
            "failed to list scoped observability snapshots (index-only api) for {}::{}::{}",
            snapshot_kind, project_code, namespace_code
        )
    })?;
    Ok(rows)
}

async fn query_observability_snapshots_by_kind_for_scope_index_only(
    client: &Client,
    snapshot_kind: &str,
    project_code: &str,
    namespace_code: &str,
    limit: i64,
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    let rows = client
        .query(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
              AND scope_project_code = $2
              AND scope_namespace_code = $3
            ORDER BY COALESCE(captured_at_epoch_ms, (EXTRACT(EPOCH FROM created_at) * 1000)::bigint) DESC,
                     created_at DESC
            LIMIT $4
            "#,
            &[&snapshot_kind, &project_code, &namespace_code, &limit],
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| ObservabilitySnapshotRecord {
            snapshot_id: row.get(0),
            snapshot_kind: row.get(1),
            payload: row.get(2),
            created_at_epoch_ms: row.get(3),
        })
        .collect())
}

pub async fn list_latest_observability_snapshots_by_payload_string_field(
    client: &Client,
    snapshot_kind: &str,
    payload_root: &str,
    field_name: &str,
    values: &[String],
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    if values.is_empty() {
        return Ok(Vec::new());
    }
    let rows = client
        .query(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
              AND payload #>> ARRAY[$2, $3] = ANY($4::text[])
            ORDER BY created_at DESC
            "#,
            &[&snapshot_kind, &payload_root, &field_name, &values],
        )
        .await
        .context("failed to list latest observability snapshots by payload string field")?;
    Ok(rows
        .into_iter()
        .map(|row| ObservabilitySnapshotRecord {
            snapshot_id: row.get(0),
            snapshot_kind: row.get(1),
            payload: row.get(2),
            created_at_epoch_ms: row.get(3),
        })
        .collect())
}

pub async fn list_observability_snapshots_by_payload_text_array_overlap(
    client: &Client,
    snapshot_kind: &str,
    payload_root: &str,
    field_name: &str,
    values: &[String],
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    if values.is_empty() {
        return Ok(Vec::new());
    }
    let rows = client
        .query(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
              AND EXISTS (
                    SELECT 1
                    FROM jsonb_array_elements_text(
                        COALESCE(payload #> ARRAY[$2, $3], '[]'::jsonb)
                    ) AS item(value)
                    WHERE item.value = ANY($4::text[])
                )
            ORDER BY created_at DESC
            "#,
            &[&snapshot_kind, &payload_root, &field_name, &values],
        )
        .await
        .context("failed to list observability snapshots by payload text array overlap")?;
    Ok(rows
        .into_iter()
        .map(|row| ObservabilitySnapshotRecord {
            snapshot_id: row.get(0),
            snapshot_kind: row.get(1),
            payload: row.get(2),
            created_at_epoch_ms: row.get(3),
        })
        .collect())
}

pub async fn list_scoped_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
    project_code: &str,
    namespace_code: &str,
    limit: Option<i64>,
) -> Result<Vec<ObservabilitySnapshotRecord>> {
    if kinds.is_empty() {
        return Ok(Vec::new());
    }
    let limit = limit.unwrap_or(i64::MAX);
    let rows = client
        .query(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_kind = ANY($1::text[])
              AND scope_project_code = $2
              AND scope_namespace_code = $3
            ORDER BY created_at DESC
            LIMIT $4
            "#,
            &[&kinds, &project_code, &namespace_code, &limit],
        )
        .await
        .context("failed to list scoped observability snapshots by kinds")?;
    Ok(rows
        .into_iter()
        .map(|row| ObservabilitySnapshotRecord {
            snapshot_id: row.get(0),
            snapshot_kind: row.get(1),
            payload: row.get(2),
            created_at_epoch_ms: row.get(3),
        })
        .collect())
}

pub async fn latest_clean_benchmark_snapshot_payload(
    client: &Client,
    snapshot_kind: &str,
    payload_root: &str,
) -> Result<Option<Value>> {
    let row = client
        .query_opt(
            r#"
            SELECT payload
            FROM ami.observability_snapshots
            WHERE snapshot_kind = $1
              AND jsonb_typeof(payload -> $2) = 'object'
              AND COALESCE((payload -> $2 ->> 'record_live_context')::boolean, false) = false
              AND COALESCE((payload -> $2 ->> 'publish_benchmark_snapshot')::boolean, true) = true
              AND COALESCE(payload -> '_observability' ->> 'source_class', 'benchmark') = 'benchmark'
            ORDER BY created_at DESC
            LIMIT 1
            "#,
            &[&snapshot_kind, &payload_root],
        )
        .await
        .context("failed to fetch latest clean benchmark snapshot payload")?;
    Ok(row.map(|row| row.get(0)))
}

pub async fn summarize_observability_snapshots_by_kinds(
    client: &Client,
    kinds: &[&str],
) -> Result<Vec<ObservabilitySnapshotKindSummary>> {
    if kinds.is_empty() {
        return Ok(Vec::new());
    }

    let fingerprint_kinds = kinds
        .iter()
        .copied()
        .filter(|kind| is_token_event_fingerprint_kind(kind))
        .collect::<Vec<_>>();
    let aggregate_kinds = kinds
        .iter()
        .copied()
        .filter(|kind| !is_token_event_fingerprint_kind(kind))
        .collect::<Vec<_>>();

    // Large non-token kinds (for example working_state_event) stay a single server-side
    // aggregate. They are not streamed row by row into the client.
    if fingerprint_kinds.is_empty() {
        let rows = client
            .query(
                r#"
                SELECT
                    snapshot_kind,
                    COUNT(*)::bigint AS snapshots_count,
                    MAX((EXTRACT(EPOCH FROM created_at) * 1000)::bigint) AS latest_created_at_epoch_ms
                FROM ami.observability_snapshots
                WHERE snapshot_kind = ANY($1::text[])
                GROUP BY snapshot_kind
                ORDER BY snapshot_kind ASC
                "#,
                &[&aggregate_kinds],
            )
            .await
            .context("failed to aggregate non-token observability snapshot summary")?;
        return Ok(rows
            .into_iter()
            .map(|row| ObservabilitySnapshotKindSummary {
                snapshot_kind: row.get(0),
                snapshots_count: row.get(1),
                latest_created_at_epoch_ms: row.get(2),
                content_fingerprint: None,
            })
            .collect());
    }

    // The common dashboard path has token kinds only; keep rows in the covering index's native
    // (snapshot_kind, UUID) order and avoid a UNION sort. For mixed callers, the UNION branch
    // keeps both kinds in one PostgreSQL statement snapshot.
    let rows = if aggregate_kinds.is_empty() {
        let params: [&(dyn tokio_postgres::types::ToSql + Sync); 1] = [&(&fingerprint_kinds[..])];
        client
            .query_raw(
                r#"
                SELECT
                    snapshot_kind,
                    snapshot_id::text AS snapshot_id_text,
                    (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms,
                    payload_sha256,
                    NULL::bigint AS snapshots_count,
                    NULL::bigint AS latest_created_at_epoch_ms,
                    snapshot_id AS snapshot_id_order
                FROM ami.observability_snapshots
                WHERE snapshot_kind = ANY($1::text[])
                ORDER BY snapshot_kind ASC, snapshot_id ASC
                "#,
                params,
            )
            .await
            .context("failed to start streamed token-event metadata summary")?
    } else {
        let params: [&(dyn tokio_postgres::types::ToSql + Sync); 2] =
            [&(&fingerprint_kinds[..]), &(&aggregate_kinds[..])];
        client
            .query_raw(
                r#"
                WITH token_metadata AS (
                    SELECT
                        snapshot_kind,
                        snapshot_id::text AS snapshot_id_text,
                        snapshot_id AS snapshot_id_order,
                        (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms,
                        payload_sha256,
                        NULL::bigint AS snapshots_count,
                        NULL::bigint AS latest_created_at_epoch_ms
                    FROM ami.observability_snapshots
                    WHERE snapshot_kind = ANY($1::text[])
                ),
                other_summaries AS (
                    SELECT
                        snapshot_kind,
                        NULL::text AS snapshot_id_text,
                        NULL::uuid AS snapshot_id_order,
                        NULL::bigint AS created_at_epoch_ms,
                        NULL::text AS payload_sha256,
                        COUNT(*)::bigint AS snapshots_count,
                        MAX((EXTRACT(EPOCH FROM created_at) * 1000)::bigint) AS latest_created_at_epoch_ms
                    FROM ami.observability_snapshots
                    WHERE snapshot_kind = ANY($2::text[])
                    GROUP BY snapshot_kind
                )
                SELECT
                    snapshot_kind,
                    snapshot_id_text,
                    created_at_epoch_ms,
                    payload_sha256,
                    snapshots_count,
                    latest_created_at_epoch_ms,
                    snapshot_id_order
                FROM token_metadata
                UNION ALL
                SELECT
                    snapshot_kind,
                    snapshot_id_text,
                    created_at_epoch_ms,
                    payload_sha256,
                    snapshots_count,
                    latest_created_at_epoch_ms,
                    snapshot_id_order
                FROM other_summaries
                ORDER BY snapshot_kind ASC, snapshot_id_order ASC NULLS LAST
                "#,
                params,
            )
            .await
            .context("failed to start streamed observability snapshot metadata summary")?
    };
    futures_util::pin_mut!(rows);

    let mut summaries = Vec::new();
    let mut current_kind: Option<String> = None;
    let mut current_count = 0_i64;
    let mut current_latest: Option<i64> = None;
    let mut current_hasher = Sha256::new();
    let mut current_fingerprint_row_seen = false;

    while let Some(row) = rows
        .try_next()
        .await
        .context("failed while streaming observability snapshot metadata summary")?
    {
        let snapshot_kind: String = row.get(0);
        let snapshot_id: Option<String> = row.get(1);
        if let Some(snapshot_id) = snapshot_id {
            if current_kind
                .as_deref()
                .is_some_and(|kind| kind != snapshot_kind)
            {
                finish_observability_snapshot_summary(
                    &mut summaries,
                    current_kind.take().expect("checked current kind"),
                    current_count,
                    current_latest,
                    &current_hasher,
                    current_fingerprint_row_seen,
                );
                current_count = 0;
                current_latest = None;
                current_hasher = Sha256::new();
                current_fingerprint_row_seen = false;
            }
            if current_kind.is_none() {
                current_kind = Some(snapshot_kind);
            }

            let created_at_epoch_ms: i64 = row
                .get::<_, Option<i64>>(2)
                .expect("token metadata row must include created_at");
            let payload_sha256: String = row
                .get::<_, Option<String>>(3)
                .expect("token metadata row must include payload_sha256");
            current_count = current_count.saturating_add(1);
            current_latest = Some(
                current_latest
                    .map(|latest| latest.max(created_at_epoch_ms))
                    .unwrap_or(created_at_epoch_ms),
            );
            update_observability_content_fingerprint(
                &mut current_hasher,
                &mut current_fingerprint_row_seen,
                &snapshot_id,
                created_at_epoch_ms,
                &payload_sha256,
            );
        } else {
            if let Some(kind) = current_kind.take() {
                finish_observability_snapshot_summary(
                    &mut summaries,
                    kind,
                    current_count,
                    current_latest,
                    &current_hasher,
                    current_fingerprint_row_seen,
                );
                current_count = 0;
                current_latest = None;
                current_hasher = Sha256::new();
                current_fingerprint_row_seen = false;
            }
            summaries.push(ObservabilitySnapshotKindSummary {
                snapshot_kind,
                snapshots_count: row
                    .get::<_, Option<i64>>(4)
                    .expect("aggregate row must include snapshots_count"),
                latest_created_at_epoch_ms: row.get(5),
                content_fingerprint: None,
            });
        }
    }

    if let Some(kind) = current_kind {
        finish_observability_snapshot_summary(
            &mut summaries,
            kind,
            current_count,
            current_latest,
            &current_hasher,
            current_fingerprint_row_seen,
        );
    }
    summaries.sort_by(|left, right| left.snapshot_kind.cmp(&right.snapshot_kind));
    Ok(summaries)
}

fn is_token_event_fingerprint_kind(snapshot_kind: &str) -> bool {
    matches!(snapshot_kind, "token_budget_event" | "token_benchmark")
}

fn update_observability_content_fingerprint(
    hasher: &mut Sha256,
    has_rows: &mut bool,
    snapshot_id: &str,
    created_at_epoch_ms: i64,
    payload_sha256: &str,
) {
    if *has_rows {
        hasher.update(b",");
    }
    hasher.update(snapshot_id.as_bytes());
    hasher.update(b":");
    hasher.update(created_at_epoch_ms.to_string().as_bytes());
    hasher.update(b":");
    hasher.update(payload_sha256.as_bytes());
    *has_rows = true;
}

fn finish_observability_snapshot_summary(
    summaries: &mut Vec<ObservabilitySnapshotKindSummary>,
    snapshot_kind: String,
    snapshots_count: i64,
    latest_created_at_epoch_ms: Option<i64>,
    hasher: &Sha256,
    fingerprint_row_seen: bool,
) {
    summaries.push(ObservabilitySnapshotKindSummary {
        snapshot_kind: snapshot_kind.clone(),
        snapshots_count,
        latest_created_at_epoch_ms,
        content_fingerprint: if is_token_event_fingerprint_kind(&snapshot_kind)
            && fingerprint_row_seen
        {
            Some(format!("{:x}", hasher.clone().finalize()))
        } else {
            None
        },
    });
}

pub async fn list_observability_snapshots_older_than(
    client: &Client,
    cutoff_epoch_ms: i64,
    limit: Option<i64>,
) -> Result<Vec<ObservabilityRetentionCandidate>> {
    let limit = limit.unwrap_or(i64::MAX);
    let rows = client
        .query(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                COALESCE(source_kind, '') AS source_kind,
                COALESCE(source_class, '') AS source_class,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms,
                captured_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE COALESCE(
                    captured_at_epoch_ms,
                    (EXTRACT(EPOCH FROM created_at) * 1000)::bigint
                  ) <= $1
              -- Снимки, на которые ссылаются restore_packs/task_events/memory_provenance, удалять
              -- нельзя; без этого фильтра самые старые такие снимки навсегда забивают окно LIMIT
              -- и просроченные неиспользуемые снимки никогда не доходят до удаления.
              AND NOT EXISTS (SELECT 1 FROM ami.restore_packs rp WHERE rp.source_snapshot_id = ami.observability_snapshots.snapshot_id)
              AND NOT EXISTS (SELECT 1 FROM ami.task_events te WHERE te.source_snapshot_id = ami.observability_snapshots.snapshot_id)
              AND NOT EXISTS (SELECT 1 FROM ami.memory_provenance mp WHERE mp.source_snapshot_id = ami.observability_snapshots.snapshot_id)
            ORDER BY COALESCE(
                    captured_at_epoch_ms,
                    (EXTRACT(EPOCH FROM created_at) * 1000)::bigint
                  ) ASC
            LIMIT $2
            "#,
            &[&cutoff_epoch_ms, &limit],
        )
        .await
        .context("failed to list aged observability snapshots")?;
    Ok(rows
        .into_iter()
        .map(|row| ObservabilityRetentionCandidate {
            snapshot_id: row.get(0),
            snapshot_kind: row.get(1),
            payload: row.get(2),
            source_kind: row.get(3),
            source_class: row.get(4),
            created_at_epoch_ms: row.get(5),
            captured_at_epoch_ms: row.get(6),
        })
        .collect())
}

pub async fn delete_observability_snapshots_by_ids(
    client: &Client,
    snapshot_ids: &[Uuid],
) -> Result<u64> {
    if snapshot_ids.is_empty() {
        return Ok(0);
    }
    client
        .execute(
            r#"
            WITH candidate_snapshot_ids AS (
                SELECT DISTINCT unnest($1::uuid[]) AS snapshot_id
            )
            DELETE FROM ami.observability_snapshots AS snapshot
            USING candidate_snapshot_ids AS candidate
            WHERE snapshot.snapshot_id = candidate.snapshot_id
              AND NOT EXISTS (
                    SELECT 1
                    FROM ami.memory_provenance AS memory_provenance
                    WHERE memory_provenance.source_snapshot_id = snapshot.snapshot_id
                )
              AND NOT EXISTS (
                    SELECT 1
                    FROM ami.task_events AS task_events
                    WHERE task_events.source_snapshot_id = snapshot.snapshot_id
                )
              AND NOT EXISTS (
                    SELECT 1
                    FROM ami.restore_packs AS restore_packs
                    WHERE restore_packs.source_snapshot_id = snapshot.snapshot_id
                )
            "#,
            &[&snapshot_ids],
        )
        .await
        .context("failed to delete observability snapshots by ids")
}

pub async fn update_observability_snapshot_payload(
    client: &Client,
    snapshot_id: &Uuid,
    payload: &Value,
) -> Result<()> {
    let row = client
        .query_opt(
            r#"
            SELECT snapshot_kind, payload
            FROM ami.observability_snapshots
            WHERE snapshot_id = $1
            "#,
            &[snapshot_id],
        )
        .await
        .context("failed to load observability snapshot metadata before update")?
        .ok_or_else(|| anyhow!("observability snapshot not found: {snapshot_id}"))?;
    let snapshot_kind: String = row.get(0);
    let existing_payload: Value = row.get(1);
    let (stored_payload, meta) = prepare_observability_payload(&snapshot_kind, payload)?;
    if !validate_observability_update(
        &snapshot_kind,
        snapshot_id,
        &existing_payload,
        &stored_payload,
    )? {
        return Ok(());
    }
    client
        .execute(
            r#"
            UPDATE ami.observability_snapshots
            SET payload = $2,
                event_key = $3,
                source_event_id = $4,
                source_kind = $5,
                source_class = $6,
                scope_project_code = $7,
                scope_namespace_code = $8,
                captured_at_epoch_ms = $9,
                payload_sha256 = $10,
                last_seen_at = now()
            WHERE snapshot_id = $1
            "#,
            &[
                snapshot_id,
                &stored_payload,
                &meta.event_key,
                &meta.source_event_id,
                &meta.source_kind,
                &meta.source_class,
                &meta.scope_project_code,
                &meta.scope_namespace_code,
                &meta.captured_at_epoch_ms,
                &meta.payload_sha256,
            ],
        )
        .await
        .context("failed to update observability snapshot payload")?;
    Ok(())
}

pub async fn get_observability_snapshot_record(
    client: &Client,
    snapshot_id: &Uuid,
) -> Result<Option<ObservabilitySnapshotRecord>> {
    let row = client
        .query_opt(
            r#"
            SELECT
                snapshot_id,
                snapshot_kind,
                payload,
                (EXTRACT(EPOCH FROM created_at) * 1000)::bigint AS created_at_epoch_ms
            FROM ami.observability_snapshots
            WHERE snapshot_id = $1
            "#,
            &[snapshot_id],
        )
        .await
        .context("failed to fetch observability snapshot by id")?;
    Ok(row.map(|row| ObservabilitySnapshotRecord {
        snapshot_id: row.get(0),
        snapshot_kind: row.get(1),
        payload: row.get(2),
        created_at_epoch_ms: row.get(3),
    }))
}

pub(super) fn observability_conflict_error(
    snapshot_kind: &str,
    meta: &ObservabilityInsertMeta,
    existing_snapshot_id: Uuid,
    existing_source_event_id: Option<&str>,
    existing_captured_at_epoch_ms: Option<i64>,
) -> anyhow::Error {
    if meta.source_event_id.is_some()
        && meta.source_event_id.as_deref() == existing_source_event_id
        && meta
            .captured_at_epoch_ms
            .zip(existing_captured_at_epoch_ms)
            .is_some_and(|(incoming, existing)| incoming > existing)
    {
        anyhow!(
            "observability anti-replay blocked newer divergent payload for immutable event {} :: {}",
            snapshot_kind,
            meta.event_key
        )
    } else {
        anyhow!(
            "observability idempotency blocked divergent payload for {} :: {} (existing snapshot {})",
            snapshot_kind,
            meta.event_key,
            existing_snapshot_id
        )
    }
}

fn extract_sqlstate_code(error: &Error) -> Option<String> {
    if let Some(pg_error) = error.downcast_ref::<tokio_postgres::Error>() {
        return pg_error
            .as_db_error()
            .map(|db_error| db_error.code().code().to_string());
    }
    for cause in error.chain() {
        if let Some(pg_error) = cause.downcast_ref::<tokio_postgres::Error>() {
            return pg_error
                .as_db_error()
                .map(|db_error| db_error.code().code().to_string());
        }
    }
    None
}

#[cfg(test)]
fn forced_observability_insert_error_for_tests(
    snapshot_kind: &str,
    event_key: &str,
    write_may_have_succeeded: bool,
) -> Option<ObservabilityInsertError> {
    let raw = std::env::var("AMAI_TEST_FORCE_OBSERVABILITY_INSERT_FAILURE").ok()?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (phase_raw, sqlstate_raw) = trimmed.split_once(':').unwrap_or((trimmed, "XX000"));
    let sqlstate_code = Some(sqlstate_raw.trim().to_string());
    match phase_raw.trim() {
        "before_write" if !write_may_have_succeeded => {
            Some(ObservabilityInsertError::before_write_with_sqlstate(
                snapshot_kind,
                event_key,
                sqlstate_code,
                anyhow!(
                    "forced observability insert failure for tests snapshot_kind={} event_key={} phase=before_write sqlstate={}",
                    snapshot_kind,
                    event_key,
                    sqlstate_raw.trim()
                ),
            ))
        }
        "outcome_unknown_after_write" if write_may_have_succeeded => {
            Some(ObservabilityInsertError::outcome_unknown_after_write(
                snapshot_kind,
                event_key,
                sqlstate_code,
                anyhow!(
                    "forced observability insert failure for tests snapshot_kind={} event_key={} phase=outcome_unknown_after_write sqlstate={}",
                    snapshot_kind,
                    event_key,
                    sqlstate_raw.trim()
                ),
            ))
        }
        _ => None,
    }
}

pub(super) fn validate_observability_update(
    snapshot_kind: &str,
    snapshot_id: &Uuid,
    existing_payload: &Value,
    stored_payload: &Value,
) -> Result<bool> {
    if existing_payload == stored_payload {
        return Ok(false);
    }
    if existing_payload["_observability"]["immutable_snapshot"].as_bool() == Some(true) {
        return Err(anyhow!(
            "observability snapshot is immutable and cannot be updated: {snapshot_kind} / {snapshot_id}"
        ));
    }
    Ok(true)
}

pub(super) fn prepare_observability_payload(
    snapshot_kind: &str,
    payload: &Value,
) -> Result<(Value, ObservabilityInsertMeta)> {
    validate_snapshot_payload_shape(snapshot_kind, payload)?;
    let payload_sha256 = hex_sha256(
        &serde_json::to_vec(payload).context("failed to serialize observability payload")?,
    );
    let source_event_id = extract_first_string(
        payload,
        &[
            &["_observability", "source_event_id"],
            &["token_budget_event", "event_id"],
            &["working_state_event", "event_id"],
            &["working_state_event", "context_pack_id"],
            &["context_pack_id"],
        ],
    );
    let source_kind = extract_first_string(
        payload,
        &[
            &["_observability", "source_kind"],
            &["token_budget_event", "source_kind"],
            &["working_state_event", "source_kind"],
            &["continuity_handoff", "source_kind"],
        ],
    )
    .unwrap_or_else(|| snapshot_kind.to_string());
    let source_class = observability_source_class(snapshot_kind, payload).to_string();
    let scope_project_code = extract_first_string(
        payload,
        &[
            &["_observability", "scope_project_code"],
            &["project", "code"],
            &["working_state_restore", "project", "code"],
            &["working_state_event", "project", "code"],
            &["continuity_import", "project", "code"],
            &["continuity_handoff", "project", "code"],
            &["token_budget_event", "project_code"],
            &["token_budget_event", "project"],
            &["benchmark", "project"],
            &["accuracy_verification", "project"],
            &["load_verification", "project"],
            &["cold_benchmark", "project"],
        ],
    );
    let scope_namespace_code = extract_first_string(
        payload,
        &[
            &["_observability", "scope_namespace_code"],
            &["namespace", "code"],
            &["working_state_restore", "namespace", "code"],
            &["working_state_event", "namespace", "code"],
            &["continuity_import", "namespace", "code"],
            &["continuity_handoff", "namespace", "code"],
            &["token_budget_event", "namespace_code"],
            &["token_budget_event", "namespace"],
            &["benchmark", "namespace"],
            &["accuracy_verification", "namespace"],
            &["load_verification", "namespace"],
        ],
    );
    let captured_at_epoch_ms = extract_first_i64(
        payload,
        &[
            &["_observability", "captured_at_epoch_ms"],
            &["captured_at_epoch_ms"],
            &["working_state_restore", "captured_at_epoch_ms"],
            &["working_state_event", "recorded_at_epoch_ms"],
            &["token_budget_event", "created_at_epoch_ms"],
            &["continuity_import", "imported_at_epoch_ms"],
            &["continuity_thread_index", "captured_at_epoch_ms"],
            &["continuity_handoff", "captured_at_epoch_ms"],
            &["benchmark", "captured_at_epoch_ms"],
            &["accuracy_verification", "captured_at_epoch_ms"],
            &["load_verification", "captured_at_epoch_ms"],
            &["cold_benchmark", "captured_at_epoch_ms"],
        ],
    );
    let event_key = source_event_id
        .clone()
        .unwrap_or_else(|| format!("sha256:{payload_sha256}"));
    let policy_meta =
        observability_policy::policy_metadata(snapshot_kind, payload, &source_kind, &source_class)?;
    let meta = ObservabilityInsertMeta {
        event_key: event_key.clone(),
        source_event_id,
        source_kind: source_kind.clone(),
        source_class: source_class.clone(),
        scope_project_code: scope_project_code.clone(),
        scope_namespace_code: scope_namespace_code.clone(),
        captured_at_epoch_ms,
        payload_sha256: payload_sha256.clone(),
    };

    let mut stored_payload = payload.clone();
    if let Some(object) = stored_payload.as_object_mut() {
        let mut observability_meta = object
            .get("_observability")
            .cloned()
            .filter(|value| value.is_object())
            .unwrap_or_else(|| json!({}));
        let observability_meta_object = observability_meta
            .as_object_mut()
            .expect("observability meta initialized as object");
        for (key, value) in json!({
            "snapshot_kind": snapshot_kind,
            "event_key": event_key,
            "source_event_id": meta.source_event_id,
            "source_kind": source_kind,
            "source_class": source_class,
            "scope_project_code": scope_project_code,
            "scope_namespace_code": scope_namespace_code,
            "captured_at_epoch_ms": captured_at_epoch_ms,
            "payload_sha256": payload_sha256,
            "replay_protected": meta.source_event_id.is_some(),
        })
        .as_object()
        .expect("observability base metadata object")
        {
            observability_meta_object.insert(key.clone(), value.clone());
        }
        for (key, value) in policy_meta
            .as_object()
            .expect("observability policy metadata object")
        {
            observability_meta_object.insert(key.clone(), value.clone());
        }
        object.insert("_observability".to_string(), observability_meta);
    }

    Ok((stored_payload, meta))
}

fn validate_snapshot_payload_shape(snapshot_kind: &str, payload: &Value) -> Result<()> {
    if snapshot_kind != "working_state_restore" {
        return Ok(());
    }
    let restore = payload
        .get("working_state_restore")
        .and_then(Value::as_object)
        .ok_or_else(|| {
            anyhow!("working_state_restore observability payload must include object root")
        })?;
    let project_code = restore
        .get("project")
        .and_then(Value::as_object)
        .and_then(|project| project.get("code"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            anyhow!("working_state_restore observability payload must include project.code")
        })?;
    let namespace_code = restore
        .get("namespace")
        .and_then(Value::as_object)
        .and_then(|namespace| namespace.get("code"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            anyhow!("working_state_restore observability payload must include namespace.code")
        })?;
    let _ = (project_code, namespace_code);
    if restore.get("captured_at_epoch_ms").is_some() && !restore["captured_at_epoch_ms"].is_i64() {
        return Err(anyhow!(
            "working_state_restore observability payload captured_at_epoch_ms must be integer"
        ));
    }
    if let Some(source_event_id) = payload["_observability"]["source_event_id"].as_str() {
        let authoritative_event_id = restore
            .get("state_lineage")
            .and_then(Value::as_object)
            .and_then(|lineage| lineage.get("authoritative_event_id"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                anyhow!(
                    "working_state_restore observability payload must include state_lineage.authoritative_event_id when _observability.source_event_id is set"
                )
            })?;
        if authoritative_event_id != source_event_id.trim() {
            return Err(anyhow!(
                "working_state_restore observability payload source_event_id must match authoritative_event_id"
            ));
        }
    }
    Ok(())
}

pub(super) fn observability_source_class(snapshot_kind: &str, payload: &Value) -> &'static str {
    if payload["load_verification"]["record_live_context"].as_bool() == Some(true)
        || payload["load_verification"]["publish_benchmark_snapshot"].as_bool() == Some(false)
    {
        return "live_context";
    }
    match snapshot_kind {
        "retrieval_benchmark_hot"
        | "retrieval_benchmark_cold"
        | "retrieval_load_hot"
        | "retrieval_load_cold"
        | "retrieval_accuracy"
        | "continuity_verification"
        | "cold_path_benchmark"
        | "token_benchmark"
        | "token_benchmark_suite"
        | "text_compare"
        | "mcp_task_matrix"
        | "memory_task_matrix"
        | "memory_benchmark_score"
        | "memory_retrieval_semantic_evidence" => "benchmark",
        "system_snapshot" => "live_system",
        _ => "operational",
    }
}

fn extract_first_string(value: &Value, paths: &[&[&str]]) -> Option<String> {
    paths.iter().find_map(|path| {
        value_at_path(value, path).and_then(|node| node.as_str().map(ToOwned::to_owned))
    })
}

fn extract_first_i64(value: &Value, paths: &[&[&str]]) -> Option<i64> {
    paths.iter().find_map(|path| {
        value_at_path(value, path).and_then(|node| {
            node.as_i64()
                .or_else(|| node.as_u64().and_then(|number| i64::try_from(number).ok()))
        })
    })
}

fn value_at_path<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    let mut current = value;
    for segment in path {
        current = current.get(*segment)?;
    }
    Some(current)
}

fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod observability_snapshot_fingerprint_stream_tests {
    use super::{finish_observability_snapshot_summary, update_observability_content_fingerprint};
    use crate::postgres::ObservabilitySnapshotKindSummary;
    use sha2::{Digest, Sha256};

    #[test]
    fn streaming_fingerprint_matches_legacy_ordered_string_agg_bytes() {
        let rows = [
            (
                "00000000-0000-0000-0000-000000000001",
                1_800_000_000_001_i64,
                "aaa",
            ),
            (
                "00000000-0000-0000-0000-000000000002",
                1_800_000_000_099_i64,
                "bbb",
            ),
            (
                "ffffffff-ffff-ffff-ffff-ffffffffffff",
                1_800_000_000_099_i64,
                "ccc",
            ),
        ];
        let legacy_input = rows
            .iter()
            .map(|(snapshot_id, created_at, payload_hash)| {
                format!("{snapshot_id}:{created_at}:{payload_hash}")
            })
            .collect::<Vec<_>>()
            .join(",");
        let expected = format!("{:x}", Sha256::digest(legacy_input.as_bytes()));

        let mut hasher = Sha256::new();
        let mut has_rows = false;
        for (snapshot_id, created_at, payload_hash) in rows {
            update_observability_content_fingerprint(
                &mut hasher,
                &mut has_rows,
                snapshot_id,
                created_at,
                payload_hash,
            );
        }
        let mut summaries: Vec<ObservabilitySnapshotKindSummary> = Vec::new();
        finish_observability_snapshot_summary(
            &mut summaries,
            "token_budget_event".to_string(),
            3,
            Some(1_800_000_000_099),
            &hasher,
            has_rows,
        );
        assert_eq!(
            summaries[0].content_fingerprint.as_deref(),
            Some(expected.as_str())
        );
    }

    #[test]
    fn non_token_kinds_do_not_get_a_token_payload_fingerprint() {
        let mut summaries = Vec::new();
        let mut hasher = Sha256::new();
        hasher.update(b"ignored for non-token kind");
        finish_observability_snapshot_summary(
            &mut summaries,
            "working_state_event".to_string(),
            1,
            Some(42),
            &hasher,
            true,
        );
        assert_eq!(summaries[0].content_fingerprint, None);
    }
}

#[cfg(test)]
mod token_event_snapshot_reader_integration_tests {
    use super::{
        summarize_observability_snapshots_by_kinds,
        visit_token_event_metadata_with_recent_payloads, visit_token_event_snapshots_with_summary,
    };
    use anyhow::{Context, Result};
    use serde_json::{Value, json};
    use tokio_postgres::NoTls;
    use uuid::Uuid;

    /// Run only against a disposable PostgreSQL test database. The test is ignored by default;
    /// the caller must provide AMAI_ISOLATED_POSTGRES_TEST_DSN. It refuses to proceed unless the
    /// database is named `amai_test` and the `ami` schema is absent, so it cannot wipe an existing
    /// application schema by accident.
    #[tokio::test]
    #[ignore = "requires disposable PostgreSQL; set AMAI_ISOLATED_POSTGRES_TEST_DSN"]
    async fn snapshot_and_recent_streams_share_fingerprint_and_canonical_tie_order() -> Result<()> {
        let dsn = std::env::var("AMAI_ISOLATED_POSTGRES_TEST_DSN")
            .context("set AMAI_ISOLATED_POSTGRES_TEST_DSN to a disposable PostgreSQL database")?;
        let (client, connection) = tokio_postgres::connect(&dsn, NoTls)
            .await
            .context("connect to disposable PostgreSQL test database")?;
        let connection_task = tokio::spawn(async move {
            if let Err(error) = connection.await {
                panic!("isolated PostgreSQL test connection failed: {error}");
            }
        });

        let guard_row = client
            .query_one(
                "SELECT current_database(), to_regnamespace('ami') IS NOT NULL",
                &[],
            )
            .await?;
        let database_name: String = guard_row.get(0);
        let schema_exists: bool = guard_row.get(1);
        if database_name != "amai_test" || schema_exists {
            connection_task.abort();
            anyhow::bail!(
                "refusing to mutate non-disposable test database: database={database_name:?}, ami_schema_exists={schema_exists}"
            );
        }

        client
            .batch_execute(
                "CREATE SCHEMA ami;
                 CREATE TABLE ami.observability_snapshots (
                   snapshot_id uuid PRIMARY KEY,
                   snapshot_kind text NOT NULL,
                   payload jsonb NOT NULL,
                   created_at timestamptz NOT NULL,
                   payload_sha256 text NOT NULL
                 );",
            )
            .await?;

        let fixture = [
            (
                Uuid::from_u128(3),
                "token_budget_event",
                json!({"value": 3}),
                "hash3",
            ),
            (
                Uuid::from_u128(1),
                "token_budget_event",
                json!({"value": 1}),
                "hash1",
            ),
            (
                Uuid::from_u128(4),
                "token_benchmark",
                json!({"value": 4}),
                "hash4",
            ),
            (
                Uuid::from_u128(2),
                "token_budget_event",
                json!({"value": 2}),
                "hash2",
            ),
        ];
        for (snapshot_id, snapshot_kind, payload, payload_sha256) in fixture {
            client
                .execute(
                    "INSERT INTO ami.observability_snapshots
                       (snapshot_id,snapshot_kind,payload,created_at,payload_sha256)
                     VALUES ($1,$2,$3,'2026-01-01 00:00:00+00'::timestamptz,$4)",
                    &[&snapshot_id, &snapshot_kind, &payload, &payload_sha256],
                )
                .await?;
        }

        let kinds = ["token_budget_event", "token_benchmark"];
        let mut full_ids = Vec::<(String, Uuid)>::new();
        let (full_row_count, full_summary) =
            visit_token_event_snapshots_with_summary(&client, &kinds, |row| {
                full_ids.push((row.snapshot_kind, row.snapshot_id));
                Ok(())
            })
            .await?;
        assert_eq!(full_row_count, 4);
        let aggregate_summary = summarize_observability_snapshots_by_kinds(&client, &kinds).await?;
        assert_eq!(
            serde_json::to_value(&full_summary)?,
            serde_json::to_value(&aggregate_summary)?,
            "full payload stream and standalone metadata summary must agree"
        );

        let mut ranked_recent = Vec::<(i64, String, Uuid, Value)>::new();
        let (source_rows, recent_rows, recent_summary) =
            visit_token_event_metadata_with_recent_payloads(&client, &kinds, 3, |row, rank| {
                ranked_recent.push((rank, row.snapshot_kind, row.snapshot_id, row.payload));
                Ok(())
            })
            .await?;
        assert_eq!(source_rows, 4);
        assert_eq!(recent_rows, 3);
        assert_eq!(
            serde_json::to_value(&recent_summary)?,
            serde_json::to_value(&aggregate_summary)?,
            "recent payload stream must fingerprint the same complete source snapshot"
        );
        ranked_recent.sort_by_key(|(rank, _, _, _)| *rank);
        let recent_ids = ranked_recent
            .iter()
            .map(|(_, kind, snapshot_id, _)| (kind.clone(), *snapshot_id))
            .collect::<Vec<_>>();
        assert_eq!(
            recent_ids,
            full_ids.iter().take(3).cloned().collect::<Vec<_>>(),
            "same-timestamp recent rank must match the full loader's stable kind/UUID tie order"
        );
        assert_eq!(ranked_recent[1].3, json!({"value": 1}));

        // A payload-only upsert must alter the fingerprint while keeping count and latest time.
        let old_event_summary = full_summary
            .iter()
            .find(|item| item.snapshot_kind == "token_budget_event")
            .expect("token event summary");
        let updated_payload = json!({"value": 99});
        let updated_hash = "hash1-updated".to_string();
        let updated_id = Uuid::from_u128(1);
        client
            .execute(
                "UPDATE ami.observability_snapshots
                 SET payload=$1, payload_sha256=$2
                 WHERE snapshot_id=$3",
                &[&updated_payload, &updated_hash, &updated_id],
            )
            .await?;
        let updated_summary = summarize_observability_snapshots_by_kinds(&client, &kinds).await?;
        let new_event_summary = updated_summary
            .iter()
            .find(|item| item.snapshot_kind == "token_budget_event")
            .expect("updated token event summary");
        assert_eq!(
            new_event_summary.snapshots_count,
            old_event_summary.snapshots_count
        );
        assert_eq!(
            new_event_summary.latest_created_at_epoch_ms,
            old_event_summary.latest_created_at_epoch_ms
        );
        assert_ne!(
            new_event_summary.content_fingerprint,
            old_event_summary.content_fingerprint
        );

        client.batch_execute("DROP SCHEMA ami CASCADE").await?;
        drop(client);
        connection_task.abort();
        Ok(())
    }
}
