#!/usr/bin/env bash
# Small isolated proof that raw events become memory_items without manual tags.
set -euo pipefail

cd "$(dirname "$0")/.."
source ./scripts/load_env.sh
source ./scripts/isolate_proof_environment.sh
./scripts/prepare_isolated_test_fixtures.sh

suffix="$(amai_unique_suffix)"
project_code="proof-auto-extract-${suffix}"
workspace_code="proof-auto-extract-ws-${suffix}"
namespace_code="proof-auto-extract-${suffix}"
repo_root="/tmp/amai-proof-repos/${project_code}"
mkdir -p "${repo_root}"
./scripts/amai_exec.sh workspace ensure --code "${workspace_code}" --display-name "Auto extract proof ${suffix}" >/dev/null
./scripts/amai_exec.sh project register \
  --code "${project_code}" \
  --display-name "Auto extract proof ${suffix}" \
  --repo-root "${repo_root}" \
  --default-branch main \
  --workspace "${workspace_code}" \
  --visibility-scope project_shared >/dev/null
./scripts/amai_exec.sh namespace ensure --project "${project_code}" --code "${namespace_code}" >/dev/null

pg() {
  psql "${AMI_POSTGRES_DSN}" -X -v ON_ERROR_STOP=1 -t -A "$@"
}
RAW_ID="$(uuidgen)"
NOW_MS="$(python3 -c 'import time; print(int(time.time()*1000))')"
PAYLOAD='{"note":"user said remember Amai auto-extracts memory"}'

# Insert one raw event in the isolated test project; no human tags touch the pipeline.
pg -c "INSERT INTO ami.memory_raw_events (
    memory_raw_event_id, workspace_id, project_id, namespace_id,
    event_kind, item_kind, visibility_scope, sensitivity_class, derivation_kind,
    truth_state, trust_state, verification_state, lifecycle_state,
    title, summary, body,
    source_event_ids, artifact_refs, message_refs, evidence_span,
    server_received_at_epoch_ms, payload, server_order_seq
)
SELECT
    '${RAW_ID}', w.workspace_id, p.project_id, n.namespace_id,
    'memory_candidate_write', 'raw_fact', p.visibility_scope, 'internal', 'auto_extract',
    'raw', 'raw', 'unverified', 'hot',
    'Auto memory requirement', 'User wants auto-extract.', 'User said Amai does everything automatically and never uses manual tags.',
    jsonb_build_array('${RAW_ID}'), '[]'::jsonb, '[]'::jsonb, '{}'::jsonb,
    ${NOW_MS}, '${PAYLOAD}'::jsonb,
    (SELECT COALESCE(MIN(server_order_seq), 0) - 1 FROM ami.memory_raw_events)
FROM ami.workspaces w
JOIN ami.projects p ON p.workspace_id = w.workspace_id
JOIN ami.namespaces n ON n.project_id = p.project_id
WHERE p.code = '${project_code}' AND n.code = '${namespace_code}' AND w.code = '${workspace_code}';" >/dev/null

RESULT="$(./scripts/amai_exec.sh memory auto-extract --project "${project_code}" --namespace "${namespace_code}" --limit 10)"
echo "extract result: ${RESULT}"
CREATED="$(printf '%s' "${RESULT}" | python3 -c 'import sys,json; print(json.load(sys.stdin)["created"])')"
if [[ "${CREATED}" -lt 1 ]]; then
  echo "proof_auto_memory_extract: expected created>=1, got ${RESULT}" >&2
  exit 1
fi

ITEM_ID="$(pg -c "SELECT m.memory_item_id FROM ami.memory_items m JOIN ami.projects p ON p.project_id = m.project_id JOIN ami.namespaces n ON n.namespace_id = m.namespace_id WHERE p.code = '${project_code}' AND n.code = '${namespace_code}' AND m.source_event_ids @> '[\"${RAW_ID}\"]'::jsonb LIMIT 1;")"
if [[ -z "${ITEM_ID}" ]]; then
  echo "proof_auto_memory_extract: memory_item tied to raw event not found" >&2
  exit 1
fi
DERIVATION="$(pg -c "SELECT derivation_kind FROM ami.memory_items WHERE memory_item_id='${ITEM_ID}';")"
if [[ "${DERIVATION}" != "extract" ]]; then
  echo "proof_auto_memory_extract: expected derivation_kind=extract, got ${DERIVATION}" >&2
  exit 1
fi

echo "proof_auto_memory_extract: OK (isolated memory_item=${ITEM_ID} from raw event without tags)"
