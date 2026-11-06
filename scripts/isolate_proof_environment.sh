#!/usr/bin/env bash
# Source after load_env.sh in proof scripts. Fail closed unless all database/vector writes
# are redirected away from the live database and into the dedicated test namespace.
set -euo pipefail

proof_source_db_dsn="${AMI_POSTGRES_DSN:-}"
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

export AMI_PG_DB="amai_test"
export AMI_POSTGRES_DSN="${proof_db_endpoint%/*}/amai_test${proof_db_query}"
export AMI_APP_POSTGRES_DSN="${proof_app_endpoint%/*}/amai_test${proof_app_query}"

proof_test_name() {
  local value="${1:-}"
  [[ -z "${value}" ]] && return 0
  if [[ "${value}" == *_test ]]; then
    printf '%s' "${value}"
  else
    printf '%s_test' "${value}"
  fi
}
for key in AMI_QDRANT_COLLECTION_CODE AMI_QDRANT_ALIAS_CODE AMI_QDRANT_COLLECTION_MEMORY AMI_QDRANT_ALIAS_MEMORY; do
  if [[ -n "${!key:-}" ]]; then
    export "${key}=$(proof_test_name "${!key}")"
  fi
done

case "${AMI_POSTGRES_DSN}" in
  */amai_test|*/amai_test\?*) ;;
  *) echo "ОТКАЗ: proof DSN is not amai_test" >&2; return 2 2>/dev/null || exit 2 ;;
esac
case "${AMI_POSTGRES_DSN}" in
  *agent_memory_index*) echo "ОТКАЗ: production database DSN is forbidden in proofs" >&2; return 2 2>/dev/null || exit 2 ;;
esac
export AMI_EDGE_CACHE_PATH="${TMPDIR:-/tmp}/amai-proof-edge-cache-${BASHPID:-$$}.db"
export AMAI_ISOLATED_PROOF=1
