#!/usr/bin/env bash
set -Eeuo pipefail

EXPECTED_BINARY=""
if [[ -n "${1:-}" ]]; then
  EXPECTED_BINARY="$(readlink -f -- "$1")"
fi

for command_name in ps readlink sha256sum strings grep ss sed docker python3 cut head awk; do
  command -v "$command_name" >/dev/null 2>&1 || {
    printf 'ERROR: required command not found: %s\n' "$command_name" >&2
    exit 2
  }
done

required_markers=(
  'different payload/vector fingerprint'
  'Qdrant collection meets the point-ID reservation majority-write contract'
  'does not support atomic insert_only writes (requires >='
  'index_project.qdrant_point_id_lock_wait'
  'index_project.qdrant_point_id_ownership_check'
  'index_project.qdrant_point_id_reservation_commit'
  '_amai_staged_vector_sha256'
  'uq_ami_code_chunks_qdrant_point_id_global'
  'pg_advisory_xact_lock'
  'pg_advisory_xact_lock_shared'
  'qdrant_alias_binding_advisory_lock_key'
  'AMI_REQUIRE_INDEXER_POSTGRES_DSN'
  'AMI_REQUIRE_QDRANT_API_KEY'
  'AMI_QDRANT_API_KEY'
  'AMI_INDEXER_DB_USER'
  'has_unexpected_table_privileges'
  'has_unexpected_column_privileges'
  'has_default_privileges'
  'dedicated code-index writer DSN user/password/database does not match its declared identity'
  'physical_collection'
  'insert_only'
  'Qdrant cleanup marker targets a different code alias'
  'Qdrant code alias binding is not the configured collection'
  'read_consistency'
  'memory vectors: insert-only upsert failed'
)

mapfile -t pids < <(
  ps -eo pid=,comm= | awk '$2 == "amai" { print $1 }' | sort -n -u
)
if [[ "${#pids[@]}" -eq 0 ]]; then
  printf 'ERROR: no running Amai process found; no writer runtime can be verified\n' >&2
  exit 1
fi

failures=0
for qport in ${AMAI_QDRANT_HOST_PORTS:-56333 56334}; do
  while IFS= read -r socket_line; do
    [[ -n "$socket_line" ]] || continue
    socket_pid="$(sed -n 's/.*pid=\([0-9][0-9]*\).*/\1/p' <<<"$socket_line" | head -1)"
    if [[ -z "$socket_pid" ]]; then
      printf 'ERROR: Qdrant TCP client socket has no inspectable owner PID on port %s: %s\n' "$qport" "$socket_line" >&2
      failures=$((failures + 1))
      continue
    fi
    if [[ " ${pids[*]} " != *" $socket_pid "* ]]; then
      socket_comm="$(ps -p "$socket_pid" -o comm= 2>/dev/null || echo exited)"
      socket_exe="$(readlink -f "/proc/$socket_pid/exe" 2>/dev/null || echo unavailable)"
      printf 'ERROR: non-Amai/unknown process owns an established Qdrant client socket: port=%s pid=%s comm=%s exe=%s\n' \
        "$qport" "$socket_pid" "$socket_comm" "$socket_exe" >&2
      failures=$((failures + 1))
    else
      printf 'INFO: Qdrant client socket owner is an inventoried Amai process: port=%s pid=%s\n' "$qport" "$socket_pid"
    fi
  done < <(ss -H -tnp state established "( dport = :$qport )" 2>/dev/null)
done

for pid in "${pids[@]}"; do
  [[ -r "/proc/$pid/cmdline" && -e "/proc/$pid/exe" ]] || {
    printf 'ERROR: Amai daemon PID %s disappeared during read-only inspection\n' "$pid" >&2
    failures=$((failures + 1))
    continue
  }
  exe="$(readlink -f "/proc/$pid/exe")"
  command_line="$(tr '\0' ' ' < "/proc/$pid/cmdline")"
  if [[ "$command_line" == *'maintenance serve'* || "$command_line" == *'index-project'* ]]; then
    process_env="$(tr '\0' '\n' < "/proc/$pid/environ")"
    for required_env in AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_QDRANT_API_KEY; do
      if ! grep -Eq "^${required_env}=.+$" <<<"$process_env"; then
        printf 'ERROR: indexing PID %s lacks required dedicated writer environment variable %s\n' "$pid" "$required_env" >&2
        failures=$((failures + 1))
      fi
    done
    if ! grep -Fxq 'AMI_REQUIRE_INDEXER_POSTGRES_DSN=1' <<<"$process_env" || \
       ! grep -Fxq 'AMI_INDEXER_DB_USER=ami_indexer' <<<"$process_env" || \
       ! grep -Fxq 'AMI_REQUIRE_QDRANT_API_KEY=1' <<<"$process_env"; then
      printf 'ERROR: indexing PID %s does not enforce dedicated PostgreSQL writer and authenticated Qdrant client mode\n' "$pid" >&2
      failures=$((failures + 1))
    fi
    process_key="$(grep '^AMI_QDRANT_API_KEY=' <<<"$process_env" | head -1 | cut -d= -f2-)"
    process_key_sha="$(printf '%s' "$process_key" | sha256sum | awk '{print $1}')"
    qdrant_key_sha="$(docker inspect ami-qdrant --format '{{json .Config.Env}}' | python3 -c 'import hashlib,json,sys; env=json.load(sys.stdin); keys=[x.split("=",1)[1] for x in env if x.startswith("QDRANT__SERVICE__API_KEY=")]; print(hashlib.sha256(keys[0].encode()).hexdigest() if len(keys)==1 else "missing-or-ambiguous")' 2>/dev/null || echo unavailable)"
    if [[ "$process_key_sha" != "$qdrant_key_sha" || "$process_key_sha" == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855" ]]; then
      printf 'ERROR: indexing PID %s Qdrant API key does not match the running Qdrant container credential\n' "$pid" >&2
      failures=$((failures + 1))
    else
      printf 'INFO: indexing PID %s Qdrant API-key fingerprint matches the running Qdrant container\n' "$pid"
    fi
    unset process_key process_key_sha qdrant_key_sha process_env
  fi
  binary_sha256="$(sha256sum "$exe" | awk '{print $1}')"
  release_dir="$(dirname "$exe")"
  version_file="$release_dir/VERSION"
  printf 'pid=%s\nexe=%s\nbinary_sha256=%s\ncommand=%s\n' \
    "$pid" "$exe" "$binary_sha256" "$command_line"

  if [[ -n "$EXPECTED_BINARY" && "$exe" != "$EXPECTED_BINARY" ]]; then
    printf 'ERROR: PID %s is running %s, expected %s\n' "$pid" "$exe" "$EXPECTED_BINARY" >&2
    failures=$((failures + 1))
  fi

  if [[ ! -f "$version_file" ]]; then
    printf 'ERROR: active binary %s has no adjacent VERSION provenance file\n' "$exe" >&2
    failures=$((failures + 1))
  else
    source_sha256="$(sed -n 's/^source_sha256=//p' "$version_file" | head -1)"
    recorded_binary_sha256="$(sed -n 's/^binary_sha256=//p' "$version_file" | head -1)"
    git_head="$(sed -n 's/^git_head=//p' "$version_file" | head -1)"
    test_scope="$(sed -n 's/^test_scope=//p' "$version_file" | head -1)"
    proof_artifact="$(sed -n 's/^qdrant_point_id_proof_artifact=//p' "$version_file" | head -1)"
    proof_source_sha256=""
    proof_git_head=""
    if [[ "$proof_artifact" == /* && -f "$proof_artifact/proof-manifest.txt" ]]; then
      proof_source_sha256="$(sed -n 's/^source_tree_sha256=//p' "$proof_artifact/proof-manifest.txt" | head -1)"
      proof_git_head="$(sed -n 's/^git_head=//p' "$proof_artifact/proof-manifest.txt" | head -1)"
    fi
    printf 'git_head=%s\nsource_sha256=%s\nrecorded_binary_sha256=%s\ntest_scope=%s\nproof_artifact=%s\nproof_git_head=%s\nproof_source_sha256=%s\n' \
      "$git_head" "${source_sha256:-missing}" "${recorded_binary_sha256:-missing}" "${test_scope:-missing}" "${proof_artifact:-missing}" "${proof_git_head:-missing}" "${proof_source_sha256:-missing}"
    if [[ "$recorded_binary_sha256" != "$binary_sha256" ]]; then
      printf 'ERROR: VERSION binary_sha256 does not match PID %s executable\n' "$pid" >&2
      failures=$((failures + 1))
    fi
    if [[ ! "$source_sha256" =~ ^[a-f0-9]{64}$ ]]; then
      printf 'ERROR: VERSION lacks a full source_sha256 for PID %s executable\n' "$pid" >&2
      failures=$((failures + 1))
    fi
    if [[ "$proof_source_sha256" != "$source_sha256" || "$proof_git_head" != "$git_head" ]]; then
      printf 'ERROR: release VERSION source/git provenance does not match the isolated proof artifact for PID %s\n' "$pid" >&2
      failures=$((failures + 1))
    fi
    if [[ "$proof_artifact" != /* || ! -f "$proof_artifact/proof-manifest.txt" ]] || \
       ! grep -qx 'status=PASS' "$proof_artifact/proof-manifest.txt" 2>/dev/null; then
      printf 'ERROR: deployed release VERSION does not reference a completed PASS Qdrant point-ID proof artifact\n' >&2
      failures=$((failures + 1))
    fi
  fi

  binary_strings="$(strings "$exe")"
  for marker in "${required_markers[@]}"; do
    if ! grep -Fq -- "$marker" <<<"$binary_strings"; then
      printf 'ERROR: PID %s binary is missing required Qdrant point-ID marker: %s\n' "$pid" "$marker" >&2
      failures=$((failures + 1))
    fi
  done
  unset binary_strings
  printf '\n'
done

if [[ "$failures" -ne 0 ]]; then
  printf 'BLOCKED: %s deployed writer provenance/contract check(s) failed. This check is read-only and does not query PostgreSQL or Qdrant.\n' "$failures" >&2
  exit 1
fi
printf 'PASS: all running Amai daemon binaries match the expected release, source/binary provenance, and Qdrant point-ID safety markers.\n'
