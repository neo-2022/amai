#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

# This proof writes startup/restore artifacts, so it must never run against the
# live database. Use the isolated amai fixture and bind it to a unique test
# repo root instead of resolving the source checkout to whichever proof project
# happens to own that path in amai_test.
case "${AMI_POSTGRES_DSN:-}" in
  */amai_test|*/amai_test\?*) ;;
  *)
    echo "ОТКАЗ: graph-first restore proof requires isolated amai_test" >&2
    exit 2
    ;;
esac
source_repo_root="$(pwd)"
./scripts/prepare_isolated_test_fixtures.sh
test_project_root="/tmp/amai-test-fixtures/amai"
mkdir -p "${test_project_root}/scripts"
for marker in Cargo.toml compose.yaml scripts/run_mcp_stdio.sh; do
  mkdir -p "${test_project_root}/$(dirname "$marker")"
  ln -sfn "${source_repo_root}/$marker" "${test_project_root}/$marker"
done

mkdir -p state/locks
exec 9>state/locks/graph_first_startup_restore_projection.lock
flock --exclusive 9

cargo test --quiet task_graph_projection_
cargo test --quiet compact_project_task_surfaces_preserve_already_compacted_counts
cargo test --quiet continuity_startup_summary_surfaces_execctl_and_prompt_state

# Seed a real isolated ExecCtl workline so the projection must validate against
# a corresponding active lease/source event instead of passing on an empty DB.
export AMAI_REPO_ROOT="${test_project_root}"
export AMAI_AGENT_SCOPE="graph_first_restore_authority_proof"
export AMAI_PLATFORM_THREAD_ID="graph-first-restore-proof-thread"
export AMAI_OPERATOR_REDIRECT_PROVENANCE="proof_harness:proof_graph_first_startup_restore_projection.sh"
target/debug/amai continuity handoff \
  --project amai \
  --namespace continuity \
  --headline "Graph-first restore proof fixture workline" \
  --next-step "Validate graph-first startup projection against the active ExecCtl control invariant."

./scripts/continuity_startup.sh \
  --repo-root "${test_project_root}" \
  --namespace continuity \
  --json >/dev/null

state_file="${test_project_root}/.amai/continuity/project-chat-startup-state.json"
test -f "${state_file}"

jq -e '
  .continuity_startup_summary.task_graph_projection_validation as $validation
  | .continuity_startup_summary.project_task_tree as $tree
  | .continuity_startup_summary.project_task_ledger as $ledger
  | ($validation.status // "") as $status
  | ($validation.truth_claim == false)
    and (
      if $status == "fallback_to_execctl_ledger" then
        $validation.projection_source == "execctl_ledger_fallback"
        and ($validation.reason | type == "string" and length > 0)
        and ($ledger.storage_lane == "ami.execctl_task_ledger_entries")
      else
        $status == "valid"
        and $validation.projection_source == "graph_first_sql_validated"
        and $validation.control_invariant.status == "passed"
        and (($validation.warnings.legacy_hot_historical_sql_nodes_count // 0) == 0)
        and $tree.projection_kind == "task-graph-startup-projection-v1"
        and $tree.edges_total_source == "bounded_projection_edges"
        and $tree.synthetic_nodes_count == 1
        and $tree.nodes_preview_count == (($tree.sql_nodes_preview_count // 0) + 1)
        and ($tree.edge_preview_limited | type == "boolean")
        and ($tree.source_truth_tables | index("ami.task_node_edges") != null)
        and $ledger.edge_storage_lane == "ami.task_node_edges"
        and $ledger.entries_preview_count == $tree.sql_nodes_preview_count
        and (
          if (($validation.projection_excluded_sql_nodes_count // 0) > 0) then
            (.continuity_startup_summary.project_task_tree_summary | type == "string" and contains("excluded_legacy("))
            and (.continuity_startup_summary.project_task_ledger_summary | type == "string" and contains("excluded_legacy("))
          else
            true
          end
        )
      end
    )
' "${state_file}" >/dev/null

echo "proof_graph_first_startup_restore_projection: ok"
