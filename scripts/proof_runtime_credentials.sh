#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/bin"
ln -s /usr/bin/python3 "$TMP/bin/python3"

mkdir -p "$TMP/repo/scripts" "$TMP/repo/src" "$TMP/home"
cp "$ROOT/.env.example" "$TMP/repo/.env.example"
cp "$ROOT/src/config.rs" "$ROOT/src/qdrant.rs" "$TMP/repo/src/"
cp "$ROOT/scripts/ensure_runtime_credentials.sh" "$TMP/repo/scripts/"
chmod 600 "$TMP/repo/.env.example"
(
  cd "$TMP/repo"
  PATH="$TMP/bin:$PATH" HOME="$TMP/home" bash scripts/ensure_runtime_credentials.sh
)

/usr/bin/python3 - "$TMP/repo/.env" <<'PY'
from pathlib import Path
from urllib.parse import urlsplit
import re, sys
p=Path(sys.argv[1])
assert p.stat().st_mode & 0o777 == 0o600
env={}
for line in p.read_text().splitlines():
    if line and not line.startswith("#") and "=" in line:
        k,v=line.split("=",1); env[k]=v
for key in ("AMI_INDEXER_DB_PASSWORD","AMI_QDRANT_API_KEY"):
    assert re.fullmatch(r"[0-9a-f]{64}", env[key]), key
assert env["AMI_REQUIRE_INDEXER_POSTGRES_DSN"] == "1"
assert env["AMI_REQUIRE_QDRANT_API_KEY"] == "1"
dsn=urlsplit(env["AMI_INDEXER_POSTGRES_DSN"])
assert dsn.username == env["AMI_INDEXER_DB_USER"] == "ami_indexer"
assert dsn.password == env["AMI_INDEXER_DB_PASSWORD"]
assert dsn.path.lstrip("/") == env["AMI_PG_DB"]
print("PASS: fresh bootstrap provisions 256-bit PostgreSQL and Qdrant secrets, strict flags, matching DSN and mode 0600")
PY

before="$(sha256sum "$TMP/repo/.env" | awk '{print $1}')"
(
  cd "$TMP/repo"
  PATH="$TMP/bin:$PATH" HOME="$TMP/home" bash scripts/ensure_runtime_credentials.sh
)
after="$(sha256sum "$TMP/repo/.env" | awk '{print $1}')"
[[ "$before" == "$after" ]] || {
  echo "FAIL: credential provisioning is not idempotent" >&2
  exit 1
}
echo "PASS: repeated provisioning preserves existing credentials byte-for-byte"

mkdir -p "$TMP/legacy-home/.local/share/amai/current" "$TMP/legacy-repo/scripts" "$TMP/legacy-repo/src"
cp "$ROOT/.env.example" "$TMP/legacy-repo/.env.example"
cp "$ROOT/src/config.rs" "$ROOT/src/qdrant.rs" "$TMP/legacy-repo/src/"
cp "$ROOT/scripts/ensure_runtime_credentials.sh" "$TMP/legacy-repo/scripts/"
printf 'legacy binary with no verified Qdrant API-key release provenance\nAMI_QDRANT_API_KEY marker only\n' > "$TMP/legacy-home/.local/share/amai/current/amai"
chmod 700 "$TMP/legacy-home/.local/share/amai/current/amai"
(
  cd "$TMP/legacy-repo"
  PATH="$TMP/bin:$PATH" HOME="$TMP/legacy-home" bash scripts/ensure_runtime_credentials.sh >/dev/null
)
grep -Fxq 'AMI_REQUIRE_QDRANT_API_KEY=0' "$TMP/legacy-repo/.env"
echo "PASS: legacy current binary defers strict Qdrant auth instead of stranding itself"

(
  cd "$TMP/legacy-repo"
  PATH="$TMP/bin:$PATH" HOME="$TMP/legacy-home" AMAI_QDRANT_AUTH_CUTOVER=1 bash scripts/ensure_runtime_credentials.sh >/dev/null
)
grep -Fxq 'AMI_REQUIRE_QDRANT_API_KEY=1' "$TMP/legacy-repo/.env"
echo "PASS: guarded release cutover can explicitly enable strict Qdrant auth"

mkdir -p "$TMP/verified-home/.local/share/amai/releases/r1" "$TMP/verified-repo/scripts" "$TMP/verified-repo/src" "$TMP/proofs/qdrant"
cp "$ROOT/.env.example" "$TMP/verified-repo/.env.example"
cp "$ROOT/src/config.rs" "$ROOT/src/qdrant.rs" "$TMP/verified-repo/src/"
cp "$ROOT/scripts/ensure_runtime_credentials.sh" "$TMP/verified-repo/scripts/"
printf 'verified AMI_QDRANT_API_KEY runtime marker\n' > "$TMP/verified-home/.local/share/amai/releases/r1/amai"
chmod 700 "$TMP/verified-home/.local/share/amai/releases/r1/amai"
binary_sha="$(sha256sum "$TMP/verified-home/.local/share/amai/releases/r1/amai" | awk '{print $1}')"
source_sha="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
printf 'status=PASS\ngit_head=test\nsource_sha256=%s\n' "$source_sha" > "$TMP/proofs/qdrant/manifest.txt"
printf 'binary_sha256=%s\ngit_head=test\nqdrant_api_key_proof_artifact=%s\nqdrant_api_key_proof_source_sha256=%s\nqdrant_api_key_proof_git_head=test\n' "$binary_sha" "$TMP/proofs/qdrant" "$source_sha" > "$TMP/verified-home/.local/share/amai/releases/r1/VERSION"
ln -s "$TMP/verified-home/.local/share/amai/releases/r1" "$TMP/verified-home/.local/share/amai/current"
(
  cd "$TMP/verified-repo"
  PATH="$TMP/bin:$PATH" HOME="$TMP/verified-home" bash scripts/ensure_runtime_credentials.sh >/dev/null
)
grep -Fxq 'AMI_REQUIRE_QDRANT_API_KEY=1' "$TMP/verified-repo/.env"
echo "PASS: a current binary enables strict auth only with matching release SHA and PASS API-key proof provenance"

mkdir -p "$TMP/preserve-repo/scripts" "$TMP/preserve-repo/src" "$TMP/preserve-home"
cp "$ROOT/.env.example" "$TMP/preserve-repo/.env.example"
cp "$ROOT/src/config.rs" "$ROOT/src/qdrant.rs" "$TMP/preserve-repo/src/"
cp "$ROOT/scripts/ensure_runtime_credentials.sh" "$TMP/preserve-repo/scripts/"
/usr/bin/python3 - "$TMP/preserve-repo/.env.example" "$TMP/preserve-repo/.env" <<'PY'
from pathlib import Path
import sys
values={
    "AMI_INDEXER_DB_USER":"ami_indexer",
    "AMI_INDEXER_DB_PASSWORD":"legacy-writer-password-21",
    "AMI_INDEXER_POSTGRES_DSN":"postgresql://ami_indexer:legacy-writer-password-21@127.0.0.1:55432/agent_memory_index",
    "AMI_PG_DB":"agent_memory_index",
    "AMI_QDRANT_API_KEY":"b"*64,
}
lines=Path(sys.argv[1]).read_text().splitlines()
out=[]
seen=set()
for line in lines:
    if line and not line.startswith("#") and "=" in line:
        key=line.split("=",1)[0]
        if key in values:
            out.append(f"{key}={values[key]}")
            seen.add(key)
            continue
    out.append(line)
for key,value in values.items():
    if key not in seen:
        out.append(f"{key}={value}")
p=Path(sys.argv[2]); p.write_text("\n".join(out)+"\n"); p.chmod(0o600)
PY
(
  cd "$TMP/preserve-repo"
  PATH="$TMP/bin:$PATH" HOME="$TMP/preserve-home" bash scripts/ensure_runtime_credentials.sh >/dev/null
)
/usr/bin/python3 - "$TMP/preserve-repo/.env" <<'PY'
from pathlib import Path
from urllib.parse import urlsplit
import sys
v={}
for line in Path(sys.argv[1]).read_text().splitlines():
    if line and not line.startswith("#") and "=" in line:
        k,x=line.split("=",1); v[k]=x
assert v["AMI_INDEXER_DB_PASSWORD"] == "legacy-writer-password-21"
assert urlsplit(v["AMI_INDEXER_POSTGRES_DSN"]).password == "legacy-writer-password-21"
assert v["AMI_QDRANT_API_KEY"] == "b"*64
print("PASS: existing non-placeholder PostgreSQL password and Qdrant key are preserved")
PY

mkdir -p "$TMP/short-key-repo/scripts" "$TMP/short-key-home"
cp "$ROOT/.env.example" "$TMP/short-key-repo/.env.example"
cp "$ROOT/scripts/ensure_runtime_credentials.sh" "$TMP/short-key-repo/scripts/"
/usr/bin/python3 - "$TMP/short-key-repo/.env.example" "$TMP/short-key-repo/.env" <<'PY'
from pathlib import Path
import sys
values={"AMI_INDEXER_DB_PASSWORD":"legacy-writer-password-21", "AMI_INDEXER_POSTGRES_DSN":"postgresql://ami_indexer:legacy-writer-password-21@127.0.0.1:55432/agent_memory_index", "AMI_QDRANT_API_KEY":"short-qdrant-key"}
lines=Path(sys.argv[1]).read_text().splitlines(); out=[]; seen=set()
for line in lines:
    if line and not line.startswith("#") and "=" in line:
        key=line.split("=",1)[0]
        if key in values: out.append(f"{key}={values[key]}"); seen.add(key); continue
    out.append(line)
for key,value in values.items():
    if key not in seen: out.append(f"{key}={value}")
p=Path(sys.argv[2]); p.write_text("\n".join(out)+"\n"); p.chmod(0o600)
PY
before_short="$(sha256sum "$TMP/short-key-repo/.env" | awk '{print $1}')"
if (cd "$TMP/short-key-repo" && PATH="$TMP/bin:$PATH" HOME="$TMP/short-key-home" bash scripts/ensure_runtime_credentials.sh >/dev/null 2>&1); then
  echo "FAIL: short non-placeholder Qdrant key was silently rotated" >&2
  exit 1
fi
after_short="$(sha256sum "$TMP/short-key-repo/.env" | awk '{print $1}')"
[[ "$before_short" == "$after_short" ]] || { echo "FAIL: failed short-key validation mutated .env" >&2; exit 1; }
echo "PASS: short existing Qdrant key fails closed without mutating .env"

mkdir -p "$TMP/unsafe/scripts" "$TMP/unsafe-home"
cp "$ROOT/scripts/ensure_runtime_credentials.sh" "$TMP/unsafe/scripts/"
ln -s "$TMP/repo/.env" "$TMP/unsafe/.env"
cp "$ROOT/.env.example" "$TMP/unsafe/.env.example"
if (cd "$TMP/unsafe" && PATH="$TMP/bin:$PATH" HOME="$TMP/unsafe-home" bash scripts/ensure_runtime_credentials.sh >/dev/null 2>&1); then
  echo "FAIL: symlinked .env was accepted" >&2
  exit 1
fi
echo "PASS: symlinked .env is rejected"
