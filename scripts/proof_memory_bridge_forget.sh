#!/usr/bin/env bash
set -euo pipefail

# These proofs share the amai_test database with parallel agents. Serialize the
# complete proof window with test_isolated.sh so migrations, fixtures, deadlock
# counters and cleanup from different worklines cannot overlap. Nested proof
# helpers inherit the lock-held marker and do not deadlock on a second flock.
if [[ "${AMAI_TEST_ISOLATED_LOCK_HELD:-0}" != "1" ]]; then
  export AMAI_TEST_ISOLATED_LOCK_HELD=1
  exec flock --exclusive "${TMPDIR:-/tmp}/amai-test-isolated.lock" "$0" "$@"
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "${repo_root}"
source "${repo_root}/scripts/load_env.sh"
source "${repo_root}/scripts/isolate_proof_environment.sh"
"${repo_root}/scripts/prepare_isolated_test_fixtures.sh"

case "${AMI_POSTGRES_DSN}" in
  */amai_test|*/amai_test\?*) ;;
  *)
    echo "ОТКАЗ: memory bridge forget proof is only allowed against amai_test" >&2
    exit 2
    ;;
esac

suffix="$(date +%s%N)"
project_code="proof_memory_forget_${suffix}"
repo_path="$(mktemp -d "${TMPDIR:-/tmp}/amai-memory-forget-${suffix}.XXXXXX")"
cleanup() {
  psql "${AMI_POSTGRES_DSN}" -X -v ON_ERROR_STOP=1 -qc \
    "DELETE FROM ami.projects WHERE code = '${project_code}'" >/dev/null 2>&1 || true
  rm -rf "${repo_path}"
}
trap cleanup EXIT

cargo build --quiet --release --bin amai --bin memory
./target/release/amai project register \
  --code "${project_code}" \
  --display-name "Memory bridge forget proof ${suffix}" \
  --repo-root "${repo_path}" \
  --workspace default \
  --visibility-scope project_shared >/dev/null
./target/release/amai namespace ensure \
  --project "${project_code}" \
  --code continuity \
  --display-name Continuity \
  --retrieval-mode local_strict >/dev/null

provenance_json="$(jq -cn --arg owner "amai-cli-v1" '{visibility_scope:"project_shared", sensitivity_class:"internal", owner_agent_code:$owner, source_kind:"cli_forget_proof"}')"
create_output="$(./target/release/amai memory create-card \
  --project "${project_code}" \
  --namespace continuity \
  --title "CLI bridge forget proof ${suffix}" \
  --summary "Fixture to prove memory forget through the installed compatibility bridge." \
  --body "This card is owned by the canonical CLI principal and is isolated to amai_test." \
  --provenance-json "${provenance_json}" \
  --derivation-kind operator_write \
  --truth-state current \
  --verification-state verified \
  --status active)"
card_id="$(printf '%s\n' "${create_output}" | sed -n 's/^memory card created: \([^ ]*\).*/\1/p')"
if [[ -z "${card_id}" ]]; then
  echo "proof_memory_bridge_forget: failed to parse memory_card_id from create-card output" >&2
  printf '%s\n' "${create_output}" >&2
  exit 1
fi

forget_reason="bridge forget proof ${suffix}"
# A hostile caller-supplied MCP identity must not override the registry-bound CLI principal.
forget_output="$(AMAI_AGENT_CODE="amai-mcp-v1-hermes" AMAI_REPO_ROOT="${repo_root}" ./target/release/memory forget \
  "${card_id}" \
  --project "${project_code}" \
  --namespace continuity \
  --reason "${forget_reason}")"
printf '%s\n' "${forget_output}"
printf '%s\n' "${forget_output}" | grep -F '"truth_state":"retracted"' >/dev/null
printf '%s\n' "${forget_output}" | grep -F '"status":"inactive"' >/dev/null

state="$(psql "${AMI_POSTGRES_DSN}" -X -tA -v ON_ERROR_STOP=1 -c \
  "SELECT truth_state || '|' || status FROM ami.memory_cards WHERE memory_card_id = '${card_id}'::uuid")"
[[ "${state}" == "retracted|inactive" ]]
transition_count="$(psql "${AMI_POSTGRES_DSN}" -X -tA -v ON_ERROR_STOP=1 -c \
  "SELECT COUNT(*)::bigint FROM ami.memory_card_transitions WHERE memory_card_id = '${card_id}'::uuid AND transition_source = 'cli_memory_forget' AND transition_reason = '${forget_reason}' AND to_truth_state = 'retracted' AND to_status = 'inactive'")"
[[ "${transition_count}" == "1" ]]

echo "proof_memory_bridge_forget: PASS"
