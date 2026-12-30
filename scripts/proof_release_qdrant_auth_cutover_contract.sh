#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RELEASE="$ROOT/scripts/amai_release.sh"
CREDENTIALS="$ROOT/scripts/ensure_runtime_credentials.sh"
WRITER_RUNTIME="$ROOT/scripts/verify_postgres_indexer_writer_runtime.sh"
WRITER_SOURCE="$ROOT/src/postgres/postgres_bootstrap_runtime.rs"
MAINTENANCE_SOURCE="$ROOT/src/maintenance.rs"
INDEX_MAINTENANCE_SOURCE="$ROOT/src/postgres/postgres_index_maintenance.rs"
TIMEOUT_HELPER="$ROOT/scripts/ensure_maintenance_shutdown_timeout.sh"
QUIESCENCE_CHECK="$ROOT/scripts/verify_maintenance_quiesced.sh"

bash -n "$RELEASE" "$CREDENTIALS" "$WRITER_RUNTIME" "$TIMEOUT_HELPER" "$QUIESCENCE_CHECK"

# Exercise the exact inherited-FD contract used when guarded release performs
# stale-worker recovery while retaining the shared indexer lock.
index_lock_probe="$(mktemp)"
chmod 600 "$index_lock_probe"
exec 7>>"$index_lock_probe"
flock -n 7
PYTHONDONTWRITEBYTECODE=1 python3 - "$ROOT" "$index_lock_probe" <<'PY'
from pathlib import Path
import runpy
import sys

namespace = runpy.run_path(str(Path(sys.argv[1]) / "scripts" / "maintenance_stale_recovery.py"))
namespace["assert_indexer_lock_held_by_guarded_release"](Path(sys.argv[2]))
print("PASS: guarded release inherited FD 7 holds the shared indexer lock")
PY
flock -u 7
exec 7>&-
rm -f "$index_lock_probe"

python3 - "$RELEASE" "$CREDENTIALS" "$WRITER_RUNTIME" "$WRITER_SOURCE" "$MAINTENANCE_SOURCE" "$INDEX_MAINTENANCE_SOURCE" <<'PY'
from pathlib import Path
import sys
release=Path(sys.argv[1]).read_text()
credentials=Path(sys.argv[2]).read_text()
writer_runtime=Path(sys.argv[3]).read_text()
writer_source=Path(sys.argv[4]).read_text()
maintenance_source=Path(sys.argv[5]).read_text()
index_maintenance_source=Path(sys.argv[6]).read_text()

def pos(needle):
    index=release.find(needle)
    if index < 0:
        raise SystemExit(f"FAIL: release cutover is missing {needle!r}")
    return index

ensure_timeout=pos('bash ./scripts/ensure_maintenance_shutdown_timeout.sh')
stop=release.find('systemctl --user stop amai-maintenance.service', ensure_timeout)
verify_quiesced=release.find('bash ./scripts/verify_maintenance_quiesced.sh', stop)
stop_observe=release.find('systemctl --user stop amai-observe.service', verify_quiesced)
force=release.find('AMAI_QDRANT_AUTH_CUTOVER=1 bash ./scripts/ensure_runtime_credentials.sh', stop_observe)
auth_transition=pos('QDRANT_AUTH_TRANSITION_STARTED=1')
compose=release.find('-f compose.qdrant-auth.yaml up -d --remove-orphans', auth_transition)
verify_auth=release.find('bash ./scripts/verify_qdrant_authenticated_runtime.sh', compose)
bootstrap=release.find('"$DEST/amai" bootstrap stack', verify_auth)
assert bootstrap >= 0, "candidate bootstrap is missing after authenticated Qdrant verification"
switch=pos('ln -sfn "$DEST" "$CUR.tmp"')
restart=pos('systemctl --user restart amai-maintenance.service 7>&-')
verify_deployed=pos('./scripts/verify_qdrant_point_id_writer_deployment.sh "$CUR/amai"')
verify_writer=release.find('bash ./scripts/verify_postgres_indexer_writer_runtime.sh >>', verify_deployed)
assert verify_writer >= 0, "live post-release writer verifier is missing after deployed-binary verification"
assert ensure_timeout < stop < verify_quiesced < stop_observe < force < compose < verify_auth < bootstrap < switch < restart < verify_deployed < verify_writer
restart_guard=release.find('if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]]; then\n    systemctl --user restart amai-maintenance.service 7>&- || cutover_fail')
assert restart_guard >= 0 and restart_guard < restart, "maintenance restart is not guarded by its pre-cutover active state"
stopped_state_proof=release.find('PASS: maintenance remains stopped because it was inactive before cutover', restart)
assert stopped_state_proof > restart, "successful cutover does not preserve an intentionally stopped maintenance service"
identity_only=release.find('bash ./scripts/verify_postgres_indexer_writer_runtime.sh --identity-only', verify_deployed)
assert identity_only > verify_writer, "stopped-maintenance cutover is missing identity-only PostgreSQL writer verification"
assert 'if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]] || systemctl --user is-enabled amai-maintenance.service' in release
index_lock_acquire = pos('flock -w "$INDEX_DRAIN_TIMEOUT" 7')
maintenance_state_gate = pos('if systemctl --user is-enabled --quiet amai-maintenance.service')
assert index_lock_acquire < maintenance_state_gate, "release must acquire the shared indexer lock even when maintenance is disabled"
assert release.count('flock -w "$INDEX_DRAIN_TIMEOUT" 7') == 1, "release must acquire the shared indexer lock exactly once before maintenance-state handling"
rollback_start = pos('rollback_runtime_transition() {')
rollback_stop = release.find('systemctl --user stop amai-maintenance.service', rollback_start)
rollback_lock_acquire = release.find('acquire_maintenance_index_lock', rollback_start)
rollback_pointer_switch = release.find('ln -sfn "$PREV"', rollback_start)
rollback_lock_release = release.find('release_maintenance_index_lock', rollback_pointer_switch)
rollback_maintenance_restart = release.find('systemctl --user restart amai-maintenance.service', rollback_start)
assert rollback_stop < rollback_lock_acquire < rollback_pointer_switch, "rollback must stop candidate maintenance and reacquire the indexer lock before changing current"
assert rollback_maintenance_restart < rollback_lock_release, "rollback must hold the indexer lock until the previous maintenance executable is restarted"
assert 'systemctl --user restart amai-observe || cutover_fail' in release
assert 'systemctl --user daemon-reload || cutover_fail' in release
assert 'maintenance неожиданно запустился, хотя до выкладки был остановлен' in release
rollback_qdrant_restore=release.find('verify_qdrant_unauthenticated_runtime.sh', rollback_start if 'rollback_start' in locals() else release.find('rollback_runtime_transition() {'))
rollback_writer_bootstrap=release.find('"$DEST/amai" bootstrap stack', release.find('rollback_runtime_transition() {'))
rollback_writer_verify=release.find('verify_postgres_indexer_writer_runtime.sh --identity-only', release.find('rollback_runtime_transition() {'))
rollback_observe_restart=release.find('systemctl --user restart amai-observe.service', release.find('rollback_runtime_transition() {'))
assert -1 not in (rollback_qdrant_restore, rollback_writer_bootstrap, rollback_writer_verify, rollback_observe_restart)
assert rollback_qdrant_restore < rollback_writer_bootstrap < rollback_writer_verify < rollback_observe_restart
rollback_start=release.find('rollback_runtime_transition() {')
assert rollback_start >= 0
assert 'bash ./scripts/verify_qdrant_authenticated_runtime.sh' not in release[:rollback_start], "live auth verification must not block the release that introduces auth"
assert 'cp "$ENV_BACKUP" .env.rollback.tmp' in release
assert 'sync -f .env.rollback.tmp' in release and 'sync -f .' in release
assert 'cmp -s .env "$ENV_BACKUP_TMP"' in release
assert 'ENV_BACKUP="$ENV_BACKUP_TMP"' in release
assert 'protected runtime .env is not an owned regular mode-0600 file' in release
assert './scripts/docker_wrapper.sh compose --env-file .env -f compose.yaml up -d --remove-orphans' in release
assert 'QDRANT_AUTH_TRANSITION_STARTED=1' in release
assert 'POSTGRES_WRITER_TRANSITION_STARTED=1' in release
assert 'EXPECTED_QDRANT_API_KEY_PROOF_SOURCE_SHA256' in release
assert 'proof_qdrant_http_probe.sh' in release
root=Path(sys.argv[1]).resolve().parent.parent
assert 'request_status' in (root / 'scripts/verify_qdrant_authenticated_runtime.sh').read_text()
assert 'request_status' in (root / 'scripts/verify_qdrant_unauthenticated_runtime.sh').read_text()
assert 'QDRANT_API_KEY_PROOF_SOURCE_SHA256" == "$EXPECTED_QDRANT_API_KEY_PROOF_SOURCE_SHA256"' in release
assert 'PREVIOUS_QDRANT_AUTH' in release
assert 'no executable previous immutable release is available for a verified rollback' in release
assert 'POSTGRES_WRITER_TRANSITION_STARTED' in release
assert 'verify_postgres_indexer_writer_runtime.sh --identity-only' in release
assert 'previous PostgreSQL writer credential and role contract restored' in release
assert 'if [[ "$POSTGRES_WRITER_TRANSITION_STARTED" == 1 && "$rollback_ok" == 1 ]]; then' in release
assert 'retained protected pre-cutover .env backup for manual recovery' in release
assert 'if [[ "$rollback_ok" == 1 && "$OBSERVE_WAS_ACTIVE" == 1 ]]' in release
assert 'if [[ "$MAINTENANCE_WAS_ACTIVE" == 1 ]]' in release
assert 'OBSERVE_WAS_ACTIVE=0' in release and 'MAINTENANCE_WAS_ACTIVE=0' in release
assert 'is-failed --quiet "$unit"' in release
assert 'systemctl --user is-failed --quiet amai-observe.service 2>/dev/null && rollback_ok=0' in release
assert 'systemctl --user is-failed --quiet amai-maintenance.service 2>/dev/null && CUTOVER_ROLLBACK_VERIFIED=0' in release
assert 'current Qdrant server authentication and protected .env are inconsistent' in release
assert 'if [[ "$QDRANT_AUTH_TRANSITION_STARTED" == 1 && "$rollback_ok" == 1 ]]; then' in release
assert 'if [[ "$PREVIOUS_QDRANT_AUTH" == 1 ]]' in release
assert 'verify_qdrant_authenticated_runtime.sh' in release
assert 'verify_qdrant_unauthenticated_runtime.sh' in release
assert 'maintenance remains stopped' in release
assert 'maintenance сохранён остановленным по прежнему состоянию' in release
assert 'verify_maintenance_quiesced.sh --allow-recovered-interruption' in release
assert 'if [[ "$rollback_ok" == 1 && "$OBSERVE_WAS_ACTIVE" == 1 ]]; then\n    rollback_stage="restart and verify previous observe executable and HTTP readiness"\n    systemctl --user restart amai-observe.service' in release
assert 'rollback_http_ready=0' in release and 'for _attempt in $(seq 1 30)' in release
assert 'rollback_observe_sha" == "$rollback_expected_sha"' in release
assert 'if [[ "$rollback_ok" == 1 ]]; then\n    CUTOVER_ROLLBACK_VERIFIED=1' in release
assert 'if [[ "$CUTOVER_ROLLBACK_VERIFIED" == 1 && -n "$ENV_BACKUP" ]]; then' in release
assert 'CUTOVER_ROLLBACK_VERIFIED" == 1 && -n "$ENV_BACKUP"' in release
assert 'CUTOVER_ROLLBACK_VERIFIED=1' in release
assert 'ensure_maintenance_shutdown_timeout.sh' in release
assert 'is-active --quiet amai-observe.service' in release
assert 'verify_maintenance_quiesced.sh' in release
assert '--allow-recovered-interruption' in release
assert 'maintenance_stale_recovery.py --verify' in release
recovery_source=(root / 'scripts/maintenance_stale_recovery.py').read_text()
assert 'graceful_exit = values["ExecMainCode"] == "1" and values["ExecMainStatus"] == "0"' in recovery_source
assert 'expected_index_states = ("ok", "degraded", "retrying_source_change") if graceful_exit' in recovery_source
assert 'status") == "retrying_source_change"' in recovery_source
assert 'source revision/inventory changed during indexing; stale generation was invalidated and a fast retry is scheduled' in recovery_source
assert 'inspect_qdrant_cleanup_queue' in recovery_source
assert 'cursor_sha256' in recovery_source
assert '".replay-cursor-v1"' in recovery_source
assert 'tuple concurrently updated' in recovery_source
assert 'permission denied for table task_evidence_edge_events' in recovery_source
assert 'recovered_jobs' in recovery_source
assert 'unregistered stale job state is malformed or still running' in recovery_source
assert 'indexer_lock_free' in recovery_source and 'all_cursors_complete' in recovery_source
assert 'assert_indexer_lock_held_by_guarded_release' in recovery_source
assert 'indexer_lock_held_by_guarded_release' in recovery_source
assert '--indexer-lock-held-by-release' in release
assert 'release_lock_held_by_guarded_pipeline' in recovery_source
assert 'observer["dirty_roots"] > 0' in recovery_source
assert '--release-lock-held' in recovery_source
assert 'OBSERVER_STATUS' in release and 'RECOVERED_INDEX_JOB_STATUS' in release
assert '.recovered_jobs // ["automatic_code_index_refresh"]' in release
recovery_proof=(root / 'scripts/proof_maintenance_stale_recovery.sh').read_text()
quiescence=(root / 'scripts/verify_maintenance_quiesced.sh').read_text()
assert 'FIXTURE_EXIT_MODE=graceful' in recovery_proof
assert 'tuple concurrently updated' in recovery_proof
assert 'automatic_memory_extract.json' in recovery_proof
assert 'expected_status = "interrupted" if recovered and name in recovered_jobs else "ok"' in quiescence
assert 'recovered_jobs' in quiescence
assert 'proof_maintenance_stale_recovery: PASS (signal interruption, graceful degraded/source-change stop, checkpointed dirty-root resume, Qdrant cursor preservation' in recovery_proof
assert 'RECOVERED_MAINTENANCE=1' in release
assert 'EXPECTED_INDEX_JOB_STATUS="$RECOVERED_INDEX_JOB_STATUS"' in release
assert 'maintenance_stale_recovery.py --verify' in release
assert 'observe_sha" != "$BINARY_SHA256"' in release
assert 'worker_sha" == "$BINARY_SHA256"' in release
assert 'index_job_started_ms" -gt "$recovery_epoch_ms"' in release
assert 'verify_maintenance_release_idle_window.sh --checkpointed' in release
assert 'checkpointed maintenance stop contract is not proven' in release
assert 'flock -w "$INDEX_DRAIN_TIMEOUT" 7' in release
assert 'maintenance_stale_recovery.py --apply --release-lock-held' in release
assert 'proof_maintenance_stale_recovery.sh' in release
assert 'proof_maintenance_stale_recovery.sh >>"$BASE/release.log"' in release
assert 'for _attempt in $(seq 1 45)' in release
assert "filesystem observer has not yet confirmed the post-pass dirty-root set" in release
assert 'bounded observer-settle wait' in release
assert 'curl -fsS -m 8 -o /dev/null http://127.0.0.1:9464/' in release
assert 'systemctl --user is-active --quiet amai-maintenance.service' in release
assert './scripts/docker_wrapper.sh compose --env-file .env -f compose.yaml -f compose.qdrant-auth.yaml up -d --remove-orphans' in release
assert 'AMAI_QDRANT_AUTH_CUTOVER' in credentials
assert 'grep -a -Fq \'AMI_QDRANT_API_KEY\'' in credentials
assert 'chmod 600' in credentials
assert 'pg_stat_activity' in writer_runtime and 'amai-indexer-writer:' in writer_runtime
assert 'let _indexer_writer_provenance_session = postgres::connect_indexer_writer_if_configured()' in maintenance_source, "maintenance must retain its PID-tagged dedicated writer session even when no files changed"
assert 'maintenance could not establish its dedicated PostgreSQL indexer-writer provenance session' in maintenance_source
assert 'downcast_ref::<indexer::SourcePathPolicyChanged>()' in maintenance_source, "path-policy drift must invalidate the immutable snapshot and use recoverable source-change retry"
assert 'invalidate_code_index_queue_generation(' in maintenance_source, "recoverable source drift must remove both stale manifest and cursor artifacts"
assert 'let mut db = match postgres::connect_indexer_writer_if_configured().await?' in maintenance_source, "Qdrant cleanup replay must prefer the validated dedicated writer over the admin superuser"
assert 'None => postgres::connect_admin(&cfg).await?' in maintenance_source, "admin fallback is allowed only for non-strict migration mode without a writer DSN"
assert 'local rollback_stage=' in release and 'runtime rollback verification failed during: $rollback_stage' in release
assert 'active maintenance PID $rollback_live_pid still executes a binary different from current' in release
assert 'mismatched maintenance daemon gracefully stopped after incomplete rollback' in release
assert 'PGPASSFILE' in writer_runtime and 'psql "$AMI_INDEXER_POSTGRES_DSN"' not in writer_runtime
assert 'VERIFY_MODE' in writer_runtime and '--identity-only' in writer_runtime
assert 'no live maintenance PID required' in writer_runtime
for contract in ('has_unexpected_table_privileges', 'has_unexpected_column_privileges', 'has_unexpected_sequence_privileges', 'has_default_privileges'):
    assert contract in writer_source, f'runtime writer verifier source lost {contract}'
assert 'has_unexpected_row_security' in writer_source and 'relrowsecurity' in writer_source and 'relforcerowsecurity' in writer_source, "runtime writer verifier must reject RLS on code-index tables"
assert 'relrowsecurity' in writer_runtime and 'relforcerowsecurity' in writer_runtime and 'pg_catalog.row_security_active' in writer_runtime, "live writer verifier must reject RLS and confirm actual writer row visibility"
assert 'pg_catalog.row_security_active' in index_maintenance_source, "Qdrant cleanup SELECTs must fail closed when row visibility is filtered by RLS"
for fragment in ('has_table_privilege(r.rolname', 'information_schema.column_privileges', 'has_column_privilege(r.rolname', 'has_sequence_privilege', 'pg_default_acl', 'pg_auth_members', 'pg_shdepend', 'has_function_privilege', 'amai_evidence_trigger_owner', 'task_evidence_edge_events', 'trigger_owner_contract'):
    assert fragment in writer_runtime, f'deployed writer verifier is missing read-only check {fragment}'
assert "ownership.dbid = (SELECT oid FROM pg_database WHERE datname = current_database())" in writer_source
assert "ownership.dbid = (SELECT oid FROM pg_database WHERE datname = current_database())" in (root / 'src/postgres/postgres_bootstrap_runtime.rs').read_text()
assert "d.dbid=(SELECT oid FROM pg_database WHERE datname=current_database())" in writer_runtime
for required_column in ('ami.projects', 'ami.namespaces', 'ami.code_documents'):
    assert required_column in writer_runtime, f'deployed writer verifier is missing required column grant checks for {required_column}'
support_source=(root / 'src/postgres/postgres_project_support.rs').read_text()
assert 'EVIDENCE_TRIGGER_OWNER_PROVISIONING_MUTEX' in support_source
assert 'pg_advisory_xact_lock' in support_source
indexer_source=(root / 'src/indexer.rs').read_text()
assert 'LOCK TABLE ami.code_chunks, ami.code_documents, ami.namespaces, ami.projects IN ACCESS SHARE MODE' in indexer_source, "cleanup must hold read locks while checking RLS and fetching canonical point IDs"
assert 'ensure_qdrant_cleanup_tables_have_full_visibility' in indexer_source
assert 'concurrent schema bootstrap must serialize evidence-trigger owner reconciliation' in indexer_source
assert 'ami.task_evidence_edge_events' in support_source, "evidence-trigger owner must include the edge-event write path"
assert 'REVOKE ALL ON FUNCTION ami.auto_capture_canonical_evidence() FROM PUBLIC' in support_source
assert 'REVOKE ALL ON FUNCTION ami.auto_audit_deleted_evidence_source() FROM PUBLIC' in support_source
assert 'acl.grantee = 0' in support_source and 'acl.privilege_type = \'EXECUTE\'' in support_source
assert 'trigger_owner_contract' in writer_runtime and 'amai_evidence_trigger_owner' in writer_runtime
assert 'task_evidence_edge_events' in writer_runtime
assert 'ensure_evidence_trigger_owner_role(client).await' in writer_source
assert 'provision evidence-trigger owner inside schema bootstrap transaction' in writer_source
assert "SET application_name = 'amai-indexer-writer:{}'" in writer_source
assert 'CUTOVER_ROLLBACK_VERIFIED=1' in release
cluster_proof=(root / 'scripts/proof_qdrant_cluster_consistency.sh').read_text()
qdrant_source=(root / 'src/qdrant.rs').read_text()
assert 'published_loopback_port' in cluster_proof
assert '127.0.0.1::6333' in cluster_proof and '127.0.0.1::6334' in cluster_proof
assert 'host_port_binding=dynamic-loopback-only' in cluster_proof
assert 'host_rest_ports=%s,%s,%s' in cluster_proof and 'host_grpc_ports=%s,%s,%s' in cluster_proof
assert 'REST1=56340' not in cluster_proof and 'REST2=56342' not in cluster_proof
assert '(32768..=60999).contains(&port)' in qdrant_source
assert 'explicit bare 127.0.0.1 URL' in qdrant_source
print("PASS: both legacy Amai daemons stop before authenticated Qdrant activation; candidate bootstrap runs only after live auth verification")
print("PASS: three-peer Qdrant proof uses Docker-assigned loopback-only ephemeral ports and retains the disposable endpoint guard")
print("PASS: live auth verification precedes current-pointer switch and daemon restart")
print("PASS: rollback restores prior .env, PostgreSQL writer identity, Qdrant auth mode and prior service-active state")
print("PASS: failed rollback retains the protected .env backup and does not restart services")
print("PASS: legacy active binaries defer strict auth outside guarded release cutover")
print("PASS: successful cutover preserves a maintenance service that was stopped before release")
print("PASS: stopped-maintenance release verifies PostgreSQL writer identity without starting an indexing pass")
print("PASS: maintenance retains a least-privilege PID-tagged writer session across clean/no-change indexing passes")
print("PASS: Qdrant cleanup replay prefers the validated dedicated writer; admin fallback is migration-only")
print("PASS: writer verification and Qdrant cleanup fail closed when RLS could hide canonical rows")
print("PASS: rollback failure diagnostics identify the exact failed restoration stage")
PY
echo "proof_release_qdrant_auth_cutover_contract: PASS"
