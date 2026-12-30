#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

dsn="${AMI_POSTGRES_DSN:-}"
proof_database_name="${AMAI_PROOF_DATABASE_NAME:-amai_test}"
if [[ ! "${proof_database_name}" =~ ^[a-z][a-z0-9_]{0,54}_test$ ]]; then
  echo "ОТКАЗ: подготовка тестовых фикстур допускается только в отдельной БД с суффиксом _test" >&2
  exit 2
fi
dsn_database="${dsn%%\?*}"
dsn_database="${dsn_database##*/}"
if [[ "${dsn_database}" != "${proof_database_name}" ]]; then
  echo "ОТКАЗ: DSN не совпадает с выбранной изолированной тестовой БД" >&2
  exit 2
fi

run_amai() {
  cargo run --quiet -- "$@" >/tmp/amai-isolated-fixture-setup.log 2>&1 || {
    cat /tmp/amai-isolated-fixture-setup.log >&2
    return 1
  }
}

# Ensure the isolated database schema exists before registering shared fixtures.
run_amai bootstrap schema
run_amai workspace ensure --code default --display-name Default

fixture_root="/tmp/amai-test-fixtures"
mkdir -p "$fixture_root"

ensure_project() {
  local code="$1"
  local display_name="$2"
  local source_root="$PWD/fixtures/$code"
  local fallback_root="$fixture_root/$code"
  local existing_root

  existing_root="$(psql "$dsn" -X -tA -v ON_ERROR_STOP=1 -c \
    "SELECT repo_root FROM ami.projects WHERE code = '$code' LIMIT 1")"

  if [[ -z "$existing_root" ]]; then
    mkdir -p "$fallback_root"
    cp -a "$source_root/." "$fallback_root/"
    run_amai project register \
      --code "$code" \
      --display-name "$display_name" \
      --repo-root "$fallback_root" \
      --default-branch main \
      --workspace default \
      --visibility-scope project_shared
  elif [[ "$existing_root" == "$fallback_root" ]]; then
    mkdir -p "$existing_root"
    cp -a "$source_root/." "$existing_root/"
  elif [[ ! -d "$existing_root" ]]; then
    # После перезагрузки /tmp очищается: корень тестового проекта в amai_test восстанавливаем из fixtures/.
    # Для путей вне /tmp (чужие корни) по-прежнему отказываем.
    if [[ "$existing_root" == /tmp/* ]]; then
      mkdir -p "$existing_root"
      cp -a "$source_root/." "$existing_root/"
    else
      echo "ОТКАЗ: fixture project $code points at a missing repo root: $existing_root" >&2
      return 1
    fi
  fi

  run_amai namespace ensure \
    --project "$code" \
    --code default \
    --display-name Default \
    --retrieval-mode local_strict
  run_amai namespace ensure \
    --project "$code" \
    --code review \
    --display-name Review \
    --retrieval-mode local_plus_related
}

ensure_project project_alpha "Project Alpha"
ensure_project project_beta "Project Beta"

# Legacy proof scripts use the conventional project code `amai`; provide it only in amai_test.
amai_root="${fixture_root}/amai"
amai_existing_root="$(psql "$dsn" -X -tA -v ON_ERROR_STOP=1 -c \
  "SELECT repo_root FROM ami.projects WHERE code = 'amai' LIMIT 1")"
if [[ -z "$amai_existing_root" ]]; then
  mkdir -p "$amai_root"
  run_amai project register \
    --code amai \
    --display-name "Amai Isolated Proof Fixture" \
    --repo-root "$amai_root" \
    --default-branch main \
    --workspace default \
    --visibility-scope project_shared
elif [[ ! -d "$amai_existing_root" ]]; then
  mkdir -p "$amai_existing_root"
fi
for namespace in default continuity letta_memory_local review private shared procedural; do
  run_amai namespace ensure --project amai --code "$namespace" --display-name "$namespace" >/dev/null
done

run_amai relation add \
  --source project_alpha \
  --target project_beta \
  --relation-type shared_runtime \
  --shared-contour common_contour \
  --access-mode local_plus_related

run_amai access-policy ensure \
  --workspace default \
  --project project_alpha \
  --code proof_alpha_related_read \
  --display-name "Proof Alpha Related Read" \
  --object-class fact \
  --scope-type cross_project_linked \
  --precedence 250 \
  --can-read \
  --can-link \
  --can-import

run_amai access-policy ensure \
  --workspace default \
  --project project_beta \
  --code proof_beta_related_read \
  --display-name "Proof Beta Related Read" \
  --object-class fact \
  --scope-type cross_project_linked \
  --precedence 250 \
  --can-read \
  --can-link \
  --can-import

echo "[prepare_isolated_test_fixtures] БД=${proof_database_name} project_alpha/project_beta готовы" >&2
