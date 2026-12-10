#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
AMAI_PROOF_REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

source "${AMAI_PROOF_REPO_ROOT}/scripts/load_env.sh"
source "${AMAI_PROOF_REPO_ROOT}/scripts/isolate_proof_environment.sh"
"${AMAI_PROOF_REPO_ROOT}/scripts/prepare_isolated_test_fixtures.sh"
source "./scripts/stage2_fixture_roots.sh"
stage2_prepare_fixture_roots "$PWD"

maintenance_active=0
if command -v systemctl >/dev/null 2>&1 && systemctl --user is-active --quiet amai-maintenance.service 2>/dev/null; then
  maintenance_active=1
  # Never restart the production stack underneath an active maintenance/indexing worker.
  # Reuse only the already-running authenticated services after read-only readiness checks.
  psql "${AMI_POSTGRES_DSN}" -XAtq -v ON_ERROR_STOP=1 -c 'SELECT 1' >/dev/null
  bash ./scripts/verify_qdrant_authenticated_runtime.sh
  cargo run --release --quiet -- bootstrap stack
  echo "[proof_accuracy] existing PostgreSQL/Qdrant stack is ready; skipped lifecycle transition" >&2
elif [[ "${AMAI_REUSE_EXISTING_STACK:-0}" == "1" ]]; then
  # Explicitly reuse an already-running stack without Docker/systemd lifecycle changes.
  psql "${AMI_POSTGRES_DSN}" -XAtq -v ON_ERROR_STOP=1 -c 'SELECT 1' >/dev/null
  bash ./scripts/verify_qdrant_authenticated_runtime.sh
  cargo run --release --quiet -- bootstrap stack
  echo "[proof_accuracy] explicit reuse of the existing stack; skipped lifecycle transition" >&2
  maintenance_active=1
else
  ./scripts/bootstrap_stack.sh
fi
if [[ "${maintenance_active}" == "0" ]]; then
  ./scripts/benchmark_contamination_preflight.sh
else
  echo "[proof_accuracy] accuracy-only run; skipped benchmark process preflight while production observe/maintenance are active" >&2
fi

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

artifact_stamp="$(date -u +%Y%m%dT%H%M%S%N)"
artifact_dir="${AMAI_ACCURACY_PROOF_ARTIFACT_ROOT:-target/accuracy-proof}/${artifact_stamp}"
mkdir -p "${artifact_dir}"
printf '%s\n' "$output" > "${artifact_dir}/accuracy-verification.json"
proof_source_sha256="$( { git rev-parse HEAD && git diff --binary HEAD -- src sql config scripts vendor .cargo Cargo.toml Cargo.lock build.rs .env.example && git ls-files -z -o --exclude-standard -- src sql config scripts vendor .cargo build.rs .env.example | xargs -0 -r sha256sum; } | sha256sum | cut -d' ' -f1)"
{
  printf 'status=PASS\n'
  printf 'database=%s\n' "${AMI_PG_DB}"
  printf 'git_head=%s\n' "$(git rev-parse HEAD)"
  printf 'source_sha256=%s\n' "${proof_source_sha256}"
  printf 'isolated_qdrant_collection=%s\n' "${AMI_QDRANT_COLLECTION_CODE:-}"
  printf 'isolated_s3_bucket=%s\n' "${AMI_S3_BUCKET_ARTIFACTS:-}"
} > "${artifact_dir}/manifest.txt"
printf 'proof_accuracy: ok (artifact=%s)\n' "${artifact_dir}"
