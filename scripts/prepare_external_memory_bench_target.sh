#!/usr/bin/env bash
# Source this file from external-memory benchmark scripts, then call
# prepare_external_memory_bench_target "$REPO_ROOT" "$NAMESPACE".
set -euo pipefail

_external_memory_bench_dsn_for_database() {
    local dsn="$1"
    local query=""
    if [[ "$dsn" == *\?* ]]; then
        query="?${dsn#*\?}"
        dsn="${dsn%%\?*}"
    fi
    [[ "$dsn" == */* ]] || return 1
    printf '%s/amai_bench%s' "${dsn%/*}" "$query"
}

prepare_external_memory_bench_target() {
    local repo_root="$1"
    local namespace="$2"
    local project="benchrt_${namespace}"
    local runtime_root="$repo_root/state/external-benchmarks/runtime/$namespace/repo"
    local registered_root=""
    local namespace_count="0"

    source "$repo_root/scripts/load_env.sh"
    export AMI_POSTGRES_DSN="$(_external_memory_bench_dsn_for_database "$AMI_POSTGRES_DSN")"
    export AMI_APP_POSTGRES_DSN="$(_external_memory_bench_dsn_for_database "${AMI_APP_POSTGRES_DSN:-$AMI_POSTGRES_DSN}")"
    export AMI_PG_DB="amai_bench"

    case "$AMI_POSTGRES_DSN" in
        */amai_bench|*/amai_bench\?*) ;;
        *)
            echo "ОТКАЗ: external-memory benchmark must use the amai_bench database" >&2
            return 2
            ;;
    esac
    case "$AMI_APP_POSTGRES_DSN" in
        */amai_bench|*/amai_bench\?*) ;;
        *)
            echo "ОТКАЗ: application PostgreSQL DSN for external-memory benchmark must use amai_bench" >&2
            return 2
            ;;
    esac
    if [[ "$project" == "amai" || "$namespace" == "continuity" ]]; then
        echo "ОТКАЗ: benchmark runtime project and namespace must be dedicated to the benchmark" >&2
        return 2
    fi

    mkdir -p "$runtime_root"
    registered_root="$(psql "$AMI_POSTGRES_DSN" -X -tA -v ON_ERROR_STOP=1 -c "SELECT repo_root FROM ami.projects WHERE code = '$project'")"
    if [[ -z "$registered_root" ]]; then
        cargo run --quiet -- workspace ensure --code default --display-name Default >/dev/null
        cargo run --quiet -- project register \
            --code "$project" \
            --display-name "$project" \
            --repo-root "$runtime_root" \
            --default-branch main \
            --workspace default \
            --visibility-scope project_shared >/dev/null
        registered_root="$runtime_root"
    fi
    if [[ "$registered_root" != "$runtime_root" ]]; then
        echo "ОТКАЗ: benchmark project $project points to unexpected repo root: $registered_root" >&2
        return 2
    fi

    namespace_count="$(psql "$AMI_POSTGRES_DSN" -X -tA -v ON_ERROR_STOP=1 -c "SELECT COUNT(*) FROM ami.projects p JOIN ami.namespaces n USING(project_id) WHERE p.code = '$project' AND n.code = '$namespace'")"
    if [[ "$namespace_count" != "1" ]]; then
        cargo run --quiet -- namespace ensure \
            --project "$project" \
            --code "$namespace" \
            --display-name "$namespace" \
            --retrieval-mode local_strict >/dev/null
    fi

    export AMAI_EXTERNAL_MEMORY_BENCH_PROJECT="$project"
    echo "Benchmark database=amai_bench project=$project namespace=$namespace"
}
