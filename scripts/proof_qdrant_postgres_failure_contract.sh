#!/usr/bin/env bash
set -euo pipefail
trap 'echo "Proof failed at line ${LINENO}: ${BASH_COMMAND}" >&2' ERR

REPO_ROOT="${REPO_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cd "$REPO_ROOT"

echo "== Amai cross-store Qdrant/Postgres failure-contract proof =="

# Keep this focused proof hermetic even when invoked from an interactive
# shell that has production connection variables in its environment.
unset AMI_POSTGRES_DSN AMI_APP_POSTGRES_DSN AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN AMI_QDRANT_API_KEY AMI_REQUIRE_QDRANT_API_KEY DATABASE_URL PGPASSWORD
export PATH="$HOME/.cargo/bin:/usr/bin:/bin"
export CARGO_NET_OFFLINE=true

OUT_DIR="$REPO_ROOT/tmp/qdrant-postgres-failure-contract"
PROOF_CONTRACT="$OUT_DIR/proof-contract.json"
mkdir -p "$OUT_DIR"
rm -f "$PROOF_CONTRACT"

# This contract belongs to the indexer proof binary. Selecting it explicitly
# avoids compiling every other binary's test harness (whose cfg(test) module
# graph is intentionally not identical) and keeps the proof's target stable.
cargo build --release --offline --locked --bin amai-indexer-proof --quiet

TEST_LIST="$OUT_DIR/amai-indexer-proof-tests.list"
cargo test --offline --locked --quiet --bin amai-indexer-proof -- --list > "$TEST_LIST"

test_filters=(
  qdrant_postgres_failure_verdict_recovery_contract_is_explicit_across_branch_classes
  live_failure_emitter_surfaces_recovery_contract_in_observability_log
  forced_post_qdrant_failure_branch_skips_compensation_for_commit_outcome_unknown
  forced_post_qdrant_failure_branch_attempts_compensation_and_emits_both_logs
  forced_existing_document_post_qdrant_failure_branch_skips_compensation_for_commit_outcome_unknown
  forced_existing_document_post_qdrant_failure_branch_attempts_restore_and_emits_both_logs
  manual_recovery_bundle_write_failure_is_surfaced_in_error
  qdrant_postgres_failure_verdict_log_uses_shared_tristate_contract
  commit_outcome_unknown_skips_compensation
  commit_rolled_back_at_commit
  qdrant_postgres_failure_verdict_log
)
test_filter_count="${#test_filters[@]}"
selected_test_case_count=0

for filter in "${test_filters[@]}"; do
  expected="$(awk -F ': ' -v filter="$filter" '$2 == "test" && index($1, filter) > 0 { count++ } END { print count + 0 }' "$TEST_LIST")"
  if [[ "$expected" -lt 1 ]]; then
    echo "ERROR: failure-contract filter matched zero tests in amai-indexer-proof: $filter" >&2
    exit 1
  fi
  if ! output="$(cargo test --offline --locked --quiet --bin amai-indexer-proof "$filter" 2>&1)"; then
    printf '%s\n' "$output" >&2
    echo "ERROR: failure-contract tests failed for filter: $filter" >&2
    exit 1
  fi
  actual="$(printf '%s\n' "$output" | awk '/^running [0-9]+ tests?/ { print $2; exit }')"
  if [[ -z "$actual" || "$actual" -ne "$expected" ]]; then
    echo "ERROR: filter '$filter' selected $actual tests; expected $expected from the preflight list" >&2
    exit 1
  fi
  printf '%s\n' "$output" > "$OUT_DIR/$filter.log"
  printf '%s\n' "$output"
  selected_test_case_count=$((selected_test_case_count + actual))
done

test_filter_names_json="$(printf '%s\n' "${test_filters[@]}" | jq -R . | jq -s .)"
git_head="$(git rev-parse HEAD)"
source_tree_sha256="$( { git rev-parse HEAD && git diff --binary HEAD -- src sql config scripts vendor .cargo Cargo.toml Cargo.lock build.rs .env.example && git ls-files -z -o --exclude-standard -- src sql config scripts vendor .cargo build.rs .env.example | xargs -0 -r sha256sum; } | sha256sum | awk '{print $1}')"

jq -n \
  --arg git_head "$git_head" \
  --arg source_tree_sha256 "$source_tree_sha256" \
  --argjson test_filter_count "$test_filter_count" \
  --argjson selected_test_case_count "$selected_test_case_count" \
  --argjson test_filters "$test_filter_names_json" \
  '{
  artifact_version: "qdrant_postgres_failure_contract_proof_v1",
  proof_kind: "forced_failure_contract_unit_harness",
  harness: "scripts/proof_qdrant_postgres_failure_contract.sh",
  test_binary: "amai-indexer-proof",
  git_head: $git_head,
  source_tree_sha256: $source_tree_sha256,
  test_filter_count: $test_filter_count,
  selected_test_case_count: $selected_test_case_count,
  test_filters: $test_filters,
  zero_test_filter_rejected: true,
  forced_runtime_seam: "post_qdrant_update_before_or_at_postgres_failure",
  runtime_test_surface: {
    entrypoint: "index_project_file_under_lock",
    existing_document_compensation_failure_emits_observability_verdict: true,
    manual_recovery_bundle_written_for_manual_investigation: true
  },
  branch_contract: {
    before_qdrant_update: {
      consistency_state: "postgres_failure_before_qdrant_update",
      required_action: "retry_or_investigate_postgres_before_retrying_qdrant_mutation"
    },
    compensated_rollback: {
      consistency_state: "cross_store_consistency_restored_by_compensation",
      required_action: "no_further_cross_store_recovery_required"
    },
    commit_outcome_unknown: {
      consistency_state: "cross_store_consistency_unknown_commit_outcome",
      required_action: "manual_cross_store_investigation_required"
    },
    compensation_failure: {
      consistency_state: "cross_store_inconsistent_after_compensation_failure",
      required_action: "manual_cross_store_investigation_required"
    }
  },
  observability_contract: {
    emitted_stage: "index_project.qdrant_postgres_failure_verdict",
    emitter_level_proof: true,
    emitted_fields: [
      "failure_mode",
      "failure_phase",
      "failure_sqlstate",
      "compensation_attempted",
      "compensation_succeeded",
      "consistency_state",
      "required_action"
    ]
  },
  maturity_disclaimer: {
    distributed_transaction_maturity: false,
    crash_safe_runtime_fault_injection_proven: false,
    reason: "unit-level forced failure contract and emitter proof only"
  }
}' > "$PROOF_CONTRACT"

jq -e \
  --arg git_head "$git_head" \
  --arg source_tree_sha256 "$source_tree_sha256" \
  --argjson test_filter_count "$test_filter_count" \
  --argjson selected_test_case_count "$selected_test_case_count" \
  --argjson test_filters "$test_filter_names_json" \
  '
  .artifact_version == "qdrant_postgres_failure_contract_proof_v1"
  and .proof_kind == "forced_failure_contract_unit_harness"
  and .test_binary == "amai-indexer-proof"
  and .git_head == $git_head
  and .source_tree_sha256 == $source_tree_sha256
  and .test_filter_count == $test_filter_count
  and .selected_test_case_count == $selected_test_case_count
  and .test_filters == $test_filters
  and .zero_test_filter_rejected == true
  and .forced_runtime_seam == "post_qdrant_update_before_or_at_postgres_failure"
  and .runtime_test_surface.entrypoint == "index_project_file_under_lock"
  and .runtime_test_surface.existing_document_compensation_failure_emits_observability_verdict == true
  and .runtime_test_surface.manual_recovery_bundle_written_for_manual_investigation == true
  and .branch_contract.before_qdrant_update.consistency_state == "postgres_failure_before_qdrant_update"
  and .branch_contract.before_qdrant_update.required_action == "retry_or_investigate_postgres_before_retrying_qdrant_mutation"
  and .branch_contract.compensated_rollback.consistency_state == "cross_store_consistency_restored_by_compensation"
  and .branch_contract.compensated_rollback.required_action == "no_further_cross_store_recovery_required"
  and .branch_contract.commit_outcome_unknown.consistency_state == "cross_store_consistency_unknown_commit_outcome"
  and .branch_contract.commit_outcome_unknown.required_action == "manual_cross_store_investigation_required"
  and .branch_contract.compensation_failure.consistency_state == "cross_store_inconsistent_after_compensation_failure"
  and .branch_contract.compensation_failure.required_action == "manual_cross_store_investigation_required"
  and .observability_contract.emitted_stage == "index_project.qdrant_postgres_failure_verdict"
  and .observability_contract.emitter_level_proof == true
  and (.observability_contract.emitted_fields | index("consistency_state") != null)
  and (.observability_contract.emitted_fields | index("required_action") != null)
  and .maturity_disclaimer.distributed_transaction_maturity == false
  and .maturity_disclaimer.crash_safe_runtime_fault_injection_proven == false
' "$PROOF_CONTRACT" >/dev/null

echo "== Done: cross-store failure contract PASS (filters=$test_filter_count cases=$selected_test_case_count); artifact=$PROOF_CONTRACT =="
