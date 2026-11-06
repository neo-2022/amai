#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
AMAI_PROOF_REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

source "${AMAI_PROOF_REPO_ROOT}/scripts/load_env.sh"
source "${AMAI_PROOF_REPO_ROOT}/scripts/isolate_proof_environment.sh"
"${AMAI_PROOF_REPO_ROOT}/scripts/prepare_isolated_test_fixtures.sh"
source "./scripts/stage2_fixture_roots.sh"
stage2_prepare_fixture_roots "$PWD"

./scripts/bootstrap_stack.sh
./scripts/benchmark_contamination_preflight.sh

cargo run --release --quiet -- project register \
  --code project_alpha \
  --display-name "Project Alpha" \
  --repo-root "${AMAI_STAGE2_PROJECT_ALPHA_ROOT}"

cargo run --release --quiet -- project register \
  --code project_beta \
  --display-name "Project Beta" \
  --repo-root "${AMAI_STAGE2_PROJECT_BETA_ROOT}"

cargo run --release --quiet -- namespace ensure \
  --project project_alpha \
  --code review \
  --display-name Review \
  --retrieval-mode local_plus_related

cargo run --release --quiet -- namespace ensure \
  --project project_beta \
  --code review \
  --display-name Review \
  --retrieval-mode local_plus_related

cargo run --release --quiet -- relation add \
  --source project_alpha \
  --target project_beta \
  --relation-type shared_runtime \
  --shared-contour common_contour \
  --access-mode local_plus_related

cargo run --release --quiet -- index project \
  --code project_alpha \
  --path "${AMAI_STAGE2_PROJECT_ALPHA_ROOT}" \
  --namespace review \
  --limit-files 20

cargo run --release --quiet -- index project \
  --code project_beta \
  --path "${AMAI_STAGE2_PROJECT_BETA_ROOT}" \
  --namespace review \
  --limit-files 20

output="$(cargo run --release --quiet -- verify accuracy \
  --project project_alpha \
  --related-project project_beta \
  --namespace review)"

printf '%s\n' "$output" | rg '"accuracy_verification"' >/dev/null
printf '%s\n' "$output" | rg '"canonical_eval"' >/dev/null
printf '%s\n' "$output" | rg '"eval_verdict_model_version": "memory-eval-verdict-v1"' >/dev/null
printf '%s\n' "$output" | rg '"name": "strict_local_fail_closed"' >/dev/null
printf '%s\n' "$output" | rg '"name": "hostile_fail_closed"' >/dev/null

printf 'proof_accuracy: ok\n'
