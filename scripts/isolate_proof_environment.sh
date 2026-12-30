#!/usr/bin/env bash
# Source after load_env.sh in proof scripts. Fail closed unless all database/vector writes
# are redirected away from the live database and into the dedicated test namespace.
set -euo pipefail

proof_source_db_dsn="${AMI_POSTGRES_DSN:-}"
proof_database_name="${AMAI_PROOF_DATABASE_NAME:-amai_test}"
if [[ ! "${proof_database_name}" =~ ^[a-z][a-z0-9_]{0,54}_test$ ]]; then
  echo "ОТКАЗ: AMAI_PROOF_DATABASE_NAME must be a lowercase database name ending in _test" >&2
  return 2 2>/dev/null || exit 2
fi
if [[ -z "${proof_source_db_dsn}" ]]; then
  echo "ОТКАЗ: AMI_POSTGRES_DSN is required before proof isolation" >&2
  return 2 2>/dev/null || exit 2
fi
proof_db_endpoint="${proof_source_db_dsn%%\?*}"
proof_db_query=""
if [[ "${proof_source_db_dsn}" == *\?* ]]; then proof_db_query="?${proof_source_db_dsn#*\?}"; fi
if [[ "${proof_db_endpoint}" != */* ]]; then
  echo "ОТКАЗ: AMI_POSTGRES_DSN must be a URL DSN with an explicit database path" >&2
  return 2 2>/dev/null || exit 2
fi
proof_app_source_dsn="${AMI_APP_POSTGRES_DSN:-${proof_source_db_dsn}}"
proof_app_endpoint="${proof_app_source_dsn%%\?*}"
proof_app_query=""
if [[ "${proof_app_source_dsn}" == *\?* ]]; then proof_app_query="?${proof_app_source_dsn#*\?}"; fi
proof_writer_source_dsn="${AMI_INDEXER_POSTGRES_DSN:-}"
proof_writer_endpoint="${proof_writer_source_dsn%%\?*}"
proof_writer_query=""
if [[ "${proof_writer_source_dsn}" == *\?* ]]; then proof_writer_query="?${proof_writer_source_dsn#*\?}"; fi

export AMI_PG_DB="${proof_database_name}"
export AMI_POSTGRES_DSN="${proof_db_endpoint%/*}/${proof_database_name}${proof_db_query}"
export AMI_APP_POSTGRES_DSN="${proof_app_endpoint%/*}/${proof_database_name}${proof_app_query}"
if [[ -n "${proof_writer_source_dsn}" ]]; then
  if [[ "${proof_writer_endpoint}" != *://*/* ]]; then
    echo "ОТКАЗ: AMI_INDEXER_POSTGRES_DSN must be a URL DSN with an explicit database path" >&2
    return 2 2>/dev/null || exit 2
  fi
  export AMI_INDEXER_POSTGRES_DSN="${proof_writer_endpoint%/*}/${proof_database_name}${proof_writer_query}"
fi

proof_test_name() {
  local value="${1:-}"
  [[ -z "${value}" ]] && return 0
  if [[ "${proof_database_name}" != "amai_test" ]]; then
    local database_suffix="_${proof_database_name}"
    case "${value}" in
      *"${database_suffix}") printf '%s' "${value}" ;;
      *) printf '%s%s' "${value}" "${database_suffix}" ;;
    esac
    return 0
  fi
  if [[ "${value}" == *_test ]]; then
    printf '%s' "${value}"
  else
    printf '%s_test' "${value}"
  fi
}
proof_s3_test_name() {
  local value="${1:-}"
  [[ -z "${value}" ]] && return 0
  local database_suffix="-${proof_database_name//_/-}"
  if [[ "${proof_database_name}" == "amai_test" ]]; then
    database_suffix="-amai-test"
  fi
  case "${value}" in
    *"${database_suffix}") printf '%s' "${value}" ;;
    *) printf '%s%s' "${value}" "${database_suffix}" ;;
  esac
}
for key in AMI_QDRANT_COLLECTION_CODE AMI_QDRANT_ALIAS_CODE AMI_QDRANT_COLLECTION_MEMORY AMI_QDRANT_ALIAS_MEMORY; do
  if [[ -n "${!key:-}" ]]; then
    export "${key}=$(proof_test_name "${!key}")"
  fi
done
for key in AMI_S3_BUCKET_ARTIFACTS AMI_S3_BUCKET_TRANSCRIPTS AMI_S3_BUCKET_CONTEXT; do
  if [[ -n "${!key:-}" ]]; then
    bucket_name="$(proof_s3_test_name "${!key}")"
    if [[ ! "${bucket_name}" =~ ^[a-z0-9][a-z0-9.-]{1,61}[a-z0-9]$ || "${bucket_name}" == *..* || "${bucket_name}" == *.-* || "${bucket_name}" == *-. ]]; then
      echo "ОТКАЗ: isolated S3 bucket name is not DNS-compatible: ${bucket_name}" >&2
      return 2 2>/dev/null || exit 2
    fi
    export "${key}=${bucket_name}"
  fi
done

proof_selected_db="${AMI_POSTGRES_DSN%%\?*}"
proof_selected_db="${proof_selected_db##*/}"
if [[ "${proof_selected_db}" != "${proof_database_name}" ]]; then
  echo "ОТКАЗ: proof DSN database does not match the selected isolated test database" >&2
  return 2 2>/dev/null || exit 2
fi
case "${AMI_POSTGRES_DSN}" in
  *agent_memory_index*) echo "ОТКАЗ: production database DSN is forbidden in proofs" >&2; return 2 2>/dev/null || exit 2 ;;
esac
export AMI_EDGE_CACHE_PATH="${TMPDIR:-/tmp}/amai-proof-edge-cache-${BASHPID:-$$}.db"
export AMAI_ISOLATED_PROOF=1
