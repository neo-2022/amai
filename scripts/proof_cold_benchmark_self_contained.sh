#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "${script_dir}/.." && pwd)"
output_dir="${repo_root}/state/cold-benchmark/self-contained-proof"
source "${repo_root}/scripts/load_env.sh"
source "${repo_root}/scripts/isolate_proof_environment.sh"
"${repo_root}/scripts/prepare_isolated_test_fixtures.sh"

# A dedicated temporary repo root and project code keep this proof independent from
# other proofs that may already have registered the canonical Amai repo root in amai_test.
temp_repo="$(mktemp -d /tmp/amai-cold-self-contained-repo.XXXXXX)"
temp_manifest="$(mktemp /tmp/amai-cold-self-contained-manifest.XXXXXX)"
project_code="proof_cold_self_contained_$(date +%s%N)"
cleanup() {
  rm -rf "${temp_repo}"
  rm -f "${temp_manifest}"
}
trap cleanup EXIT

cd "${repo_root}"
for relative_path in \
  docs/AGENT_START_HERE.md \
  docs/OPERATIONS.md \
  docs/ARCHITECTURE.md \
  scripts/repo_hygiene_guard.sh \
  config/cold_benchmark_self_contained.toml \
  src/config.rs \
  docs/IMPLEMENTATION_GATES.md \
  scripts/agent_preflight.sh; do
  mkdir -p "${temp_repo}/$(dirname "${relative_path}")"
  cp "${repo_root}/${relative_path}" "${temp_repo}/${relative_path}"
done
python3 - "${repo_root}/config/cold_benchmark_self_contained.toml" "${temp_manifest}" "${temp_repo}" "${project_code}" <<'PY_MANIFEST'
from pathlib import Path
import sys
source, target, repo_root, project_code = sys.argv[1:]
text = Path(source).read_text()
text = text.replace('repo_root = "."', f'repo_root = "{repo_root}"')
text = text.replace('code = "amai"', f'code = "{project_code}"')
text = text.replace('repo_code = "amai"', f'repo_code = "{project_code}"')
text = text.replace('expected_projects = ["amai"]', f'expected_projects = ["{project_code}"]')
Path(target).write_text(text)
Path(repo_root, 'config/cold_benchmark_self_contained.toml').write_text(text)
PY_MANIFEST
./scripts/cold_benchmark.sh \
  --manifest "${temp_manifest}" \
  --cycles 1 \
  --output-dir "${output_dir}" >/tmp/amai_cold_benchmark_self_contained.json

python3 - <<'PY'
import json
from pathlib import Path

payload = json.loads(Path("/tmp/amai_cold_benchmark_self_contained.json").read_text())
node = payload["cold_benchmark"]
summary = node["machine_readable_summary"]
coverage = node["dataset_coverage"]
query_coverage = node["query_coverage"]
canonical_eval = node["canonical_eval"]
dashboard_scope = node["dashboard_scope"]

assert summary["sample_count"] >= 8
assert summary["precision"] >= 0.997
assert summary["recall"] >= 0.997
assert summary["hit_rate"] >= 0.997
assert summary["leakage"] == 0
assert summary["error_rate"] == 0.0
assert coverage["repo_count"] == 1
assert query_coverage["query_slice_count"] >= 8
assert dashboard_scope["class"] == "proof"
assert dashboard_scope["canonical_for_dashboard"] is False
assert canonical_eval["eval_verdict_model_version"] == "memory-eval-verdict-v1"
assert len(canonical_eval["probes"]) == summary["sample_count"]
assert canonical_eval["verdict_counts"]
PY

test -f "${output_dir}/summary.json"
test -f "${output_dir}/report.md"
test -f "${output_dir}/samples.csv"

printf 'proof_cold_benchmark_self_contained: ok\n'
