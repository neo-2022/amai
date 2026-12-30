#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ENV_FILE="$ROOT/.env"
EXAMPLE="$ROOT/.env.example"

if [[ -L "$ENV_FILE" ]]; then
  echo "BLOCKED: .env must not be a symlink" >&2
  exit 1
fi
if [[ ! -e "$ENV_FILE" ]]; then
  [[ -f "$EXAMPLE" ]] || { echo "BLOCKED: .env.example is missing" >&2; exit 1; }
  install -m 600 "$EXAMPLE" "$ENV_FILE"
fi
[[ -f "$ENV_FILE" ]] || { echo "BLOCKED: .env is not a regular file" >&2; exit 1; }
[[ "$(stat -c '%u' "$ENV_FILE")" == "$(id -u)" ]] || {
  echo "BLOCKED: .env is not owned by the current service user" >&2
  exit 1
}
chmod 600 "$ENV_FILE"

qdrant_strict=1
current_binary="$HOME/.local/share/amai/current/amai"
if [[ ! -x "$current_binary" ]]; then
  if ! grep -Fq 'AMI_QDRANT_API_KEY' "$ROOT/src/config.rs" || ! grep -Fq '.api_key(api_key)' "$ROOT/src/qdrant.rs"; then
    qdrant_strict=0
  fi
fi
if [[ -x "$current_binary" ]]; then
  qdrant_strict=0
  active_binary="$(readlink -f "$current_binary" 2>/dev/null || true)"
  version_file="$(dirname "$active_binary")/VERSION"
  if [[ -n "$active_binary" && -f "$version_file" ]] && grep -a -Fq 'AMI_QDRANT_API_KEY' "$active_binary"; then
    binary_sha="$(sha256sum "$active_binary" | awk '{print $1}')"
    recorded_binary_sha="$(sed -n 's/^binary_sha256=//p' "$version_file" | head -1)"
    api_proof="$(sed -n 's/^qdrant_api_key_proof_artifact=//p' "$version_file" | head -1)"
    api_proof_sha="$(sed -n 's/^qdrant_api_key_proof_source_sha256=//p' "$version_file" | head -1)"
    release_git_head="$(sed -n 's/^git_head=//p' "$version_file" | head -1)"
    proof_git_head="$(sed -n 's/^qdrant_api_key_proof_git_head=//p' "$version_file" | head -1)"
    manifest="$api_proof/manifest.txt"
    manifest_status="$(sed -n 's/^status=//p' "$manifest" 2>/dev/null | head -1)"
    manifest_sha="$(sed -n 's/^source_sha256=//p' "$manifest" 2>/dev/null | head -1)"
    if [[ "$recorded_binary_sha" == "$binary_sha" && "$manifest_status" == "PASS" && "$api_proof_sha" =~ ^[a-f0-9]{64}$ && "$manifest_sha" == "$api_proof_sha" && -n "$release_git_head" && "$proof_git_head" == "$release_git_head" ]]; then
      qdrant_strict=1
    fi
  fi
fi
if [[ "${AMAI_QDRANT_AUTH_CUTOVER:-0}" == "1" ]]; then
  qdrant_strict=1
fi
export AMAI_QDRANT_STRICT_TARGET="$qdrant_strict"

python3 - "$ENV_FILE" <<'PY'
from pathlib import Path
from urllib.parse import quote, urlsplit, urlunsplit
import os
import secrets
import stat
import tempfile

path = Path(__import__("sys").argv[1])
st = path.lstat()
if not stat.S_ISREG(st.st_mode) or st.st_uid != os.getuid():
    raise SystemExit("BLOCKED: .env must be an owned regular file")
lines = path.read_text().splitlines()
values = {}
positions = {}
for i, line in enumerate(lines):
    if not line or line.lstrip().startswith("#") or "=" not in line:
        continue
    key, value = line.split("=", 1)
    if key in positions:
        raise SystemExit(f"BLOCKED: duplicate .env key {key}")
    positions[key] = i
    values[key] = value

def get(key, default=""):
    return values.get(key, default)

def set_value(key, value):
    if key in positions:
        lines[positions[key]] = f"{key}={value}"
    else:
        positions[key] = len(lines)
        lines.append(f"{key}={value}")
    values[key] = value

def valid_secret(value):
    return len(value) >= 64 and all(c in "0123456789abcdefABCDEF" for c in value)

def secret_for(key):
    old = get(key).strip()
    if valid_secret(old):
        return old, False
    placeholder = (
        not old
        or old.lower().startswith(("replace-with-", "change-me", "changeme", "your-", "example-"))
        or "_change_me" in old.lower()
        or "_change_this" in old.lower()
    )
    if not placeholder:
        if key == "AMI_QDRANT_API_KEY" and len(old.encode("utf-8")) < 32:
            raise SystemExit(
                "BLOCKED: existing non-placeholder Qdrant API key is shorter than 32 bytes; "
                "perform an explicit coordinated Qdrant key rotation"
            )
        # Preserve existing production credentials. A database password change must
        # update PostgreSQL and the runtime DSN together, with a reversible rollout.
        return old, False
    return secrets.token_hex(32), True

writer_user = get("AMI_INDEXER_DB_USER", "ami_indexer").strip() or "ami_indexer"
database = get("AMI_PG_DB", "agent_memory_index").strip() or "agent_memory_index"
set_value("AMI_INDEXER_DB_USER", writer_user)
set_value("AMI_REQUIRE_INDEXER_POSTGRES_DSN", "1")

writer_password, writer_rotated = secret_for("AMI_INDEXER_DB_PASSWORD")
set_value("AMI_INDEXER_DB_PASSWORD", writer_password)

dsn = get("AMI_INDEXER_POSTGRES_DSN")
try:
    parsed = urlsplit(dsn)
    if parsed.scheme not in ("postgres", "postgresql") or not parsed.hostname:
        raise ValueError("invalid DSN")
    host = parsed.hostname
    port = parsed.port
    netloc = f"{quote(writer_user, safe='')}:{quote(writer_password, safe='')}@"
    if ":" in host and not host.startswith("["):
        netloc += f"[{host}]"
    else:
        netloc += host
    if port is not None:
        netloc += f":{port}"
    new_dsn = urlunsplit((parsed.scheme, netloc, "/" + quote(database, safe=""), parsed.query, parsed.fragment))
except (ValueError, TypeError):
    host = get("AMI_PG_HOST", "127.0.0.1").strip() or "127.0.0.1"
    port = get("AMI_PG_PORT", "55432").strip() or "55432"
    if ":" in host and not host.startswith("["):
        host = f"[{host}]"
    new_dsn = f"postgresql://{quote(writer_user, safe='')}:{quote(writer_password, safe='')}@{host}:{port}/{quote(database, safe='')}"
set_value("AMI_INDEXER_POSTGRES_DSN", new_dsn)

qdrant_key, qdrant_generated = secret_for("AMI_QDRANT_API_KEY")
set_value("AMI_QDRANT_API_KEY", qdrant_key)
set_value("AMI_REQUIRE_QDRANT_API_KEY", os.environ.get("AMAI_QDRANT_STRICT_TARGET", "0"))

payload = ("\n".join(lines) + "\n").encode()
fd, temp_name = tempfile.mkstemp(prefix=".env.amai-", dir=path.parent)
try:
    os.fchmod(fd, 0o600)
    with os.fdopen(fd, "wb") as handle:
        handle.write(payload)
        handle.flush()
        os.fsync(handle.fileno())
    os.replace(temp_name, path)
    dir_fd = os.open(path.parent, os.O_RDONLY | getattr(os, "O_DIRECTORY", 0))
    try:
        os.fsync(dir_fd)
    finally:
        os.close(dir_fd)
finally:
    try:
        os.unlink(temp_name)
    except FileNotFoundError:
        pass
os.chmod(path, 0o600)
print("PASS: protected Amai runtime credentials are materialized")
print(f"PostgreSQL writer password: {'generated' if writer_rotated else 'preserved'}")
print(f"Qdrant API key: {'generated' if qdrant_generated else 'preserved'}")
print("PostgreSQL strict writer mode: enabled")
print(f"Qdrant strict API-key mode: {'enabled' if values['AMI_REQUIRE_QDRANT_API_KEY'] == '1' else 'deferred until an auth-capable release is active'}")
PY
