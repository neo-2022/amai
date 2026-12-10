#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
VERIFY_MODE="${1:-live}"
case "$VERIFY_MODE" in
  live|--identity-only) ;;
  *) echo "BLOCKED: usage: $0 [--identity-only]" >&2; exit 2 ;;
esac
unset AMI_POSTGRES_DSN AMI_PG_DB AMI_INDEXER_POSTGRES_DSN AMI_INDEXER_DB_PASSWORD AMI_INDEXER_DB_USER AMI_REQUIRE_INDEXER_POSTGRES_DSN
source ./scripts/load_env.sh

if [[ "$VERIFY_MODE" == "live" && "${AMI_REQUIRE_INDEXER_POSTGRES_DSN:-0}" != "1" ]]; then
  echo "BLOCKED: strict dedicated PostgreSQL writer mode is not enabled" >&2
  exit 1
fi
command -v psql >/dev/null 2>&1 || {
  echo "BLOCKED: psql is required for read-only writer provenance verification" >&2
  exit 1
}
[[ -n "${AMI_POSTGRES_DSN:-}" && -n "${AMI_INDEXER_POSTGRES_DSN:-}" && -n "${AMI_INDEXER_DB_USER:-}" && -n "${AMI_PG_DB:-}" ]] || {
  echo "BLOCKED: PostgreSQL admin/writer DSN identity is incomplete" >&2
  exit 1
}

maintenance_pid=0
if [[ "$VERIFY_MODE" == "live" ]]; then
  maintenance_pid="$(systemctl --user show --property=MainPID --value amai-maintenance.service 2>/dev/null || echo 0)"
  [[ "$maintenance_pid" =~ ^[0-9]+$ && "$maintenance_pid" != 0 ]] || {
    echo "BLOCKED: amai-maintenance has no live MainPID" >&2
    exit 1
  }
  expected_exe="$(readlink -f "$HOME/.local/share/amai/current/amai" 2>/dev/null || true)"
  actual_exe="$(readlink -f "/proc/$maintenance_pid/exe" 2>/dev/null || true)"
  [[ -n "$expected_exe" && "$actual_exe" == "$expected_exe" ]] || {
    echo "BLOCKED: maintenance PID does not execute the current immutable release binary" >&2
    exit 1
  }
fi

umask 077
pgpass_dir="$(mktemp -d "${TMPDIR:-/tmp}/amai-pg-writer-verify.XXXXXX")"
trap 'rm -rf "$pgpass_dir"' EXIT
mapfile -t sanitized_dsns < <(python3 - "$pgpass_dir/pgpass" <<'PY'
from pathlib import Path
from urllib.parse import quote, unquote, urlsplit, urlunsplit
import os, sys

def parse(name):
    value = os.environ[name]
    parsed = urlsplit(value)
    if parsed.scheme not in ("postgres", "postgresql") or not parsed.hostname or not parsed.username or parsed.password is None:
        raise SystemExit(f"BLOCKED: {name} must be a PostgreSQL URL with host, username and password")
    host = parsed.hostname
    port = parsed.port or 5432
    user = unquote(parsed.username)
    password = unquote(parsed.password)
    database = unquote(parsed.path.lstrip("/"))
    if not database:
        raise SystemExit(f"BLOCKED: {name} has no database path")
    def pgpass_escape(field):
        return field.replace("\\", "\\\\").replace(":", "\\:")
    pgpass = ":".join(pgpass_escape(field) for field in (host, str(port), database, user, password))
    netloc = quote(user, safe="") + "@"
    netloc += f"[{host}]" if ":" in host and not host.startswith("[") else host
    netloc += f":{port}"
    sanitized = urlunsplit((parsed.scheme, netloc, "/" + quote(database, safe=""), parsed.query, parsed.fragment))
    return pgpass, sanitized

admin_pgpass, admin_url = parse("AMI_POSTGRES_DSN")
writer_pgpass, writer_url = parse("AMI_INDEXER_POSTGRES_DSN")
path = Path(sys.argv[1])
path.write_text(admin_pgpass + "\n" + writer_pgpass + "\n")
path.chmod(0o600)
print(admin_url)
print(writer_url)
PY
)
[[ "${#sanitized_dsns[@]}" == 2 && -f "$pgpass_dir/pgpass" && "$(stat -c '%a' "$pgpass_dir/pgpass")" == "600" ]] || {
  echo "BLOCKED: could not materialize a protected temporary PostgreSQL passfile" >&2
  exit 1
}
export PGPASSFILE="$pgpass_dir/pgpass"
export PGCONNECT_TIMEOUT=5
admin_dsn="${sanitized_dsns[0]}"
writer_dsn="${sanitized_dsns[1]}"

writer_identity="$(psql "$writer_dsn" -XAtq -v ON_ERROR_STOP=1 -c "SELECT current_user || ':' || current_database()")"
[[ "$writer_identity" == "${AMI_INDEXER_DB_USER}:${AMI_PG_DB}" ]] || {
  echo "BLOCKED: dedicated writer DSN did not authenticate as the declared identity/database" >&2
  exit 1
}

writer_visibility_contract="$(psql "$writer_dsn" -XAtq -v ON_ERROR_STOP=1 -c "SELECT NOT pg_catalog.row_security_active('ami.projects'::regclass) AND NOT pg_catalog.row_security_active('ami.namespaces'::regclass) AND NOT pg_catalog.row_security_active('ami.code_documents'::regclass) AND NOT pg_catalog.row_security_active('ami.code_chunks'::regclass)")"
[[ "$writer_visibility_contract" == "t" ]] || {
  echo "BLOCKED: dedicated writer does not have unrestricted row visibility for Qdrant cleanup reconciliation" >&2
  exit 1
}
writer_visibility_lock_contract="$(psql "$writer_dsn" -XAtq -v ON_ERROR_STOP=1 <<'SQL'
BEGIN READ ONLY;
LOCK TABLE ami.code_chunks, ami.code_documents, ami.namespaces, ami.projects IN ACCESS SHARE MODE;
COMMIT;
SELECT 't';
SQL
)"
[[ "$writer_visibility_lock_contract" == "t" ]] || {
  echo "BLOCKED: dedicated writer cannot hold ACCESS SHARE locks in a read-only transaction for a consistent Qdrant cleanup visibility snapshot" >&2
  exit 1
}

role_contract="$(psql "$admin_dsn" -XAtq -v ON_ERROR_STOP=1 -v writer="$AMI_INDEXER_DB_USER" -v db="$AMI_PG_DB" <<'SQL'
SELECT CASE WHEN r.rolcanlogin
  AND NOT r.rolsuper AND NOT r.rolcreatedb AND NOT r.rolcreaterole
  AND NOT r.rolreplication AND NOT r.rolbypassrls AND NOT r.rolinherit
  AND NOT EXISTS (SELECT 1 FROM pg_auth_members m WHERE m.member=r.oid OR m.roleid=r.oid)
   AND NOT EXISTS (SELECT 1 FROM pg_shdepend d WHERE d.refclassid='pg_authid'::regclass AND d.refobjid=r.oid AND d.deptype='o' AND d.dbid=(SELECT oid FROM pg_database WHERE datname=current_database()))
  AND NOT EXISTS (
      SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
      WHERE n.nspname='ami' AND c.relkind IN ('r','p','v','m','f')
        AND (
          has_table_privilege(r.rolname,c.oid,'UPDATE')
          OR has_table_privilege(r.rolname,c.oid,'TRUNCATE')
          OR has_table_privilege(r.rolname,c.oid,'REFERENCES')
          OR has_table_privilege(r.rolname,c.oid,'TRIGGER')
          OR has_table_privilege(r.rolname,c.oid,'SELECT') <> (c.relname IN ('projects','namespaces','code_documents','code_symbols','code_chunks'))
          OR has_table_privilege(r.rolname,c.oid,'INSERT') <> (c.relname IN ('namespaces','code_documents','code_symbols','code_chunks'))
          OR has_table_privilege(r.rolname,c.oid,'DELETE') <> (c.relname IN ('code_documents','code_symbols','code_chunks'))
      )
  )
  AND NOT EXISTS (
      SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
      WHERE n.nspname='ami'
        AND c.relkind IN ('r','p')
        AND c.relname IN ('projects','namespaces','code_documents','code_symbols','code_chunks')
        AND (c.relrowsecurity OR c.relforcerowsecurity)
  )
  AND NOT EXISTS (
      SELECT 1 FROM information_schema.column_privileges p
      WHERE p.table_schema='ami' AND p.grantee IN (r.rolname,'PUBLIC')
        AND p.privilege_type='UPDATE'
        AND NOT (
          (p.table_name='projects' AND p.column_name='updated_at')
          OR (p.table_name='namespaces' AND p.column_name IN ('display_name','retrieval_mode','updated_at'))
          OR (p.table_name='code_documents' AND p.column_name IN (
            'project_id','repo_root','absolute_path','language','source_kind','git_commit_sha',
            'file_sha256','line_count','byte_count','content','metrics','structure','imports',
            'exports','diagnostics','metadata','indexed_at'
          ))
        )
  )
  AND NOT EXISTS (
      SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid=c.relnamespace
      WHERE n.nspname='ami' AND c.relkind='S'
        AND (has_sequence_privilege(r.rolname,c.oid,'USAGE') OR has_sequence_privilege(r.rolname,c.oid,'UPDATE'))
  )
  AND NOT EXISTS (
      SELECT 1 FROM pg_default_acl d
      CROSS JOIN LATERAL aclexplode(COALESCE(d.defaclacl,'{}'::aclitem[])) a
      WHERE (d.defaclnamespace=0 OR d.defaclnamespace='ami'::regnamespace)
        AND (a.grantee=r.oid OR (a.grantee=0 AND a.privilege_type IN ('INSERT','UPDATE','DELETE','TRUNCATE','REFERENCES','TRIGGER','USAGE')))
  )
  AND has_schema_privilege(r.rolname, 'ami', 'USAGE')
  AND has_column_privilege(r.rolname, 'ami.projects', 'updated_at', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.namespaces', 'display_name', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.namespaces', 'retrieval_mode', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.namespaces', 'updated_at', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'project_id', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'repo_root', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'absolute_path', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'language', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'source_kind', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'git_commit_sha', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'file_sha256', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'line_count', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'byte_count', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'content', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'metrics', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'structure', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'imports', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'exports', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'diagnostics', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'metadata', 'UPDATE')
  AND has_column_privilege(r.rolname, 'ami.code_documents', 'indexed_at', 'UPDATE')
  AND NOT has_database_privilege(r.rolname, :'db', 'CREATE')
  AND NOT has_schema_privilege(r.rolname, 'ami', 'CREATE')
THEN 'PASS' ELSE 'FAIL' END
FROM pg_roles r WHERE r.rolname = :'writer'
SQL
)"
[[ "$role_contract" == "PASS" ]] || {
  echo "BLOCKED: dedicated writer role attributes, memberships, ownership or CREATE privileges are not compliant" >&2
  exit 1
}

trigger_owner_contract="$(psql "$admin_dsn" -XAtq -v ON_ERROR_STOP=1 <<'SQL'
SELECT CASE WHEN role_row.rolcanlogin = false
  AND NOT role_row.rolsuper AND NOT role_row.rolcreatedb AND NOT role_row.rolcreaterole
  AND NOT role_row.rolreplication AND NOT role_row.rolbypassrls AND NOT role_row.rolinherit
  AND NOT EXISTS (
      SELECT 1 FROM pg_auth_members membership
      WHERE membership.member=role_row.oid OR membership.roleid=role_row.oid
  )
  AND NOT EXISTS (
      SELECT 1 FROM pg_shdepend ownership
      WHERE ownership.refclassid='pg_authid'::regclass
        AND ownership.refobjid=role_row.oid
        AND ownership.deptype='o'
        AND ownership.dbid=(SELECT oid FROM pg_database WHERE datname=current_database())
        AND NOT (
          ownership.classid='pg_proc'::regclass
          AND ownership.objid IN (
            to_regprocedure('ami.auto_capture_canonical_evidence()'),
            to_regprocedure('ami.auto_audit_deleted_evidence_source()')
          )
        )
  )
  AND NOT EXISTS (
      SELECT 1 FROM pg_default_acl defaults
      CROSS JOIN LATERAL aclexplode(COALESCE(defaults.defaclacl,'{}'::aclitem[])) acl
      WHERE (defaults.defaclnamespace=0 OR defaults.defaclnamespace='ami'::regnamespace)
        AND (
          acl.grantee=role_row.oid
          OR (acl.grantee=0 AND acl.privilege_type IN ('INSERT','UPDATE','DELETE','TRUNCATE','REFERENCES','TRIGGER','USAGE'))
        )
  )
  AND NOT has_database_privilege(role_row.rolname,current_database(),'CREATE')
  AND NOT has_schema_privilege(role_row.rolname,'ami','CREATE')
  AND has_schema_privilege(role_row.rolname,'ami','USAGE')
  AND NOT EXISTS (
      SELECT 1 FROM pg_proc function_row
      JOIN pg_namespace namespace_row ON namespace_row.oid=function_row.pronamespace
      CROSS JOIN LATERAL aclexplode(COALESCE(function_row.proacl,acldefault('f',function_row.proowner))) acl
      WHERE namespace_row.nspname='ami'
        AND function_row.proname IN ('auto_capture_canonical_evidence','auto_audit_deleted_evidence_source')
        AND acl.grantee=0 AND acl.privilege_type='EXECUTE'
  )
  AND (
      SELECT count(*)=2
      FROM pg_proc function_row
      JOIN pg_namespace namespace_row ON namespace_row.oid=function_row.pronamespace
      WHERE namespace_row.nspname='ami'
        AND function_row.proname IN ('auto_capture_canonical_evidence','auto_audit_deleted_evidence_source')
        AND function_row.proowner=role_row.oid
        AND function_row.prosecdef
        AND function_row.proconfig @> ARRAY['search_path=pg_catalog, ami']::text[]
  )
  AND NOT EXISTS (
      SELECT 1 FROM pg_class object_row
      JOIN pg_namespace namespace_row ON namespace_row.oid=object_row.relnamespace
      WHERE namespace_row.nspname='ami' AND object_row.relkind IN ('r','p','v','m','f')
        AND (
          has_table_privilege(role_row.rolname,object_row.oid,'UPDATE')
          OR has_table_privilege(role_row.rolname,object_row.oid,'DELETE')
          OR has_table_privilege(role_row.rolname,object_row.oid,'TRUNCATE')
          OR has_table_privilege(role_row.rolname,object_row.oid,'REFERENCES')
          OR has_table_privilege(role_row.rolname,object_row.oid,'TRIGGER')
          OR has_table_privilege(role_row.rolname,object_row.oid,'SELECT') <>
             (object_row.relname IN ('projects','namespaces','memory_items','memory_provenance','code_documents','code_symbols','task_nodes','evidence_nodes','task_evidence_edges','task_evidence_edge_events','evidence_nodes_currentness','task_evidence_edges_currentness'))
          OR has_table_privilege(role_row.rolname,object_row.oid,'INSERT') <>
             (object_row.relname IN ('evidence_nodes','task_evidence_edges','task_evidence_edge_events'))
      )
  )
  AND NOT EXISTS (
      SELECT 1 FROM information_schema.column_privileges privilege
      WHERE privilege.grantee=role_row.rolname
        AND privilege.privilege_type='UPDATE'
        AND NOT (
          (privilege.table_schema='ami' AND privilege.table_name='memory_items' AND privilege.column_name='updated_at')
          OR (privilege.table_schema='ami' AND privilege.table_name='memory_provenance' AND privilege.column_name='created_at')
          OR (privilege.table_schema='ami' AND privilege.table_name='code_documents' AND privilege.column_name='indexed_at')
          OR (privilege.table_schema='ami' AND privilege.table_name='code_symbols' AND privilege.column_name='metadata')
        )
  )
  AND (
      SELECT count(*)=4
      FROM information_schema.column_privileges privilege
      WHERE privilege.grantee=role_row.rolname
        AND privilege.privilege_type='UPDATE'
        AND privilege.table_schema='ami'
        AND (
          (privilege.table_name='memory_items' AND privilege.column_name='updated_at')
          OR (privilege.table_name='memory_provenance' AND privilege.column_name='created_at')
          OR (privilege.table_name='code_documents' AND privilege.column_name='indexed_at')
          OR (privilege.table_name='code_symbols' AND privilege.column_name='metadata')
        )
  )
  AND has_function_privilege(role_row.rolname,'ami.capture_evidence_entity(text,uuid,uuid,uuid,uuid)','EXECUTE')
  AND has_function_privilege(role_row.rolname,'ami.audit_stale_evidence_entity(text,uuid,uuid,uuid,uuid)','EXECUTE')
  AND has_function_privilege(role_row.rolname,'ami.evidence_entity_revision(text,uuid,uuid,uuid,uuid)','EXECUTE')
  AND has_function_privilege(role_row.rolname,'ami.lock_evidence_entity(text,uuid,uuid,uuid,uuid)','EXECUTE')
  AND has_function_privilege(role_row.rolname,'ami.automatic_artifact_ref_is_selective(uuid,uuid,uuid,text)','EXECUTE')
  AND has_function_privilege(role_row.rolname,'ami.insert_automatic_task_evidence_edge(uuid,uuid,text,text)','EXECUTE')
  AND NOT EXISTS (
      SELECT 1 FROM pg_class object_row
      JOIN pg_namespace namespace_row ON namespace_row.oid=object_row.relnamespace
      WHERE namespace_row.nspname='ami' AND object_row.relkind='S'
        AND (has_sequence_privilege(role_row.rolname,object_row.oid,'SELECT')
          OR has_sequence_privilege(role_row.rolname,object_row.oid,'USAGE')
          OR has_sequence_privilege(role_row.rolname,object_row.oid,'UPDATE'))
  )
THEN 'PASS' ELSE 'FAIL' END
FROM pg_roles role_row WHERE role_row.rolname='amai_evidence_trigger_owner'
SQL
)"
[[ "$trigger_owner_contract" == "PASS" ]] || {
  echo "BLOCKED: evidence-trigger owner role, exact graph ACLs, SECURITY DEFINER ownership or PUBLIC execution boundary are not compliant" >&2
  exit 1
}

if [[ "$VERIFY_MODE" == "--identity-only" ]]; then
  echo "PASS: dedicated PostgreSQL writer identity, writer ACLs and evidence-trigger owner contract are restored (no live maintenance PID required)"
  exit 0
fi

writer_app="amai-indexer-writer:$maintenance_pid"
for _attempt in $(seq 1 90); do
  sessions="$(psql "$admin_dsn" -XAtq -v ON_ERROR_STOP=1 -v writer="$AMI_INDEXER_DB_USER" -v app="$writer_app" -v db="$AMI_PG_DB" <<'SQL'
SELECT count(*) FROM pg_stat_activity
WHERE usename = :'writer'
  AND application_name = :'app'
  AND datname = :'db'
  AND state IN ('active', 'idle', 'idle in transaction')
SQL
)"
  if [[ "$sessions" =~ ^[0-9]+$ && "$sessions" -gt 0 ]]; then
    echo "PASS: live maintenance PID $maintenance_pid opened a PostgreSQL session as the dedicated least-privilege writer"
    exit 0
  fi
  sleep 1
done

echo "BLOCKED: no live pg_stat_activity session was observed for the maintenance PID's dedicated writer connection" >&2
exit 1
