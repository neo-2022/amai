#!/usr/bin/env bash
# RED-TEAM REPRODUCER ONLY. Exit 0 means the current exposure was reproduced,
# not that the security gate passed. Do not include in release/CI pass suites.
# Requires AMAI_TEST_DB_HOST_ALLOWLIST=<exact expected DB server IP>.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${repo_root}"
lock_path="${TMPDIR:-/tmp}/amai-test-isolated.lock"
if [[ "${AMAI_TEST_ISOLATED_LOCK_HELD:-0}" != "1" ]]; then
  export AMAI_TEST_ISOLATED_LOCK_HELD=1
  exec flock --exclusive "${lock_path}" "$0" "$@"
fi

: "${AMAI_TEST_DB_HOST_ALLOWLIST:?Set AMAI_TEST_DB_HOST_ALLOWLIST to the exact expected amai_test server IP}"
set -a
source .env
set +a
source ./scripts/isolate_proof_environment.sh

admin_target="$(psql "${AMI_POSTGRES_DSN}" -Atqc "SELECT current_database() || '|' || coalesce(inet_server_addr()::text, 'local') || '|' || coalesce(inet_server_port()::text, 'local')")"
app_target="$(psql "${AMI_APP_POSTGRES_DSN}" -Atqc "SELECT current_database() || '|' || coalesce(inet_server_addr()::text, 'local') || '|' || coalesce(inet_server_port()::text, 'local')")"
if [[ "${admin_target}" != "${app_target}" || "${admin_target%%|*}" != "amai_test" ]]; then
  echo "REFUSE: admin/app DB target mismatch or not amai_test (admin=${admin_target}; app=${app_target})" >&2
  exit 2
fi
IFS='|' read -r target_db target_host target_port <<<"${admin_target}"
allowed=false
IFS=',' read -r -a allowed_hosts <<<"${AMAI_TEST_DB_HOST_ALLOWLIST}"
for allowed_host in "${allowed_hosts[@]}"; do
  if [[ "${target_host}" == "${allowed_host}" ]]; then allowed=true; break; fi
done
if [[ "${allowed}" != "true" ]]; then
  echo "REFUSE: database host ${target_host} is not in AMAI_TEST_DB_HOST_ALLOWLIST" >&2
  exit 2
fi
printf 'DB_TARGET_CONFIRMED admin_app=%s (credentials redacted)\n' "${admin_target}"

fixture_count="$(psql "${AMI_POSTGRES_DSN}" -Atqc "SELECT count(*) FROM ami.projects WHERE code='project_alpha' AND status='active'" 2>/dev/null || echo 0)"
namespace_count="$(psql "${AMI_POSTGRES_DSN}" -Atqc "SELECT count(*) FROM ami.projects p JOIN ami.namespaces n ON n.project_id=p.project_id WHERE p.code='project_alpha' AND n.code='continuity'" 2>/dev/null || echo 0)"
if [[ "${fixture_count}" != "1" || "${namespace_count}" != "1" ]]; then
  echo "REFUSE: expected pre-existing amai_test fixture project_alpha/continuity; no fixture setup performed" >&2
  exit 2
fi

count_snapshot() {
  psql "${AMI_POSTGRES_DSN}" -Atqc "SELECT (SELECT count(*) FROM ami.agents WHERE code LIKE 'proof-owner-%' OR code LIKE 'proof-reader-%') || '|' || (SELECT count(*) FROM ami.memory_items WHERE title LIKE 'PRIVATE_TITLE_MARKER_%') || '|' || (SELECT count(*) FROM ami.task_nodes WHERE task_key LIKE 'private-evidence-proof-%') || '|' || (SELECT count(*) FROM ami.task_evidence_edges WHERE evidence_span ? 'private_secret_span')"
}
scope_before="$(psql "${AMI_POSTGRES_DSN}" -Atqc "SELECT visibility_scope FROM ami.projects WHERE code='project_alpha'")"
counts_before="$(count_snapshot)"
printf 'BEFORE_COUNTS agents|items|tasks|edges=%s project_alpha_scope=%s\n' "${counts_before}" "${scope_before}"

psql "${AMI_POSTGRES_DSN}" -v ON_ERROR_STOP=1 <<'SQL'
BEGIN;
DO $$
DECLARE
    p RECORD;
    ns RECORD;
    owner_id UUID;
    reader_id UUID;
    item_id UUID;
    task_id UUID;
    edge_row RECORD;
    reader_gate_passes BOOLEAN;
    project_scope TEXT;
    suffix TEXT := replace(gen_random_uuid()::text, '-', '');
BEGIN
    SELECT workspace_id, project_id INTO STRICT p
    FROM ami.projects WHERE code = 'project_alpha' AND status = 'active';
    SELECT namespace_id INTO STRICT ns
    FROM ami.namespaces WHERE project_id = p.project_id AND code = 'continuity';

    -- Keep the canonical invariant: the source item's visibility must match its project.
    -- The current MCP gate is checked separately below and is workspace-only.
    UPDATE ami.projects SET visibility_scope = 'agent_private' WHERE project_id = p.project_id;
    SELECT visibility_scope INTO STRICT project_scope FROM ami.projects WHERE project_id = p.project_id;

    INSERT INTO ami.agents (workspace_id, code, display_name, visibility_scope, status)
    VALUES (p.workspace_id, 'proof-owner-' || suffix, 'Proof owner ' || suffix, 'agent_private', 'active')
    RETURNING agent_id INTO owner_id;
    INSERT INTO ami.agents (workspace_id, code, display_name, visibility_scope, status)
    VALUES (p.workspace_id, 'proof-reader-' || suffix, 'Proof reader ' || suffix, 'agent_private', 'active')
    RETURNING agent_id INTO reader_id;

    INSERT INTO ami.memory_items (
        workspace_id, project_id, namespace_id, owner_agent_id, visibility_scope,
        item_kind, title, summary, body, sensitivity_class, truth_state, trust_state,
        verification_state, source_event_ids, artifact_refs, message_refs, evidence_span,
        derivation_kind
    ) VALUES (
        p.workspace_id, p.project_id, ns.namespace_id, owner_id, 'agent_private',
        'fact', 'PRIVATE_TITLE_MARKER_' || suffix, 'private test summary',
        'PRIVATE_BODY_MARKER_' || suffix, 'secret', 'current', 'verified', 'verified',
        jsonb_build_array('PRIVATE_EVENT_MARKER_' || suffix),
        jsonb_build_array('PRIVATE_ARTIFACT_MARKER_' || suffix),
        jsonb_build_array('PRIVATE_MESSAGE_MARKER_' || suffix),
        jsonb_build_object('private_secret_span', 'PRIVATE_SPAN_MARKER_' || suffix),
        'operator_write'
    ) RETURNING memory_item_id INTO item_id;

    INSERT INTO ami.task_nodes (
        workspace_id, project_id, namespace_id, task_key, task_role, headline,
        execution_state, lifecycle_state, source_event_ids, derivation_kind,
        source_kind, evidence_span
    ) VALUES (
        p.workspace_id, p.project_id, ns.namespace_id, 'private-evidence-proof-' || suffix,
        'child', 'Task linked to private evidence ' || suffix,
        'ready', 'hot', jsonb_build_array('shared-task-event-' || suffix),
        'operator_write', 'private_evidence_projection_proof', jsonb_build_object('proof', true)
    ) RETURNING task_node_id INTO task_id;
    UPDATE ami.task_nodes SET memory_item_id = item_id, updated_at = now() WHERE task_node_id = task_id;

    -- This reproduces memory_principal_matches_project_workspace's current admission predicate.
    -- It does not test a separate project-visibility policy: the production MCP gate has no such check.
    SELECT EXISTS (
        SELECT 1
        FROM ami.agents caller
        JOIN ami.projects project ON project.project_id = p.project_id
        WHERE caller.agent_id = reader_id
          AND caller.status = 'active'
          AND project.status = 'active'
          AND caller.workspace_id = project.workspace_id
    ) INTO reader_gate_passes;
    IF NOT reader_gate_passes THEN
        RAISE EXCEPTION 'reader principal does not pass current MCP workspace gate';
    END IF;
    IF owner_id = reader_id OR project_scope <> 'agent_private' THEN
        RAISE EXCEPTION 'fixture identity/project scope invariant failed';
    END IF;

    -- Same scope query used by the production projection read; it accepts no principal argument.
    SELECT e.* INTO STRICT edge_row
    FROM ami.task_evidence_edges_currentness e
    WHERE e.project_id = p.project_id
      AND e.namespace_id = ns.namespace_id
      AND e.task_node_id = task_id
      AND e.entity_kind = 'memory_item'
      AND e.entity_id = item_id
      AND e.freshness_state = 'current'
    ORDER BY e.created_at DESC
    LIMIT 1;

    IF NOT (edge_row.source_event_ids @> jsonb_build_array('PRIVATE_EVENT_MARKER_' || suffix)) THEN
        RAISE EXCEPTION 'private source_event_ids marker not propagated into evidence edge';
    END IF;
    IF NOT (edge_row.artifact_refs @> jsonb_build_array('PRIVATE_ARTIFACT_MARKER_' || suffix)) THEN
        RAISE EXCEPTION 'private artifact_refs marker not propagated into evidence edge';
    END IF;
    IF NOT (edge_row.message_refs @> jsonb_build_array('PRIVATE_MESSAGE_MARKER_' || suffix)) THEN
        RAISE EXCEPTION 'private message_refs marker not propagated into evidence edge';
    END IF;
    IF edge_row.evidence_span->>'private_secret_span' <> 'PRIVATE_SPAN_MARKER_' || suffix THEN
        RAISE EXCEPTION 'private evidence_span marker not propagated into evidence edge';
    END IF;

    RAISE NOTICE 'VULNERABILITY_REPRODUCED: reader_gate_passes=true, project_visibility=%, owner_principal_id=%, other_reader_principal_id=%, item_visibility=agent_private, item_sensitivity=secret, edge_id=%, private_source_event_ids=true, private_artifact_refs=true, private_message_refs=true, private_evidence_span=true',
        project_scope, owner_id, reader_id, edge_row.task_evidence_edge_id;
END $$;
ROLLBACK;
SQL

counts_after="$(count_snapshot)"
scope_after="$(psql "${AMI_POSTGRES_DSN}" -Atqc "SELECT visibility_scope FROM ami.projects WHERE code='project_alpha'")"
printf 'AFTER_COUNTS agents|items|tasks|edges=%s project_alpha_scope=%s\n' "${counts_after}" "${scope_after}"
if [[ "${counts_before}" != "${counts_after}" || "${scope_before}" != "${scope_after}" ]]; then
  echo 'FAIL: rollback did not restore fixture counts/project scope' >&2
  exit 1
fi
echo 'ROLLBACK_VERIFIED: fixture row counts and project scope match pre-test values'
echo 'RED_TEAM_REPRODUCER_ONLY: exit 0 means exposure reproduced; this is not a passing security gate.'
