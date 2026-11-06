#!/usr/bin/env python3
"""Fail-closed canonical runner for explicitly registered Amai tests/proofs.

This runner is deliberately unusable until a private disposable-target profile and
an explicitly approved entrypoint are installed. It never sources .env as shell code.
"""
from __future__ import annotations

import argparse
import base64
import datetime as dt
import fcntl
import hashlib
import hmac
import ipaddress
import json
import os
import pwd
import re
import selectors
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time
import tomllib
import urllib.error
import urllib.parse
import urllib.request
import uuid
from pathlib import Path
from typing import Any

USER_HOME = Path(pwd.getpwuid(os.getuid()).pw_dir).resolve(strict=True)
SCHEMA_VERSION = 1
ACK_TEXT = "I_CONFIRM_DISPOSABLE_LOCAL_TEST_TARGETS"
MAX_CONFIG_BYTES = 1_048_576
MAX_APPROVAL_BYTES = 65_536
MAX_PROOF_RESULT_BYTES = 4 * 1_048_576
MAX_CHILD_OUTPUT_BYTES = 16 * 1_048_576
MAX_CONTROL_FRAME_BYTES = 8_000_000
MAX_SOURCE_TREE_ENTRIES = 100_000
MAX_SOURCE_TREE_BYTES = 4 * 1_073_741_824
MAX_SOURCE_FILE_BYTES = 1 * 1_073_741_824
MAX_PREFLIGHT_SCAN_SECONDS = 5.0
MAX_CGROUP_PROCS_READ_BYTES = 64 * 1024
IO_CHUNK_BYTES = 1_048_576
LOCK_PATH = Path("/tmp/amai-test-isolated.lock")
WORKBENCH_ROOT = USER_HOME / "amai-workbench"
BUILD_LOCK_PATH = WORKBENCH_ROOT / "locks" / "build.flock"
PROFILE_ROOT = USER_HOME / ".config" / "amai" / "proof-runner" / "profiles"
BWRAP_PATH = Path("/usr/bin/bwrap")
CGROUP_V2_ROOT = Path("/sys/fs/cgroup")
APPROVAL_TRUST_ROOT = Path("/etc/amai/proof-runner/trusted-keys")
RESULT_ROOT = USER_HOME / ".local" / "state" / "amai" / "proof-runner" / "runs"
SCRATCH_ROOT = RESULT_ROOT.parent / "scratch"
RECOVERY_MARKER = SCRATCH_ROOT / ".containment-recovery-required.json"
MANIFEST_REL = Path("config/proof_runner_manifest.toml")
DSN_KEYS = ("AMI_POSTGRES_DSN", "AMI_APP_POSTGRES_DSN")
QDRANT_KEYS = (
    "AMI_QDRANT_URL",
    "AMI_QDRANT_HTTP_URL",
    "AMI_QDRANT_COLLECTION_CODE",
    "AMI_QDRANT_ALIAS_CODE",
    "AMI_QDRANT_COLLECTION_MEMORY",
    "AMI_QDRANT_ALIAS_MEMORY",
)
CORE_ENV_KEYS = (
    "AMI_STACK_NAME",
    "AMI_PG_DB",
    "AMI_APP_DB_USER",
    "AMI_APP_DB_PASSWORD",
    "AMI_POSTGRES_DSN",
    "AMI_APP_POSTGRES_DSN",
    "AMI_QDRANT_URL",
    "AMI_QDRANT_HTTP_URL",
    "AMI_QDRANT_COLLECTION_CODE",
    "AMI_QDRANT_ALIAS_CODE",
    "AMI_QDRANT_COLLECTION_MEMORY",
    "AMI_QDRANT_ALIAS_MEMORY",
    "AMI_QDRANT_CODE_DIM",
    "AMI_QDRANT_MEMORY_DIM",
    "AMI_QDRANT_DISTANCE",
    "AMI_S3_ENDPOINT",
    "AMI_S3_REGION",
    "AMI_S3_BUCKET_ARTIFACTS",
    "AMI_S3_BUCKET_TRANSCRIPTS",
    "AMI_S3_BUCKET_CONTEXT",
    "AMI_NATS_URL",
    "AMI_NATS_HTTP_URL",
    "AMI_CODE_EMBED_MODEL",
    "AMI_MEMORY_EMBED_MODEL",
    "AMI_CHUNK_MAX_BYTES",
    "AMI_FALLBACK_CHUNK_LINES",
    "AMI_FALLBACK_CHUNK_OVERLAP_LINES",
    "AMI_EDGE_CACHE_PATH",
    "AMI_DEFAULT_RETRIEVAL_MODE",
    "AMI_LOCAL_FAST_CACHE_TTL_MS",
)
CONTROLLED_ENV_KEYS = {
    "AMI_STACK_NAME", "AMI_PG_DB", "AMI_APP_DB_USER", "AMI_APP_DB_PASSWORD",
    "AMI_POSTGRES_DSN", "AMI_APP_POSTGRES_DSN", "AMI_QDRANT_URL", "AMI_QDRANT_HTTP_URL",
    "AMI_QDRANT_COLLECTION_CODE", "AMI_QDRANT_ALIAS_CODE", "AMI_QDRANT_COLLECTION_MEMORY",
    "AMI_QDRANT_ALIAS_MEMORY", "AMI_S3_ENDPOINT", "AMI_S3_REGION", "AMI_S3_BUCKET_ARTIFACTS",
    "AMI_S3_BUCKET_TRANSCRIPTS", "AMI_S3_BUCKET_CONTEXT", "AMI_NATS_URL", "AMI_NATS_HTTP_URL",
    "AMI_EDGE_CACHE_PATH",
}
BASE_REQUIRED_ENV_KEYS = tuple(key for key in CORE_ENV_KEYS if key not in CONTROLLED_ENV_KEYS)
SOURCE_REFERENCE_KEYS = (
    *QDRANT_KEYS,
    "AMI_S3_ENDPOINT", "AMI_S3_ACCESS_KEY", "AMI_S3_SECRET_KEY",
    "AMI_S3_BUCKET_ARTIFACTS", "AMI_S3_BUCKET_TRANSCRIPTS", "AMI_S3_BUCKET_CONTEXT",
    "AMI_NATS_URL", "AMI_NATS_HTTP_URL",
)
SAFE_EXTRA_ENV_KEYS = {"RUST_LOG"}
FORBIDDEN_ENV_KEYS = {
    "AMAI_TEST_ISOLATED_LOCK_HELD",
    "AMAI_PROOF_RUNNER_LOCK_FD",
    "AMAI_PROOF_RUNNER_BUILD_LOCK_FD",
    "AMAI_ISOLATED_PROOF",
    "PGSERVICE",
    "PGSERVICEFILE",
    "PGOPTIONS",
    "PGHOSTADDR",
}
EXCLUDED_DIRS = {
    ".git",
    "__pycache__",
}
EXCLUDED_ROOT_DIRS = {
    ".amai",
    ".codex",
    ".hermes",
    ".vscode",
    ".openclaw",
    ".cache",
    "target",
    "graphify-out",
    "node_modules",
    "home",
    "cargo-home",
    "output",
    "tmp",
    "state",
}
EXCLUDED_LOCAL_CONFIG_FILES = {
    ".env",
    ".env.local",
    ".mcp.json",
    "proof_runner_profile.local.toml",
}
EXCLUDED_ROOT_RUNTIME_FILES = {"child-output.log", "proof-result.json"}
SAFE_DSN_QUERY_KEYS = {"sslmode", "connect_timeout", "application_name"}
PG_QUERY_ENV = {
    "sslmode": "PGSSLMODE",
    "connect_timeout": "PGCONNECT_TIMEOUT",
    "application_name": "PGAPPNAME",
    "target_session_attrs": "PGTARGETSESSIONATTRS",
    "gssencmode": "PGGSSENCMODE",
    "channel_binding": "PGCHANNELBINDING",
}


class RunnerBlocked(Exception):
    """A required safety precondition is missing or ambiguous."""


class ChildOutputLimitExceeded(Exception):
    """The registered child exceeded its output limit while it was running."""


class ChildProcessGroupLeak(Exception):
    """A child left processes running after its main process exited."""


class SandboxContainmentFailure(Exception):
    """The host-side sandbox process group could not be proven empty."""


class ChildCommandFailure(Exception):
    """The already-contained registered command exited unsuccessfully."""


def utc_now() -> str:
    return dt.datetime.now(dt.timezone.utc).isoformat(timespec="seconds")


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RunnerBlocked(message)


def raise_walk_error(error: OSError) -> None:
    """os.walk normally suppresses filesystem traversal errors unless onerror is supplied."""
    raise RunnerBlocked(f"directory inventory failed closed: {error.__class__.__name__}") from None


def is_safe_name(value: str) -> bool:
    return bool(re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.-]{0,79}", value))


def private_regular_file(path: Path, description: str) -> os.stat_result:
    require(not path.is_symlink(), f"{description} must not be a symlink")
    try:
        info = path.stat(follow_symlinks=False)
    except OSError as exc:
        raise RunnerBlocked(f"{description} is unavailable: {exc.__class__.__name__}") from None
    require(stat.S_ISREG(info.st_mode), f"{description} must be a regular file")
    require(info.st_uid == os.getuid(), f"{description} must be owned by the current user")
    require((stat.S_IMODE(info.st_mode) & 0o077) == 0, f"{description} permissions must be 0600 or stricter")
    return info


def read_regular_file_no_follow(
    path: Path,
    description: str,
    max_bytes: int,
    require_current_owner: bool = False,
    require_private_mode: bool = False,
) -> tuple[bytes, os.stat_result]:
    """Read a bounded regular file from one O_NOFOLLOW descriptor and detect replacement."""
    flags = os.O_RDONLY
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    fd = -1
    try:
        fd = os.open(path, flags)
        before = os.fstat(fd)
        require(stat.S_ISREG(before.st_mode), f"{description} must be a regular file")
        require(before.st_size <= max_bytes, f"{description} exceeds the maximum permitted size")
        if require_current_owner:
            require(before.st_uid == os.getuid(), f"{description} must be owned by the current user")
        if require_private_mode:
            require((stat.S_IMODE(before.st_mode) & 0o077) == 0, f"{description} permissions must be 0600 or stricter")
        chunks: list[bytes] = []
        remaining = max_bytes + 1
        while remaining > 0:
            chunk = os.read(fd, min(65536, remaining))
            if not chunk:
                break
            chunks.append(chunk)
            remaining -= len(chunk)
        raw = b"".join(chunks)
        require(len(raw) <= max_bytes, f"{description} exceeds the maximum permitted size")
        after = os.fstat(fd)
        path_info = path.stat(follow_symlinks=False)
        require(
            stat.S_ISREG(path_info.st_mode)
            and (before.st_dev, before.st_ino) == (after.st_dev, after.st_ino) == (path_info.st_dev, path_info.st_ino)
            and before.st_size == after.st_size == len(raw)
            and before.st_mtime_ns == after.st_mtime_ns
            and before.st_ctime_ns == after.st_ctime_ns,
            f"{description} changed while it was being read",
        )
        return raw, after
    except RunnerBlocked:
        raise
    except OSError as exc:
        raise RunnerBlocked(f"{description} is unavailable or unsafe: {exc.__class__.__name__}") from None
    finally:
        if fd >= 0:
            os.close(fd)


def ensure_private_directory(path: Path, description: str) -> None:
    require(path.is_absolute(), f"{description} path must be absolute")
    parts = path.parts
    require(bool(parts), f"{description} path is invalid")
    current = Path(parts[0])
    for part in parts[1:]:
        current = current / part
        if current.is_symlink():
            raise RunnerBlocked(f"{description} contains a symlink component: {current.name}")
        if not current.exists():
            try:
                current.mkdir(mode=0o700)
                os.chmod(current, 0o700)
                # Persist both the new directory entry in its parent and the
                # directory's final private mode. This matters for the recovery
                # marker's parent path on the very first run after installation.
                directory_flags = os.O_RDONLY | getattr(os, "O_DIRECTORY", 0) | getattr(os, "O_NOFOLLOW", 0)
                parent_fd = os.open(current.parent, directory_flags)
                try:
                    current_fd = os.open(current, directory_flags)
                    try:
                        os.fsync(current_fd)
                    finally:
                        os.close(current_fd)
                    os.fsync(parent_fd)
                finally:
                    os.close(parent_fd)
            except FileExistsError:
                pass
        try:
            info = current.stat(follow_symlinks=False)
        except OSError as exc:
            raise RunnerBlocked(f"{description} path component is unavailable: {exc.__class__.__name__}") from None
        require(stat.S_ISDIR(info.st_mode), f"{description} path component must be a directory")
        require((stat.S_IMODE(info.st_mode) & 0o022) == 0, f"{description} path component must not be group/world writable")
        try:
            under_user_home = current.is_relative_to(USER_HOME)
        except AttributeError:
            under_user_home = str(current).startswith(str(USER_HOME) + os.sep) or current == USER_HOME
        if under_user_home:
            require(info.st_uid == os.getuid(), f"{description} path under user home must be owned by the current user")
    final_info = path.stat(follow_symlinks=False)
    require(final_info.st_uid == os.getuid(), f"{description} must be owned by the current user")
    require(stat.S_IMODE(final_info.st_mode) == 0o700, f"{description} must have owner-only directory mode 0700")


def verify_no_symlink_components(path: Path, base: Path) -> None:
    resolved_base = base.resolve(strict=True)
    current = path
    while current != current.parent:
        if current.exists() or current.is_symlink():
            require(not current.is_symlink(), f"path component must not be a symlink: {current.name}")
        if current == resolved_base:
            return
        current = current.parent
    raise RunnerBlocked("path is not inside the required base directory")


def profile_path(name: str) -> Path:
    require(is_safe_name(name), "invalid profile name")
    return PROFILE_ROOT / f"{name}.toml"


def load_toml_private(path: Path, description: str, base: Path | None = None) -> tuple[dict[str, Any], str]:
    if base is not None:
        ensure_private_directory(base, f"{description} directory")
        verify_no_symlink_components(path, base)
    raw, _ = read_regular_file_no_follow(
        path, description, MAX_CONFIG_BYTES, require_current_owner=True, require_private_mode=True
    )
    try:
        result = tomllib.loads(raw.decode("utf-8"))
    except (UnicodeError, tomllib.TOMLDecodeError) as exc:
        raise RunnerBlocked(f"{description} cannot be parsed: {exc.__class__.__name__}") from None
    require(isinstance(result, dict), f"{description} must contain a TOML table")
    return result, hashlib.sha256(raw).hexdigest()


def load_repository_manifest(root: Path) -> tuple[dict[str, Any], str, bytes]:
    root = root.resolve(strict=True)
    config_dir = root / "config"
    path = root / MANIFEST_REL
    require(not config_dir.is_symlink(), "proof runner config directory must not be a symlink")
    require(config_dir.resolve(strict=True).parent == root, "proof runner config directory escaped repository root")
    verify_no_symlink_components(path, config_dir)
    require(not path.is_symlink(), "proof runner manifest must not be a symlink")
    raw, _ = read_regular_file_no_follow(path, "proof runner manifest", MAX_CONFIG_BYTES)
    try:
        result = tomllib.loads(raw.decode("utf-8"))
    except (UnicodeError, tomllib.TOMLDecodeError) as exc:
        raise RunnerBlocked(f"proof runner manifest is unavailable or invalid: {exc.__class__.__name__}") from None
    require(isinstance(result, dict), "proof runner manifest must contain a TOML table")
    return result, hashlib.sha256(raw).hexdigest(), raw


def parse_literal_env_file(path: Path) -> tuple[dict[str, str], str]:
    raw_bytes, _ = read_regular_file_no_follow(
        path, ".env", MAX_CONFIG_BYTES, require_current_owner=True, require_private_mode=True
    )
    parsed: dict[str, str] = {}
    try:
        lines = raw_bytes.decode("utf-8").splitlines()
    except UnicodeError as exc:
        raise RunnerBlocked(f".env cannot be read: {exc.__class__.__name__}") from None
    for number, line in enumerate(lines, start=1):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        require(not stripped.startswith("export "), f".env line {number} is not a literal assignment")
        require("=" in line, f".env line {number} is not a literal assignment")
        key, value_raw = line.split("=", 1)
        key = key.strip()
        require(bool(re.fullmatch(r"[A-Z_][A-Z0-9_]*", key)), f".env line {number} has an invalid key")
        require(key not in FORBIDDEN_ENV_KEYS, f".env must not configure runner-control variable: {key}")
        require(key not in parsed, f".env contains a duplicate key: {key}")
        value = value_raw.strip()
        require(not any(char in value for char in "'\""), f".env line {number} uses quotes; runner v1 accepts literal unquoted assignments only")
        require("\x00" not in value and "\n" not in value and "\r" not in value, f".env line {number} contains a control character")
        parsed[key] = value
    return parsed, hashlib.sha256(raw_bytes).hexdigest()


def parse_http_endpoint(value: str, description: str, require_loopback: bool = True) -> tuple[str, int, str]:
    try:
        parsed = urllib.parse.urlsplit(value)
        require(parsed.scheme in {"http", "https"}, f"{description} must use http or https")
        require(parsed.hostname is not None and parsed.port is not None, f"{description} must have an explicit IP host and port")
        require(parsed.username is None and parsed.password is None, f"{description} must not embed credentials")
        require(not parsed.query and not parsed.fragment, f"{description} must not have a query or fragment")
        require(parsed.path in {"", "/"}, f"{description} must be an endpoint URL, not a resource path")
        address = ipaddress.ip_address(parsed.hostname)
        require(isinstance(address, ipaddress.IPv4Address), f"{description} must use an explicit IPv4 loopback address in runner v1")
    except (ValueError, urllib.parse.Error) as exc:
        if isinstance(exc, RunnerBlocked):
            raise
        raise RunnerBlocked(f"{description} is malformed or is not an IP-literal endpoint") from None
    if require_loopback:
        require(address.is_loopback, f"{description} must resolve to an explicitly allowlisted loopback address")
    return parsed.scheme, parsed.port, str(address)


def parse_postgres_dsn(value: str, description: str) -> dict[str, Any]:
    try:
        parsed = urllib.parse.urlsplit(value)
        require(parsed.scheme in {"postgres", "postgresql"}, f"{description} must be a PostgreSQL URL DSN")
        require(parsed.hostname is not None and parsed.port is not None, f"{description} must specify an explicit host and port")
        require(parsed.username is not None and parsed.password is not None, f"{description} must include username and password")
        require(not parsed.fragment, f"{description} must not have a fragment")
        host = ipaddress.ip_address(parsed.hostname)
        require(isinstance(host, ipaddress.IPv4Address), f"{description} must use an explicit IPv4 address in runner v1")
        query_pairs = urllib.parse.parse_qsl(parsed.query, keep_blank_values=True, strict_parsing=True)
        query: dict[str, str] = {}
        for key, item in query_pairs:
            require(key in SAFE_DSN_QUERY_KEYS, f"{description} has an unsupported DSN option: {key}")
            require(key not in query, f"{description} has a duplicate DSN option: {key}")
            query[key] = item
    except (ValueError, urllib.parse.Error) as exc:
        if isinstance(exc, RunnerBlocked):
            raise
        raise RunnerBlocked(f"{description} is malformed or uses an unsupported DSN form") from None
    database = urllib.parse.unquote(parsed.path.lstrip("/"))
    require(database and "/" not in database, f"{description} must name exactly one database")
    require(host.is_loopback, f"{description} must target an explicit loopback IP, never a hostname or remote host")
    return {
        "host": str(host),
        "port": parsed.port,
        "database": database,
        "user": urllib.parse.unquote(parsed.username),
        "password": urllib.parse.unquote(parsed.password),
        "query": query,
    }


def validate_profile(profile: dict[str, Any]) -> dict[str, Any]:
    require(isinstance(profile, dict) and set(profile) == {"profile", "postgres", "qdrant", "s3", "nats", "toolchain", "sandbox"}, "private profile has unknown or missing top-level tables")
    section = profile.get("profile")
    pg = profile.get("postgres")
    qd = profile.get("qdrant")
    s3 = profile.get("s3")
    nats = profile.get("nats")
    toolchain = profile.get("toolchain")
    sandbox = profile.get("sandbox")
    require(
        isinstance(section, dict)
        and set(section) == {"enabled", "acknowledgement", "name", "manifest_sha256"}
        and section.get("enabled") is True,
        "local proof profile table has unknown/missing fields or is not explicitly enabled",
    )
    require(section.get("acknowledgement") == ACK_TEXT, "local proof profile lacks the required disposable-target acknowledgement")
    require(isinstance(section.get("name"), str) and is_safe_name(section["name"]), "private profile name is invalid")
    require(isinstance(pg, dict) and set(pg) == {"host_ip", "port", "database", "admin_role", "admin_password", "app_role", "app_password", "query_options"}, "PostgreSQL profile has unknown or missing fields")
    require(isinstance(qd, dict) and set(qd) == {"http_url", "grpc_url", "collection_code", "alias_code", "collection_memory", "alias_memory", "alias_code_target", "alias_memory_target", "api_key"}, "Qdrant profile has unknown or missing fields")
    require(isinstance(s3, dict) and set(s3) == {"endpoint", "region", "access_key", "secret_key", "bucket_artifacts", "bucket_transcripts", "bucket_context"}, "S3 profile has unknown or missing fields")
    require(isinstance(nats, dict) and set(nats) == {"url", "http_url"}, "NATS profile has unknown or missing fields")
    require(
        isinstance(toolchain, dict)
        and set(toolchain) == {"channel", "cargo_sha256", "rustc_sha256"}
        and isinstance(toolchain.get("channel"), str)
        and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.+-]{0,127}", toolchain["channel"])
        and isinstance(toolchain.get("cargo_sha256"), str)
        and re.fullmatch(r"[0-9a-f]{64}", toolchain["cargo_sha256"])
        and isinstance(toolchain.get("rustc_sha256"), str)
        and re.fullmatch(r"[0-9a-f]{64}", toolchain["rustc_sha256"]),
        "private profile must pin the Rust toolchain channel and exact cargo/rustc binary hashes",
    )
    require(
        isinstance(sandbox, dict)
        and set(sandbox) == {"bwrap_sha256", "bwrap_version", "cgroup_v2_parent"}
        and isinstance(sandbox.get("bwrap_sha256"), str)
        and re.fullmatch(r"[0-9a-f]{64}", sandbox["bwrap_sha256"])
        and isinstance(sandbox.get("bwrap_version"), str)
        and re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", sandbox["bwrap_version"])
        and isinstance(sandbox.get("cgroup_v2_parent"), str)
        and Path(sandbox["cgroup_v2_parent"]).is_absolute()
        and Path(sandbox["cgroup_v2_parent"]).as_posix() == sandbox["cgroup_v2_parent"]
        and Path(sandbox["cgroup_v2_parent"]).is_relative_to(Path("/sys/fs/cgroup"))
        and Path(sandbox["cgroup_v2_parent"]) != Path("/sys/fs/cgroup")
        and ".." not in Path(sandbox["cgroup_v2_parent"]).parts,
        "private profile must pin the exact bubblewrap hash/version and a delegated cgroup-v2 parent path",
    )

    try:
        host = str(ipaddress.ip_address(str(pg["host_ip"])))
        require(type(pg["port"]) is int, "PostgreSQL port must be an integer")
        port = pg["port"]
        database = str(pg["database"])
        admin_role = str(pg["admin_role"])
        admin_password = str(pg["admin_password"])
        app_role = str(pg["app_role"])
        app_password = str(pg["app_password"])
        query_options = pg.get("query_options", {})
    except (KeyError, TypeError, ValueError):
        raise RunnerBlocked("profile has incomplete PostgreSQL target fields") from None
    require(isinstance(ipaddress.ip_address(host), ipaddress.IPv4Address) and ipaddress.ip_address(host).is_loopback, "PostgreSQL profile must use an explicit IPv4 loopback IP")
    require(1 <= port <= 65535, "PostgreSQL profile port is invalid")
    require(database == "amai_test" and "agent_memory_index" not in database, "PostgreSQL profile database must be exactly amai_test")
    require(bool(re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]{0,62}", admin_role)) and bool(re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]{0,62}", app_role)), "PostgreSQL roles must be safe identifiers")
    for label, secret in (("admin", admin_password), ("app", app_password)):
        require(bool(re.fullmatch(r"[A-Za-z0-9_-]{24,128}", secret)), f"{label} test database password must be 24-128 safe random characters")
    require(isinstance(query_options, dict), "PostgreSQL query_options must be a table")
    require(set(query_options).issubset(SAFE_DSN_QUERY_KEYS), "PostgreSQL profile has an unsupported connection option")
    require(len(query_options) <= 1, "runner v1 supports at most one PostgreSQL DSN query option to preserve literal .env compatibility")
    require(all(isinstance(value, str) and not any(char in value for char in "\x00\r\n") for value in query_options.values()), "PostgreSQL query options must be safe strings")
    if "sslmode" in query_options:
        require(query_options["sslmode"] in {"disable", "require", "verify-ca", "verify-full"}, "PostgreSQL sslmode is not allowlisted")
    if "connect_timeout" in query_options:
        require(query_options["connect_timeout"].isdigit() and 1 <= int(query_options["connect_timeout"]) <= 5, "PostgreSQL connect_timeout must be 1-5 seconds")
    if "application_name" in query_options:
        require(bool(re.fullmatch(r"[A-Za-z0-9_.-]{1,63}", query_options["application_name"])), "PostgreSQL application_name is malformed")

    try:
        http_url = str(qd["http_url"]).rstrip("/")
        grpc_url = str(qd["grpc_url"]).rstrip("/")
        http_scheme, http_port, http_host = parse_http_endpoint(http_url, "profile qdrant.http_url")
        grpc_scheme, grpc_port, grpc_host = parse_http_endpoint(grpc_url, "profile qdrant.grpc_url")
        names = {
            "collection_code": str(qd["collection_code"]),
            "alias_code": str(qd["alias_code"]),
            "collection_memory": str(qd["collection_memory"]),
            "alias_memory": str(qd["alias_memory"]),
            "alias_code_target": str(qd["alias_code_target"]),
            "alias_memory_target": str(qd["alias_memory_target"]),
        }
    except (KeyError, TypeError):
        raise RunnerBlocked("profile has incomplete Qdrant target fields") from None
    require(http_scheme in {"http", "https"} and grpc_scheme in {"http", "https"}, "Qdrant URLs must use http/https")
    require(ipaddress.ip_address(http_host).is_loopback, "Qdrant HTTP host is not loopback")
    require(ipaddress.ip_address(grpc_host).is_loopback, "Qdrant gRPC host is not loopback")
    require(1 <= http_port <= 65535 and 1 <= grpc_port <= 65535 and http_port != grpc_port, "Qdrant HTTP and gRPC endpoints must use distinct valid ports")
    require(all(bool(re.fullmatch(r"[A-Za-z0-9_.-]{1,120}", names[key])) for key in ("collection_code", "alias_code", "collection_memory", "alias_memory", "alias_code_target", "alias_memory_target")), "Qdrant test collection and alias names must be safe identifiers")
    require(names["collection_code"] != names["collection_memory"], "Qdrant code and memory collections must differ")
    require(names["alias_code"] != names["alias_memory"], "Qdrant code and memory aliases must differ")
    require(names["alias_code_target"] == names["collection_code"], "code alias target must match the allowlisted code collection")
    require(names["alias_memory_target"] == names["collection_memory"], "memory alias target must match the allowlisted memory collection")
    require(all(name.endswith("_test") for name in (names["collection_code"], names["collection_memory"], names["alias_code"], names["alias_memory"])), "Qdrant collection and alias names must be test-scoped")
    api_key = qd.get("api_key", "")
    require(isinstance(api_key, str) and (not api_key or bool(re.fullmatch(r"[A-Za-z0-9_.-]{24,160}", api_key))), "Qdrant test API key must be empty or 24-160 safe characters")

    try:
        s3_endpoint = str(s3["endpoint"]).rstrip("/")
        s3_scheme, s3_port, s3_host = parse_http_endpoint(s3_endpoint, "profile s3.endpoint")
        s3_region = str(s3["region"])
        s3_access_key = str(s3["access_key"])
        s3_secret_key = str(s3["secret_key"])
        s3_buckets = {
            "artifacts": str(s3["bucket_artifacts"]),
            "transcripts": str(s3["bucket_transcripts"]),
            "context": str(s3["bucket_context"]),
        }
        nats_url = str(nats["url"])
        nats_http_url = str(nats["http_url"]).rstrip("/")
        nats_http_scheme, nats_http_port, nats_http_host = parse_http_endpoint(nats_http_url, "profile nats.http_url")
    except (KeyError, TypeError):
        raise RunnerBlocked("profile has incomplete S3 or NATS test endpoints") from None
    require(s3_scheme in {"http", "https"} and ipaddress.ip_address(s3_host).is_loopback, "S3 test endpoint must use an explicit loopback IP")
    require(1 <= s3_port <= 65535 and s3_port != 9000 and bool(s3_region), "S3 test profile is incomplete or uses common production port 9000")
    require(bool(re.fullmatch(r"[A-Za-z0-9_.-]{8,64}", s3_access_key)), "S3 test access key must be a safe 8-64 character identifier")
    require(bool(re.fullmatch(r"[A-Za-z0-9_-]{24,128}", s3_secret_key)), "S3 test secret must be 24-128 safe random characters")
    require(len(set(s3_buckets.values())) == 3 and all(name.endswith("-test") and bool(re.fullmatch(r"[a-z0-9][a-z0-9.-]{2,62}", name)) for name in s3_buckets.values()), "S3 buckets must be distinct, safe, and explicitly test-scoped")
    try:
        parsed_nats = urllib.parse.urlsplit(nats_url)
        nats_ip = ipaddress.ip_address(parsed_nats.hostname or "")
        nats_port = parsed_nats.port
    except (ValueError, urllib.parse.Error):
        raise RunnerBlocked("NATS test URL must be an explicit loopback URL") from None
    require(isinstance(nats_ip, ipaddress.IPv4Address) and parsed_nats.scheme in {"nats", "tls"} and nats_ip.is_loopback and nats_port is not None and nats_port != 4222, "NATS test URL must use a dedicated explicit IPv4 loopback port, not default production port 4222")
    require(parsed_nats.username is None and parsed_nats.password is None and parsed_nats.path in {"", "/"} and not parsed_nats.query and not parsed_nats.fragment, "NATS test URL must not embed credentials, paths, or query options")
    require(nats_http_scheme in {"http", "https"} and ipaddress.ip_address(nats_http_host).is_loopback and 1 <= nats_http_port <= 65535 and nats_http_port != 8222, "NATS HTTP endpoint must use a dedicated loopback port, not default production port 8222")

    manifest_sha256 = section.get("manifest_sha256")
    require(isinstance(manifest_sha256, str) and re.fullmatch(r"[0-9a-f]{64}", manifest_sha256), "private profile must bind the exact approved manifest SHA-256")
    return {
        "postgres": {"host": host, "port": port, "database": database, "admin_role": admin_role, "admin_password": admin_password, "app_role": app_role, "app_password": app_password, "query_options": {str(key): value for key, value in query_options.items()}},
        "qdrant": {
            "http_url": http_url,
            "grpc_url": grpc_url,
            **names,
            "api_key": api_key,
        },
        "s3": {
            "endpoint": s3_endpoint,
            "region": s3_region,
            "access_key": s3_access_key,
            "secret_key": s3_secret_key,
            **{f"bucket_{key}": value for key, value in s3_buckets.items()},
        },
        "nats": {"url": nats_url, "http_url": nats_http_url},
        "toolchain": {
            "channel": toolchain["channel"],
            "cargo_sha256": toolchain["cargo_sha256"],
            "rustc_sha256": toolchain["rustc_sha256"],
        },
        "sandbox": {
            "bwrap_sha256": sandbox["bwrap_sha256"],
            "bwrap_version": sandbox["bwrap_version"],
            "cgroup_v2_parent": sandbox["cgroup_v2_parent"],
        },
        "profile_name": str(section.get("name", "local-disposable")),
        "manifest_sha256": manifest_sha256,
    }


def verify_bwrap_backend(sandbox_profile: dict[str, str]) -> Path:
    """Pin the local sandbox executable; unavailable or ambiguous backends fail closed."""
    require_root_owned_path_chain(BWRAP_PATH, Path("/usr"))
    try:
        info = BWRAP_PATH.stat(follow_symlinks=False)
    except OSError as exc:
        raise RunnerBlocked(f"required bubblewrap backend is unavailable: {exc.__class__.__name__}") from None
    require(not BWRAP_PATH.is_symlink(), "bubblewrap backend path must not be a symlink")
    require(stat.S_ISREG(info.st_mode) and info.st_uid == 0, "bubblewrap backend must be a root-owned regular executable")
    require((stat.S_IMODE(info.st_mode) & 0o022) == 0, "bubblewrap backend is group/world writable")
    require((stat.S_IMODE(info.st_mode) & stat.S_ISUID) == 0, "setuid bubblewrap is outside the approved unprivileged backend policy")
    require(os.access(BWRAP_PATH, os.X_OK), "bubblewrap backend is not executable")
    require(file_sha256(BWRAP_PATH) == sandbox_profile["bwrap_sha256"], "bubblewrap binary hash differs from the signed private-profile pin")
    try:
        version = subprocess.run(
            [str(BWRAP_PATH), "--version"],
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            env={"PATH": "/usr/bin:/bin", "HOME": str(USER_HOME), "LANG": "C", "LC_ALL": "C"},
            timeout=5,
            check=False,
            close_fds=True,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise RunnerBlocked(f"bubblewrap version check failed: {exc.__class__.__name__}") from None
    version_text = version.stdout.decode("utf-8", errors="replace").strip()
    require(version.returncode == 0 and version_text == f"bubblewrap {sandbox_profile['bwrap_version']}", "bubblewrap version output does not match the signed private-profile pin")
    return BWRAP_PATH


def read_cgroup_values(path: Path) -> dict[str, int]:
    """Read Linux cgroup-v2 key/value counters without following symlinks."""
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0)
    try:
        descriptor = os.open(path, flags)
    except OSError as exc:
        raise RunnerBlocked(f"cgroup-v2 control file is unavailable: {exc.__class__.__name__}") from None
    try:
        chunks: list[bytes] = []
        size = 0
        while True:
            chunk = os.read(descriptor, 65_536)
            if not chunk:
                break
            size += len(chunk)
            require(size <= 65_536, "cgroup-v2 control file exceeds its fixed size limit")
            chunks.append(chunk)
        text = b"".join(chunks).decode("ascii")
    except (UnicodeError, OSError) as exc:
        raise RunnerBlocked(f"cgroup-v2 control file is unreadable: {exc.__class__.__name__}") from None
    finally:
        os.close(descriptor)
    values: dict[str, int] = {}
    for line in text.splitlines():
        parts = line.split()
        require(len(parts) == 2 and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", parts[0]), "cgroup-v2 counter format is invalid")
        require(parts[0] not in values and parts[1].isdigit(), "cgroup-v2 counter value is invalid")
        values[parts[0]] = int(parts[1])
    return values


def require_cgroup_procs_empty(path: Path, description: str) -> None:
    """Prove a cgroup.procs file is empty without reading an unbounded PID list."""
    flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0)
    try:
        descriptor = os.open(path, flags)
    except OSError as exc:
        raise RunnerBlocked(f"{description} cgroup.procs is unavailable: {exc.__class__.__name__}") from None
    try:
        total = 0
        while True:
            chunk = os.read(descriptor, min(IO_CHUNK_BYTES, MAX_CGROUP_PROCS_READ_BYTES + 1 - total))
            if not chunk:
                break
            total += len(chunk)
            require(total <= MAX_CGROUP_PROCS_READ_BYTES, f"{description} cgroup.procs exceeds its fixed read limit")
            require(not chunk.split(), f"{description} cgroup-v2 still contains process IDs")
    except OSError as exc:
        raise RunnerBlocked(f"{description} cgroup.procs cannot be read: {exc.__class__.__name__}") from None
    finally:
        os.close(descriptor)


def write_cgroup_value(path: Path, value: str) -> None:
    """Write one bounded control value to a checked cgroup-v2 pseudo-file."""
    require(value and len(value) <= 64 and not any(char in value for char in "\x00\r\n"), "cgroup-v2 control value is malformed")
    flags = os.O_WRONLY | getattr(os, "O_NOFOLLOW", 0)
    try:
        descriptor = os.open(path, flags)
    except OSError as exc:
        raise RunnerBlocked(f"cgroup-v2 control is not writable: {exc.__class__.__name__}") from None
    try:
        payload = value.encode("ascii")
        written = os.write(descriptor, payload)
        require(written == len(payload), "cgroup-v2 control write was incomplete")
    except (UnicodeError, OSError) as exc:
        raise RunnerBlocked(f"cgroup-v2 control write failed: {exc.__class__.__name__}") from None
    finally:
        os.close(descriptor)


def cgroup_mount_type() -> str | None:
    try:
        with open("/proc/self/mountinfo", "r", encoding="ascii") as handle:
            for line in handle:
                halves = line.rstrip("\n").split(" - ", 1)
                if len(halves) != 2:
                    continue
                left = halves[0].split()
                right = halves[1].split()
                if len(left) >= 5 and left[4] == str(CGROUP_V2_ROOT) and right:
                    return right[0]
    except OSError as exc:
        raise RunnerBlocked(f"cannot verify cgroup mount type: {exc.__class__.__name__}") from None
    return None


def list_cgroup_children(parent: Path) -> list[str]:
    """Inventory the only expected child cgroup without unbounded allocation.

    The shared parent must contain either zero children before a run or exactly
    this run's one newly-created child afterward. A second directory is already
    a policy violation, so stop immediately rather than collecting an arbitrary
    number of hostile/stale cgroup names into memory.
    """
    children: list[str] = []
    try:
        with os.scandir(parent) as iterator:
            for entry in iterator:
                try:
                    info = entry.stat(follow_symlinks=False)
                except OSError as exc:
                    raise RunnerBlocked(f"cannot inspect delegated cgroup child: {exc.__class__.__name__}") from None
                require(not stat.S_ISLNK(info.st_mode), "delegated cgroup subtree contains a symlink entry")
                if stat.S_ISDIR(info.st_mode):
                    require(not children, "delegated cgroup subtree has more than one child cgroup; refusing unbounded inventory")
                    children.append(entry.name)
    except OSError as exc:
        raise RunnerBlocked(f"cannot enumerate delegated cgroup subtree: {exc.__class__.__name__}") from None
    return sorted(children)


def prepare_run_cgroup_v2(
    parent_raw: str,
    run_id: str,
    memory_max_bytes: int,
    pids_max: int,
    creation_state: dict[str, bool],
) -> dict[str, Any]:
    """Create a bounded, per-run cgroup in a pre-delegated memory+pids subtree.

    This intentionally does not enable controllers in a shared parent. The operator
    must pre-delegate a leaf parent with memory and pids already enabled.
    """
    parent = Path(parent_raw)
    require(
        parent.is_absolute()
        and parent.as_posix() == parent_raw
        and parent.is_relative_to(CGROUP_V2_ROOT)
        and parent != CGROUP_V2_ROOT
        and ".." not in parent.parts,
        "private profile cgroup parent is outside the explicit cgroup-v2 delegation root",
    )
    require(cgroup_mount_type() == "cgroup2", "cgroup v2 is not mounted at the expected kernel hierarchy")
    require(not CGROUP_V2_ROOT.is_symlink() and CGROUP_V2_ROOT.is_dir(), "cgroup-v2 hierarchy root is missing or symlinked")
    verify_no_symlink_components(parent, CGROUP_V2_ROOT)
    try:
        root_info = CGROUP_V2_ROOT.stat(follow_symlinks=False)
        parent_info = parent.stat(follow_symlinks=False)
    except OSError as exc:
        raise RunnerBlocked(f"delegated cgroup-v2 parent is unavailable: {exc.__class__.__name__}") from None
    require(stat.S_ISDIR(root_info.st_mode) and stat.S_ISDIR(parent_info.st_mode), "cgroup-v2 root/parent is not a directory")
    require(parent_info.st_dev == root_info.st_dev, "delegated cgroup-v2 parent is not on the verified cgroup2 filesystem")
    require(parent_info.st_uid == os.getuid(), "delegated cgroup-v2 parent must be owned by the runner user")
    require((stat.S_IMODE(parent_info.st_mode) & 0o022) == 0, "delegated cgroup-v2 parent is group/world writable")
    require(os.access(parent, os.W_OK | os.X_OK), "delegated cgroup-v2 parent is not writable/searchable by the runner")
    try:
        controllers = set((parent / "cgroup.controllers").read_text(encoding="ascii").split())
        enabled = set((parent / "cgroup.subtree_control").read_text(encoding="ascii").split())
    except OSError as exc:
        raise RunnerBlocked(f"delegated cgroup-v2 controller state is unavailable: {exc.__class__.__name__}") from None
    require({"memory", "pids"}.issubset(controllers), "delegated cgroup-v2 parent does not expose both memory and pids controllers")
    require({"memory", "pids"}.issubset(enabled), "memory and pids controllers must already be enabled in the delegated cgroup subtree")
    require_cgroup_procs_empty(parent / "cgroup.procs", "delegated cgroup-v2 parent must be empty to satisfy the domain-controller no-internal-process rule")
    require(not list_cgroup_children(parent), "delegated cgroup-v2 parent contains an unexpected child cgroup")

    cgroup_name = f"amai-proof-run-{run_id.replace('-', '')}"
    require(re.fullmatch(r"amai-proof-run-[a-f0-9]{32}", cgroup_name) is not None, "internal cgroup run name is malformed")
    cgroup_path = parent / cgroup_name
    try:
        cgroup_path.mkdir(mode=0o700)
    except OSError as exc:
        raise RunnerBlocked(f"could not create the per-run cgroup-v2: {exc.__class__.__name__}") from None
    # The outer finally block may reconcile a partially prepared cgroup, but must
    # never remove a path whose mkdir did not succeed for this run.
    creation_state["created_by_this_run"] = True
    require(
        set(list_cgroup_children(parent)) == {cgroup_name},
        "another child cgroup appeared in the delegated parent during run-cgroup creation",
    )
    context: dict[str, Any] = {
        "path": cgroup_path,
        "name": cgroup_name,
        "attach_fd": None,
        "memory_max_bytes": memory_max_bytes,
        "pids_max": pids_max,
        "memory_events_before": {},
        "prepared": False,
    }
    try:
        require(not cgroup_path.is_symlink() and cgroup_path.is_dir(), "new per-run cgroup-v2 is not a real directory")
        cgroup_info = cgroup_path.stat(follow_symlinks=False)
        require(cgroup_info.st_uid == os.getuid(), "new per-run cgroup-v2 must be owned by the runner user")
        require((stat.S_IMODE(cgroup_info.st_mode) & 0o022) == 0, "new per-run cgroup-v2 is group/world writable")
        require({"memory", "pids"}.issubset(set((cgroup_path / "cgroup.controllers").read_text(encoding="ascii").split())), "new per-run cgroup-v2 lacks inherited memory/pids controllers")
        required_files = (
            "cgroup.procs", "cgroup.events", "cgroup.kill",
            "memory.max", "memory.events", "memory.oom.group", "memory.swap.max",
            "pids.max",
        )
        for name in required_files:
            info = (cgroup_path / name).stat(follow_symlinks=False)
            require(not (cgroup_path / name).is_symlink() and stat.S_ISREG(info.st_mode), f"required cgroup-v2 control is missing or unsafe: {name}")
            require(os.access(cgroup_path / name, os.R_OK | os.W_OK), f"required cgroup-v2 control is not accessible: {name}")
        require(read_cgroup_values(cgroup_path / "cgroup.events").get("populated") == 0, "new cgroup-v2 unexpectedly contains a process")
        write_cgroup_value(cgroup_path / "memory.max", str(memory_max_bytes))
        write_cgroup_value(cgroup_path / "memory.swap.max", "0")
        write_cgroup_value(cgroup_path / "memory.oom.group", "1")
        write_cgroup_value(cgroup_path / "pids.max", str(pids_max))
        require((cgroup_path / "memory.max").read_text(encoding="ascii").strip() == str(memory_max_bytes), "kernel did not retain the configured cgroup memory.max")
        require((cgroup_path / "memory.swap.max").read_text(encoding="ascii").strip() == "0", "kernel did not retain memory.swap.max=0")
        require((cgroup_path / "memory.oom.group").read_text(encoding="ascii").strip() == "1", "kernel did not retain memory.oom.group=1")
        require((cgroup_path / "pids.max").read_text(encoding="ascii").strip() == str(pids_max), "kernel did not retain the configured cgroup pids.max")
        context["memory_events_before"] = read_cgroup_values(cgroup_path / "memory.events")
        attach_fd = os.open(cgroup_path / "cgroup.procs", os.O_WRONLY | getattr(os, "O_NOFOLLOW", 0))
        context["attach_fd"] = attach_fd
        context["prepared"] = True
        return context
    except BaseException:
        attach_fd = context.get("attach_fd")
        if attach_fd is not None:
            try:
                os.close(attach_fd)
            except OSError:
                pass
        try:
            cgroup_path.rmdir()
        except OSError:
            # Never remove files or alter descendants if cgroup preparation partly succeeded.
            pass
        raise


def cleanup_run_cgroup_v2(context: dict[str, Any], timeout_seconds: float = 5.0) -> dict[str, Any]:
    """Kill any residual cgroup members, prove the cgroup empty, and remove the leaf."""
    descriptor = context.get("attach_fd")
    if descriptor is not None:
        try:
            os.close(descriptor)
        except OSError:
            pass
        context["attach_fd"] = None
    cgroup_path: Path = context["path"]
    populated = read_cgroup_values(cgroup_path / "cgroup.events").get("populated")
    require(populated in {0, 1}, "cgroup-v2 populated counter is missing or invalid")
    if populated:
        write_cgroup_value(cgroup_path / "cgroup.kill", "1")
        deadline = time.monotonic() + timeout_seconds
        while time.monotonic() < deadline:
            if read_cgroup_values(cgroup_path / "cgroup.events").get("populated") == 0:
                break
            time.sleep(0.05)
    final_events = read_cgroup_values(cgroup_path / "cgroup.events")
    require(final_events.get("populated") == 0, "kernel cgroup-v2 reports that sandbox processes remain after cgroup.kill")
    require_cgroup_procs_empty(cgroup_path / "cgroup.procs", "per-run cgroup-v2 after teardown")
    memory_events_after = read_cgroup_values(cgroup_path / "memory.events")
    before = context.get("memory_events_before", {})
    oom_delta = {
        key: max(0, memory_events_after.get(key, 0) - before.get(key, 0))
        for key in ("oom", "oom_kill")
    }
    cgroup_path.rmdir()
    require(not cgroup_path.exists(), "per-run cgroup-v2 directory remains after cleanup")
    return {
        "empty": True,
        "removed": True,
        "memory_oom_delta": oom_delta,
        "memory_events": memory_events_after,
    }


def build_postgres_dsn(profile: dict[str, Any], role_key: str, password_key: str) -> str:
    user = urllib.parse.quote(str(profile[role_key]), safe="")
    password = urllib.parse.quote(str(profile[password_key]), safe="")
    host = str(profile["host"])
    port = int(profile["port"])
    database = urllib.parse.quote(str(profile["database"]), safe="")
    query = urllib.parse.urlencode(profile["query_options"])
    suffix = f"?{query}" if query else ""
    return f"postgresql://{user}:{password}@{host}:{port}/{database}{suffix}"


def validate_db_targets(env: dict[str, str], profile: dict[str, Any]) -> dict[str, Any]:
    required_source = [*DSN_KEYS, *BASE_REQUIRED_ENV_KEYS, *SOURCE_REFERENCE_KEYS]
    missing = [key for key in required_source if key not in env]
    require(not missing, "required source environment keys are missing: " + ", ".join(sorted(set(missing))))
    source_admin = parse_postgres_dsn(env["AMI_POSTGRES_DSN"], "source AMI_POSTGRES_DSN")
    source_app = parse_postgres_dsn(env["AMI_APP_POSTGRES_DSN"], "source AMI_APP_POSTGRES_DSN")
    pg_profile = profile["postgres"]
    test_pg_endpoint = (pg_profile["host"], pg_profile["port"])
    source_pg_endpoints = {(source_admin["host"], source_admin["port"]), (source_app["host"], source_app["port"])}
    require(test_pg_endpoint not in source_pg_endpoints, "disposable test PostgreSQL endpoint must differ from both source application endpoints by IP and port")
    require(pg_profile["database"] not in {source_admin["database"], source_app["database"]}, "test database name collides with an application database")
    require(pg_profile["admin_role"] != pg_profile["app_role"], "test admin and app roles must be distinct")
    require(pg_profile["admin_password"] != pg_profile["app_password"], "test admin and app credentials must be distinct")
    test_roles = {pg_profile["admin_role"], pg_profile["app_role"]}
    source_roles = {source_admin["user"], source_app["user"]}
    require(test_roles.isdisjoint(source_roles), "test database roles must be distinct from both application roles")
    test_passwords = {pg_profile["admin_password"], pg_profile["app_password"]}
    source_passwords = {source_admin["password"], source_app["password"]}
    require(test_passwords.isdisjoint(source_passwords), "test database passwords must be distinct from application passwords")
    admin_dsn = build_postgres_dsn(pg_profile, "admin_role", "admin_password")
    app_dsn = build_postgres_dsn(pg_profile, "app_role", "app_password")
    admin = parse_postgres_dsn(admin_dsn, "profile admin DSN")
    app = parse_postgres_dsn(app_dsn, "profile app DSN")
    for description, dsn, expected_role in (
        ("admin DSN", admin, pg_profile["admin_role"]),
        ("app DSN", app, pg_profile["app_role"]),
    ):
        require(dsn["host"] == pg_profile["host"] and dsn["port"] == pg_profile["port"], f"{description} target does not match the allowlisted PostgreSQL host/port")
        require(dsn["database"] == pg_profile["database"], f"{description} target is not the allowlisted test database")
        require(dsn["user"] == expected_role, f"{description} role does not match the allowlisted role")
    require(admin["host"] == app["host"] and admin["port"] == app["port"] and admin["database"] == app["database"], "admin and app DSNs do not target the same disposable database")

    qd = profile["qdrant"]
    _, source_qdrant_http_port, source_qdrant_http_host = parse_http_endpoint(env["AMI_QDRANT_HTTP_URL"], "source Qdrant HTTP endpoint")
    _, source_qdrant_grpc_port, source_qdrant_grpc_host = parse_http_endpoint(env["AMI_QDRANT_URL"], "source Qdrant gRPC endpoint")
    _, test_qdrant_http_port, test_qdrant_http_host = parse_http_endpoint(qd["http_url"], "test Qdrant HTTP endpoint")
    _, test_qdrant_grpc_port, test_qdrant_grpc_host = parse_http_endpoint(qd["grpc_url"], "test Qdrant gRPC endpoint")
    require((source_qdrant_http_host, source_qdrant_http_port) != (test_qdrant_http_host, test_qdrant_http_port), "test Qdrant HTTP endpoint must differ from source by IP and port, not merely URL spelling")
    require((source_qdrant_grpc_host, source_qdrant_grpc_port) != (test_qdrant_grpc_host, test_qdrant_grpc_port), "test Qdrant gRPC endpoint must differ from source by IP and port, not merely URL spelling")
    if env.get("AMI_QDRANT_API_KEY"):
        require(qd["api_key"] != env["AMI_QDRANT_API_KEY"], "test Qdrant API key must not reuse the source application key")
    require(qd["http_url"].rsplit(":", 1)[-1] not in {"6333"}, "test Qdrant HTTP endpoint must not use the common production port 6333")
    require(qd["grpc_url"].rsplit(":", 1)[-1] not in {"6334"}, "test Qdrant gRPC endpoint must not use the common production port 6334")
    source_qdrant_names = {env[key] for key in QDRANT_KEYS if "COLLECTION" in key or "ALIAS" in key}
    require(not source_qdrant_names.intersection({qd["collection_code"], qd["alias_code"], qd["collection_memory"], qd["alias_memory"]}), "test Qdrant collection/alias names must not reuse source application names")

    s3 = profile["s3"]
    _, source_s3_port, source_s3_host = parse_http_endpoint(env["AMI_S3_ENDPOINT"], "source S3 endpoint")
    _, test_s3_port, test_s3_host = parse_http_endpoint(s3["endpoint"], "test S3 endpoint")
    require((source_s3_host, source_s3_port) != (test_s3_host, test_s3_port), "test S3 endpoint must differ from source by IP and port, not merely URL spelling")
    require(s3["access_key"] != env["AMI_S3_ACCESS_KEY"] and s3["secret_key"] != env["AMI_S3_SECRET_KEY"], "test S3 credentials must be distinct from source application credentials")
    source_buckets = {env["AMI_S3_BUCKET_ARTIFACTS"], env["AMI_S3_BUCKET_TRANSCRIPTS"], env["AMI_S3_BUCKET_CONTEXT"]}
    require(not source_buckets.intersection({s3["bucket_artifacts"], s3["bucket_transcripts"], s3["bucket_context"]}), "test S3 buckets must be distinct from source application buckets")

    nats = profile["nats"]
    try:
        source_nats = urllib.parse.urlsplit(env["AMI_NATS_URL"])
        test_nats = urllib.parse.urlsplit(nats["url"])
        source_nats_host = str(ipaddress.ip_address(source_nats.hostname or ""))
        test_nats_host = str(ipaddress.ip_address(test_nats.hostname or ""))
        source_nats_port = source_nats.port
        test_nats_port = test_nats.port
        _, source_nats_http_port, source_nats_http_host = parse_http_endpoint(env["AMI_NATS_HTTP_URL"], "source NATS HTTP endpoint")
        _, test_nats_http_port, test_nats_http_host = parse_http_endpoint(nats["http_url"], "test NATS HTTP endpoint")
    except (ValueError, urllib.parse.Error):
        raise RunnerBlocked("source and test NATS endpoints must be explicit IP:port URLs for target comparison") from None
    require(test_nats_port is not None and source_nats_port is not None and (source_nats_host, source_nats_port) != (test_nats_host, test_nats_port), "test NATS endpoint must differ from source by IP and port, not merely URL spelling")
    require((source_nats_http_host, source_nats_http_port) != (test_nats_http_host, test_nats_http_port), "test NATS HTTP endpoint must differ from source by IP and port, not merely URL spelling")
    return {"admin": admin, "app": app, "admin_dsn": admin_dsn, "app_dsn": app_dsn}


def postgres_query_env(dsn: dict[str, Any], base_env: dict[str, str]) -> dict[str, str]:
    result = {
        "PATH": base_env["PATH"],
        "HOME": base_env["HOME"],
        "PGHOST": dsn["host"],
        "PGPORT": str(dsn["port"]),
        "PGDATABASE": dsn["database"],
        "PGUSER": dsn["user"],
        "PGPASSWORD": dsn["password"],
        "PGCONNECT_TIMEOUT": "3",
        "PGPASSFILE": os.devnull,
        "PGSERVICEFILE": os.devnull,
    }
    for key, value in dsn["query"].items():
        result[PG_QUERY_ENV[key]] = value
    return result


def validate_postgres_server(dsn: dict[str, Any], base_env: dict[str, str], description: str, require_database_owner: bool, forbidden_test_role: str) -> None:
    psql = shutil.which("psql", path=base_env["PATH"])
    require(psql is not None, "psql is not available; refusing to skip live endpoint identity validation")
    query = (
        "SELECT current_database(), COALESCE(inet_server_addr()::text, ''), "
        "COALESCE(inet_server_port(), 0)::text, current_user, "
        "CASE WHEN r.rolsuper THEN 'true' ELSE 'false' END, "
        "CASE WHEN r.rolcreatedb THEN 'true' ELSE 'false' END, "
        "CASE WHEN r.rolcreaterole THEN 'true' ELSE 'false' END, "
        "CASE WHEN r.rolreplication THEN 'true' ELSE 'false' END, "
        "CASE WHEN r.rolbypassrls THEN 'true' ELSE 'false' END, "
        "CASE WHEN COALESCE((SELECT has_database_privilege(current_user, oid, 'CONNECT') "
        "FROM pg_database WHERE datname='agent_memory_index'), false) THEN 'true' ELSE 'false' END, "
        "CASE WHEN EXISTS (SELECT 1 FROM pg_roles elevated WHERE "
        "(elevated.rolsuper OR elevated.rolcreatedb OR elevated.rolcreaterole OR "
        "elevated.rolreplication OR elevated.rolbypassrls) "
        "AND pg_has_role(current_user, elevated.oid, 'member')) THEN 'true' ELSE 'false' END, "
        "CASE WHEN (SELECT pg_get_userbyid(datdba)=current_user FROM pg_database WHERE datname=current_database()) "
        "THEN 'true' ELSE 'false' END, "
        "CASE WHEN pg_has_role(current_user, (SELECT datdba FROM pg_database WHERE datname=current_database()), 'member') "
        "THEN 'true' ELSE 'false' END, "
        "CASE WHEN COALESCE((SELECT pg_get_userbyid(datdba)=current_user FROM pg_database WHERE datname='agent_memory_index'), false) "
        "THEN 'true' ELSE 'false' END, "
        "CASE WHEN EXISTS (SELECT 1 FROM pg_database prod JOIN pg_roles prod_owner ON prod.datdba=prod_owner.oid "
        "WHERE prod.datname='agent_memory_index' AND pg_has_role(current_user, prod_owner.oid, 'member')) "
        "THEN 'true' ELSE 'false' END, "
        f"CASE WHEN pg_has_role(current_user, (SELECT oid FROM pg_roles WHERE rolname='{forbidden_test_role}'), 'member') "
        "THEN 'true' ELSE 'false' END, "
        "CASE WHEN EXISTS (SELECT 1 FROM pg_database other_db "
        "WHERE other_db.datname <> current_database() AND pg_get_userbyid(other_db.datdba)=current_user) "
        "THEN 'true' ELSE 'false' END, "
        "CASE WHEN has_database_privilege(current_user, current_database(), 'CREATE') THEN 'true' ELSE 'false' END, "
        "CASE WHEN has_database_privilege(current_user, current_database(), 'TEMP') THEN 'true' ELSE 'false' END, "
        "CASE WHEN EXISTS (SELECT 1 FROM pg_database other_db "
        "WHERE other_db.datname <> current_database() AND has_database_privilege(current_user, other_db.oid, 'CONNECT')) "
        "THEN 'true' ELSE 'false' END, "
        "CASE WHEN EXISTS (SELECT 1 FROM pg_namespace ns "
        "WHERE left(ns.nspname,3) <> 'pg_' AND ns.nspname <> 'information_schema' "
        "AND has_schema_privilege(current_user, ns.oid, 'CREATE')) THEN 'true' ELSE 'false' END, "
        "CASE WHEN EXISTS (SELECT 1 FROM pg_roles dangerous WHERE "
        "dangerous.rolname IN ('pg_read_all_data','pg_write_all_data','pg_read_all_settings','pg_read_all_stats',"
        "'pg_monitor','pg_signal_backend','pg_execute_server_program','pg_read_server_files','pg_write_server_files',"
        "'pg_checkpoint','pg_maintain','pg_create_subscription','pg_use_reserved_connections','pg_stat_scan_tables') "
        "AND pg_has_role(current_user,dangerous.oid,'member')) THEN 'true' ELSE 'false' END "
        "FROM pg_roles r WHERE r.rolname=current_user;"
    )
    try:
        result = subprocess.run(
            [str(Path(psql).absolute()), "-X", "-w", "-v", "ON_ERROR_STOP=1", "-A", "-t", "-F", "\t", "-c", query],
            env=postgres_query_env(dsn, base_env),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=5,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise RunnerBlocked(f"{description} endpoint identity query failed: {exc.__class__.__name__}") from None
    require(result.returncode == 0, f"{description} endpoint identity query failed (exit {result.returncode}); details redacted")
    lines = [line for line in result.stdout.splitlines() if line.strip()]
    require(len(lines) == 1, f"{description} endpoint identity response was ambiguous")
    fields = lines[0].split("\t")
    require(len(fields) == 22, f"{description} endpoint identity response had an unexpected shape")
    db_name, server_ip, server_port, current_user = fields[:4]
    require(db_name == dsn["database"], f"{description} server reports an unexpected database")
    require(str(ipaddress.ip_address(server_ip)) == dsn["host"], f"{description} server IP does not match the allowlisted target")
    require(int(server_port) == dsn["port"], f"{description} server port does not match the allowlisted target")
    require(current_user == dsn["user"], f"{description} server role does not match the allowlisted role")
    require(all(value == "false" for value in (fields[4], fields[5], fields[6], fields[7], fields[8], fields[10])), f"{description} role is privileged or can elevate to a privileged role")
    require(fields[9] == "false", f"{description} role can connect to the production database; use a dedicated test-only role/server")
    expected_owner = "true" if require_database_owner else "false"
    require(fields[11] == expected_owner and fields[12] == expected_owner, f"{description} database ownership or owner-role membership violates the least-privilege profile")
    require(all(value == "false" for value in fields[13:17]), f"{description} role owns the production or another database, is a member of a production owner role, or is a member of the other test role")
    require(fields[19] == "false", f"{description} role can connect to another database outside the disposable target")
    require(fields[20] == "false", f"{description} role can create objects in a non-system schema")
    require(fields[21] == "false", f"{description} role has membership in a privileged PostgreSQL predefined role")
    if not require_database_owner:
        require(fields[17] == "false" and fields[18] == "false", f"{description} app role has database CREATE or TEMP privileges")


def validate_app_database_privileges(
    dsn: dict[str, Any],
    fixture_tables: list[str],
    base_env: dict[str, str],
) -> None:
    """Require the app role's database privileges to stay inside the exact fixture allowlist."""
    normalized = set(fixture_tables)
    require(all(bool(re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*\.[A-Za-z_][A-Za-z0-9_]*", name)) for name in normalized), "table privilege allowlist contains an invalid identifier")
    query = (
        "SELECT 'TABLE', ns.nspname || '.' || c.relname, '', c.relkind::text, "
        "CASE WHEN pg_has_role(current_user,c.relowner,'member') THEN 'true' ELSE 'false' END, "
        "CASE WHEN has_table_privilege(current_user,c.oid,'TRUNCATE') "
        "OR has_table_privilege(current_user,c.oid,'REFERENCES') "
        "OR has_table_privilege(current_user,c.oid,'TRIGGER') "
        "OR EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid=c.oid AND a.attnum>0 AND NOT a.attisdropped "
        "AND has_column_privilege(current_user,c.oid,a.attnum,'REFERENCES')) "
        "THEN 'true' ELSE 'false' END "
        "FROM pg_class c JOIN pg_namespace ns ON ns.oid=c.relnamespace "
        "WHERE c.relkind IN ('r','p','v','m','f') "
        "AND left(ns.nspname,3) <> 'pg_' AND ns.nspname <> 'information_schema' "
        "AND (has_table_privilege(current_user,c.oid,'SELECT') "
        "OR has_table_privilege(current_user,c.oid,'INSERT') "
        "OR has_table_privilege(current_user,c.oid,'UPDATE') "
        "OR has_table_privilege(current_user,c.oid,'DELETE') "
        "OR has_table_privilege(current_user,c.oid,'TRUNCATE') "
        "OR has_table_privilege(current_user,c.oid,'REFERENCES') "
        "OR has_table_privilege(current_user,c.oid,'TRIGGER') "
        "OR EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid=c.oid AND a.attnum>0 AND NOT a.attisdropped "
        "AND (has_column_privilege(current_user,c.oid,a.attnum,'SELECT') "
        "OR has_column_privilege(current_user,c.oid,a.attnum,'INSERT') "
        "OR has_column_privilege(current_user,c.oid,a.attnum,'UPDATE') "
        "OR has_column_privilege(current_user,c.oid,a.attnum,'REFERENCES')))) "
        "UNION ALL "
        "SELECT 'SEQUENCE', sns.nspname || '.' || s.relname, "
        "COALESCE(tns.nspname || '.' || t.relname, ''), 'S', "
        "CASE WHEN pg_has_role(current_user,s.relowner,'member') THEN 'true' ELSE 'false' END, "
        "CASE WHEN has_sequence_privilege(current_user,s.oid,'UPDATE') THEN 'true' ELSE 'false' END "
        "FROM pg_class s JOIN pg_namespace sns ON sns.oid=s.relnamespace "
        "LEFT JOIN pg_depend d ON d.objid=s.oid AND d.classid='pg_class'::regclass "
        "AND d.refclassid='pg_class'::regclass AND d.deptype IN ('a','i') "
        "LEFT JOIN pg_class t ON t.oid=d.refobjid "
        "LEFT JOIN pg_namespace tns ON tns.oid=t.relnamespace "
        "WHERE s.relkind='S' AND left(sns.nspname,3) <> 'pg_' AND sns.nspname <> 'information_schema' "
        "AND (has_sequence_privilege(current_user,s.oid,'USAGE') "
        "OR has_sequence_privilege(current_user,s.oid,'SELECT') "
        "OR has_sequence_privilege(current_user,s.oid,'UPDATE') "
        "OR EXISTS (SELECT 1 FROM pg_depend owned_dep JOIN pg_class owner_table ON owner_table.oid=owned_dep.refobjid "
        "WHERE owned_dep.objid=s.oid AND owned_dep.classid='pg_class'::regclass "
        "AND owned_dep.refclassid='pg_class'::regclass AND owned_dep.deptype IN ('a','i') "
        "AND (has_table_privilege(current_user,owner_table.oid,'INSERT') "
        "OR has_table_privilege(current_user,owner_table.oid,'UPDATE') "
        "OR has_table_privilege(current_user,owner_table.oid,'DELETE')))) "
        "UNION ALL "
        "SELECT 'SECURITY_DEFINER_FUNCTION', ns.nspname || '.' || p.proname, p.oid::text, 'F', "
        "CASE WHEN pg_has_role(current_user,p.proowner,'member') THEN 'true' ELSE 'false' END, 'true' "
        "FROM pg_proc p JOIN pg_namespace ns ON ns.oid=p.pronamespace "
        "WHERE p.prosecdef AND has_function_privilege(current_user,p.oid,'EXECUTE') "
        "AND left(ns.nspname,3) <> 'pg_' AND ns.nspname <> 'information_schema' "
        "UNION ALL "
        "SELECT 'TRIGGER', ns.nspname || '.' || c.relname, t.tgname, 'T', 'false', 'true' "
        "FROM pg_trigger t JOIN pg_class c ON c.oid=t.tgrelid JOIN pg_namespace ns ON ns.oid=c.relnamespace "
        "WHERE NOT t.tgisinternal AND left(ns.nspname,3) <> 'pg_' AND ns.nspname <> 'information_schema' "
        "AND (has_table_privilege(current_user,c.oid,'INSERT') "
        "OR has_table_privilege(current_user,c.oid,'UPDATE') "
        "OR has_table_privilege(current_user,c.oid,'DELETE')) "
        "UNION ALL "
        "SELECT 'RULE', ns.nspname || '.' || c.relname, rw.rulename, 'R', 'false', 'true' "
        "FROM pg_rewrite rw JOIN pg_class c ON c.oid=rw.ev_class JOIN pg_namespace ns ON ns.oid=c.relnamespace "
        "WHERE rw.ev_type IN ('2','3','4') AND left(ns.nspname,3) <> 'pg_' AND ns.nspname <> 'information_schema' "
        "AND (has_table_privilege(current_user,c.oid,'INSERT') "
        "OR has_table_privilege(current_user,c.oid,'UPDATE') "
        "OR has_table_privilege(current_user,c.oid,'DELETE')) "
        "UNION ALL "
        "SELECT 'FOREIGN_KEY', sns.nspname || '.' || src.relname, tns.nspname || '.' || dst.relname, 'K', 'false', 'true' "
        "FROM pg_constraint con JOIN pg_class src ON src.oid=con.conrelid "
        "JOIN pg_namespace sns ON sns.oid=src.relnamespace "
        "JOIN pg_class dst ON dst.oid=con.confrelid JOIN pg_namespace tns ON tns.oid=dst.relnamespace "
        "WHERE con.contype='f' "
        "AND ((has_table_privilege(current_user,src.oid,'INSERT') OR has_table_privilege(current_user,src.oid,'UPDATE') OR has_table_privilege(current_user,src.oid,'DELETE')) "
        "OR (has_table_privilege(current_user,dst.oid,'INSERT') OR has_table_privilege(current_user,dst.oid,'UPDATE') OR has_table_privilege(current_user,dst.oid,'DELETE'))) "
        "ORDER BY 1,2;"
    )
    psql = shutil.which("psql", path=base_env["PATH"])
    require(psql is not None, "psql is required for the app-role privilege allowlist check")
    try:
        result = subprocess.run(
            [str(Path(psql).absolute()), "-X", "-w", "-q", "-v", "ON_ERROR_STOP=1", "-A", "-t", "-F", "\t", "-c", query],
            env=postgres_query_env(dsn, base_env),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=8,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise RunnerBlocked(f"app-role privilege allowlist check failed: {exc.__class__.__name__}") from None
    require(result.returncode == 0, "app-role privilege allowlist query failed; details redacted")
    table_privileges: set[str] = set()
    seen_relations: set[tuple[str, str]] = set()
    for line in result.stdout.splitlines():
        if not line.strip():
            continue
        fields = line.split("\t")
        require(len(fields) == 6, "app-role privilege query returned an unexpected result shape")
        kind, relation, owner_table, relation_kind, owner_member, forbidden_ddl = fields
        if kind == "SEQUENCE":
            raise RunnerBlocked("runner v1 cannot snapshot non-transactional sequence state; app role must have no sequence privileges")
        if kind == "SECURITY_DEFINER_FUNCTION":
            raise RunnerBlocked(f"app role can execute a user-defined SECURITY DEFINER routine: {relation}")
        if kind == "TRIGGER":
            raise RunnerBlocked(f"app role can write to a table with a user-defined trigger: {relation}")
        if kind == "RULE":
            raise RunnerBlocked(f"app role can write to a table with a user-defined rewrite rule: {relation}")
        if kind == "FOREIGN_KEY":
            raise RunnerBlocked(f"app role can write to a table with a foreign-key side-effect path: {relation} -> {owner_table}")
        require((kind, relation) not in seen_relations, "app-role privilege query returned duplicate relations")
        seen_relations.add((kind, relation))
        require(owner_member == "false", f"app role owns or is a member of the owner role for relation {relation}")
        require(forbidden_ddl == "false", f"app role has TRUNCATE/REFERENCES/TRIGGER or sequence UPDATE privilege on {relation}")
        if kind == "TABLE":
            require(relation_kind in {"r", "p"}, f"runner v1 fixture must be an ordinary/partitioned table, not a view or foreign relation: {relation}")
            table_privileges.add(relation)
            require(relation in normalized, f"app role has privileges on a table outside the manifest allowlist: {relation}")
        else:
            raise RunnerBlocked("app-role privilege query returned an unsupported relation kind")
    require(table_privileges == normalized, "manifest fixture table allowlist must exactly match the app role's accessible user-table set")


def collect_fixture_counts(dsn: dict[str, Any], fixture_tables: list[str], base_env: dict[str, str]) -> dict[str, int]:
    if not fixture_tables:
        return {}
    statements: list[str] = ["BEGIN TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY;"]
    for qualified_name in fixture_tables:
        require(bool(re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*\.[A-Za-z_][A-Za-z0-9_]*", qualified_name)), "fixture table identifier is invalid")
        schema, table = qualified_name.split(".", 1)
        # Schema/table names are restricted to plain SQL identifiers above; quoting is
        # still applied so a future validation regression cannot create a SQL fragment.
        quoted_table = '"' + schema + '"."' + table + '"'
        statements.append(f"SELECT '{qualified_name}', count(*)::text FROM {quoted_table};")
    statements.append("COMMIT;")
    psql = shutil.which("psql", path=base_env["PATH"])
    require(psql is not None, "psql is required to collect authoritative fixture counts")
    try:
        result = subprocess.run(
            [str(Path(psql).absolute()), "-X", "-w", "-q", "-v", "ON_ERROR_STOP=1", "-A", "-t", "-F", "\t", "-c", "\n".join(statements)],
            env=postgres_query_env(dsn, base_env),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=8,
            check=False,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        raise RunnerBlocked(f"fixture-count snapshot failed: {exc.__class__.__name__}") from None
    require(result.returncode == 0, "fixture-count snapshot query failed; details redacted")
    counts: dict[str, int] = {}
    for line in result.stdout.splitlines():
        if not line.strip():
            continue
        fields = line.split("\t")
        require(len(fields) == 2, "fixture-count snapshot returned an unexpected result shape")
        name, value = fields
        require(name in fixture_tables and name not in counts, "fixture-count snapshot returned an unregistered or duplicate table")
        require(value.isdigit(), f"fixture-count snapshot returned an invalid count for {name}")
        counts[name] = int(value)
    require(set(counts) == set(fixture_tables), "fixture-count snapshot omitted one or more registered tables")
    return counts


def qdrant_json(base_url: str, path: str, api_key: str) -> dict[str, Any]:
    headers = {"Accept": "application/json"}
    if api_key:
        headers["api-key"] = api_key
    request = urllib.request.Request(base_url.rstrip("/") + path, headers=headers, method="GET")

    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, req: Any, fp: Any, code: int, msg: str, headers: Any, new_url: str) -> None:
            return None

    # Ignore inherited HTTP(S)_PROXY variables and reject redirects so the explicit
    # loopback allowlist cannot be redirected to a different service.
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
    try:
        with opener.open(request, timeout=3) as response:
            payload = response.read(1_000_000)
    except (OSError, urllib.error.URLError, TimeoutError) as exc:
        raise RunnerBlocked(f"Qdrant read-only endpoint check failed: {exc.__class__.__name__}") from None
    try:
        parsed = json.loads(payload.decode("utf-8"))
    except (UnicodeError, json.JSONDecodeError):
        raise RunnerBlocked("Qdrant endpoint returned a non-JSON response") from None
    require(isinstance(parsed, dict) and parsed.get("status") == "ok", "Qdrant endpoint response is not an explicit successful API result")
    return parsed


def verify_loopback_http_health(base_url: str, path: str, description: str) -> None:
    request = urllib.request.Request(base_url.rstrip("/") + path, headers={"Accept": "*/*"}, method="GET")

    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, req: Any, fp: Any, code: int, msg: str, headers: Any, new_url: str) -> None:
            return None

    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())
    try:
        with opener.open(request, timeout=3) as response:
            status = response.status
            response.read(4096)
    except (OSError, urllib.error.URLError, TimeoutError) as exc:
        raise RunnerBlocked(f"{description} loopback health check failed: {exc.__class__.__name__}") from None
    require(status == 200, f"{description} health endpoint returned HTTP {status}")


def validate_qdrant_target(env: dict[str, str], profile: dict[str, Any]) -> None:
    qd = profile["qdrant"]
    api_key = qd["api_key"]
    collections_payload = qdrant_json(qd["http_url"], "/collections", api_key)
    aliases_payload = qdrant_json(qd["http_url"], "/aliases", api_key)
    try:
        collections = {str(item["name"]) for item in collections_payload["result"]["collections"]}
        aliases = {str(item["alias_name"]): str(item["collection_name"]) for item in aliases_payload["result"]["aliases"]}
    except (KeyError, TypeError):
        raise RunnerBlocked("Qdrant endpoint metadata response was incomplete") from None
    allowed = {qd["collection_code"], qd["collection_memory"]}
    require(collections == allowed, "Qdrant endpoint must contain exactly the allowlisted test collections; shared/mixed collections are blocked")
    require(set(aliases) == {qd["alias_code"], qd["alias_memory"]}, "Qdrant endpoint must contain exactly the allowlisted test aliases")
    require(aliases.get(qd["alias_code"]) == qd["alias_code_target"], "code Qdrant alias does not resolve to the allowlisted test collection")
    require(aliases.get(qd["alias_memory"]) == qd["alias_memory_target"], "memory Qdrant alias does not resolve to the allowlisted test collection")
    require(aliases[qd["alias_code"]] in allowed and aliases[qd["alias_memory"]] in allowed, "Qdrant alias resolves outside the allowlisted test collections")


def acquire_lock() -> int:
    tmp_root = Path("/tmp")
    require(not tmp_root.is_symlink() and tmp_root.is_dir(), "temporary lock root must be a real directory")
    tmp_info = tmp_root.stat(follow_symlinks=False)
    require(
        stat.S_ISDIR(tmp_info.st_mode)
        and tmp_info.st_uid == 0
        and (stat.S_IMODE(tmp_info.st_mode) & stat.S_ISVTX) != 0,
        "temporary lock root must be root-owned with the sticky bit set",
    )
    verify_no_symlink_components(LOCK_PATH, tmp_root)
    flags = os.O_RDWR | os.O_CREAT
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    try:
        fd = os.open(LOCK_PATH, flags, 0o600)
        info = os.fstat(fd)
        require(stat.S_ISREG(info.st_mode), "proof lock path is not a regular file")
        require(info.st_uid == os.getuid(), "proof lock file is not owned by the current user")
        require(info.st_nlink == 1, "proof lock file must not have additional hardlinks")
        os.fchmod(fd, 0o600)
        path_info = LOCK_PATH.stat(follow_symlinks=False)
        require((info.st_dev, info.st_ino) == (path_info.st_dev, path_info.st_ino), "proof lock path changed during acquisition")
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            os.close(fd)
            raise RunnerBlocked("another proof/build operation currently holds the shared test lock") from None
        return fd
    except OSError as exc:
        raise RunnerBlocked(f"cannot acquire the shared proof lock: {exc.__class__.__name__}") from None


def acquire_build_lock() -> int:
    """Acquire the project-wide Cargo lock used by tools/safe_build.sh."""
    parent = BUILD_LOCK_PATH.parent
    require(parent.is_dir() and not parent.is_symlink(), "project-wide build lock directory is missing or unsafe")
    parent_info = parent.stat(follow_symlinks=False)
    require(stat.S_ISDIR(parent_info.st_mode) and parent_info.st_uid == os.getuid() and (stat.S_IMODE(parent_info.st_mode) & 0o022) == 0, "project-wide build lock directory must be user-owned and not group/world writable")
    verify_no_symlink_components(BUILD_LOCK_PATH, USER_HOME)
    flags = os.O_RDWR | os.O_CREAT
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    try:
        fd = os.open(BUILD_LOCK_PATH, flags, 0o600)
        info = os.fstat(fd)
        require(stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid(), "project-wide build lock is not a regular file owned by the current user")
        require(info.st_nlink == 1, "project-wide build lock must not have additional hardlinks")
        os.fchmod(fd, 0o600)
        path_info = BUILD_LOCK_PATH.stat(follow_symlinks=False)
        require((info.st_dev, info.st_ino) == (path_info.st_dev, path_info.st_ino), "project-wide build lock changed during acquisition")
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            os.close(fd)
            raise RunnerBlocked("another Amai Cargo build/test currently holds locks/build.flock") from None
        return fd
    except OSError as exc:
        raise RunnerBlocked(f"cannot acquire the project-wide Cargo lock: {exc.__class__.__name__}") from None


def process_builds_present() -> bool:
    proc = Path("/proc")
    if not proc.is_dir():
        raise RunnerBlocked("cannot inspect process table; refusing Cargo execution")
    current = os.getpid()
    deadline = time.monotonic() + MAX_PREFLIGHT_SCAN_SECONDS
    scanned = 0
    try:
        with os.scandir(proc) as entries:
            for item in entries:
                scanned += 1
                require(scanned <= MAX_SOURCE_TREE_ENTRIES, "process-table preflight exceeded its 100000-entry inspection limit")
                if scanned % 256 == 0 and time.monotonic() >= deadline:
                    raise RunnerBlocked("process-table preflight exceeded its 5-second deadline")
                if not item.name.isdigit() or int(item.name) == current:
                    continue
                try:
                    name = (Path(item.path) / "comm").read_text(encoding="utf-8").strip()
                except FileNotFoundError:
                    # The process can exit between /proc enumeration and comm read.
                    continue
                except (PermissionError, OSError, UnicodeError) as exc:
                    raise RunnerBlocked(
                        f"cannot reliably inspect process table entry {item.name}: {exc.__class__.__name__}"
                    ) from None
                if name in {"cargo", "rustc"}:
                    return True
    except OSError as exc:
        raise RunnerBlocked(f"cannot reliably enumerate the process table: {exc.__class__.__name__}") from None
    require(time.monotonic() < deadline, "process-table preflight exceeded its 5-second deadline")
    return False


def included_source_tree_entries(root: Path, *, exclude_runtime_root_files: bool = False) -> list[tuple[Path, bool]]:
    """Inventory regular files and directories, except explicit local/generated paths."""
    root_resolved = root.resolve(strict=True)
    result: list[tuple[Path, bool]] = []
    pending_directories = [root_resolved]
    visited_entries = 0
    included_file_bytes = 0
    while pending_directories:
        current_path = pending_directories.pop()
        try:
            with os.scandir(current_path) as entries:
                for entry in entries:
                    visited_entries += 1
                    require(visited_entries <= MAX_SOURCE_TREE_ENTRIES, "source tree exceeds the fixed 100000-entry inventory limit")
                    child = current_path / entry.name
                    relative_name = child.relative_to(root_resolved).as_posix()
                    require(not child.is_symlink(), f"source tree contains a symlink: {relative_name}")
                    if entry.is_dir(follow_symlinks=False):
                        require(child.is_dir(), f"source directory is not a directory: {relative_name}")
                        if entry.name in EXCLUDED_DIRS:
                            continue
                        if current_path == root_resolved and entry.name in {".env", ".env.local"}:
                            continue
                        if entry.name in {".env", ".env.local"} and current_path != root_resolved:
                            raise RunnerBlocked(f"nested environment-style directory is not covered by the source manifest: {relative_name}")
                        if current_path == root_resolved and entry.name in EXCLUDED_ROOT_DIRS:
                            continue
                        result.append((child, True))
                        pending_directories.append(child)
                        continue

                    if relative_name == MANIFEST_REL.as_posix():
                        continue
                    if current_path == root_resolved and entry.name in EXCLUDED_ROOT_RUNTIME_FILES:
                        require(
                            exclude_runtime_root_files,
                            f"repository source tree uses a reserved runner runtime filename: {entry.name}",
                        )
                        continue
                    if current_path == root_resolved and (
                        entry.name in EXCLUDED_LOCAL_CONFIG_FILES
                        or (entry.name.startswith(".env.") and entry.name != ".env.example")
                    ):
                        continue
                    if current_path != root_resolved and entry.name in EXCLUDED_LOCAL_CONFIG_FILES:
                        raise RunnerBlocked(f"nested local credential/config file is not covered by the source manifest: {relative_name}")
                    if entry.name.startswith(".env.") and entry.name != ".env.example" and current_path != root_resolved:
                        raise RunnerBlocked(f"nested environment-style file is not covered by the source manifest: {relative_name}")
                    if entry.name.endswith(".pyc"):
                        continue
                    info = entry.stat(follow_symlinks=False)
                    require(stat.S_ISREG(info.st_mode), f"source path is not a regular file: {relative_name}")
                    require(0 <= info.st_size <= MAX_SOURCE_FILE_BYTES, f"source file exceeds the fixed 1 GiB limit: {relative_name}")
                    included_file_bytes += info.st_size
                    require(included_file_bytes <= MAX_SOURCE_TREE_BYTES, "source tree exceeds the fixed 4 GiB aggregate file-byte limit")
                    result.append((child, False))
        except OSError as exc:
            raise_walk_error(exc)
    return sorted(
        result,
        key=lambda item: item[0].relative_to(root_resolved).as_posix() + ("/" if item[1] else ""),
    )


def tree_digest(root: Path, *, exclude_runtime_root_files: bool = False) -> tuple[str, list[tuple[str, str, int, bool]]]:
    root_resolved = root.resolve(strict=True)
    records: list[tuple[str, str, int, bool]] = []
    digest = hashlib.sha256()
    source_bytes_read = [0]
    for path, is_directory in included_source_tree_entries(root_resolved, exclude_runtime_root_files=exclude_runtime_root_files):
        relative = path.relative_to(root_resolved).as_posix() + ("/" if is_directory else "")
        info = path.stat(follow_symlinks=False)
        require(stat.S_ISDIR(info.st_mode) if is_directory else stat.S_ISREG(info.st_mode), f"source entry changed type: {relative}")
        entry_hash = "DIRECTORY" if is_directory else file_sha256(
            path,
            max_bytes=MAX_SOURCE_FILE_BYTES,
            aggregate_bytes_read=source_bytes_read,
        )
        mode = stat.S_IMODE(info.st_mode) & 0o777
        records.append((relative, entry_hash, mode, is_directory))
        digest.update(relative.encode("utf-8") + b"\0" + entry_hash.encode("ascii") + b"\0" + oct(mode).encode("ascii") + b"\n")
    return digest.hexdigest(), records


def copy_source_tree(source: Path, target: Path, records: list[tuple[str, str, int, bool]]) -> None:
    directory_modes: list[tuple[Path, int, str]] = []
    total_bytes_copied = 0
    for relative, expected_hash, mode, is_directory in records:
        clean_relative = relative[:-1] if is_directory else relative
        src = source / clean_relative
        dest = target / clean_relative
        if is_directory:
            require(expected_hash == "DIRECTORY", f"invalid directory snapshot record: {relative}")
            require(not src.is_symlink(), f"source directory changed to a symlink during copy: {relative}")
            source_info = src.stat(follow_symlinks=False)
            require(stat.S_ISDIR(source_info.st_mode), f"source directory changed type during copy: {relative}")
            require(stat.S_IMODE(source_info.st_mode) & 0o777 == mode, f"source directory permissions changed during copy: {relative}")
            if not dest.exists():
                dest.mkdir(parents=True, mode=0o700)
            require(dest.is_dir() and not dest.is_symlink(), f"isolated directory path is unsafe: {relative}")
            os.chmod(dest, 0o700)
            directory_modes.append((dest, mode, relative))
            continue
        dest.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
        require(not src.is_symlink(), f"source changed to a symlink: {relative}")
        before_info = src.stat(follow_symlinks=False)
        require(stat.S_ISREG(before_info.st_mode), f"source file changed type during copy: {relative}")
        require(stat.S_IMODE(before_info.st_mode) & 0o777 == mode, f"source file permissions changed during copy: {relative}")
        flags = os.O_RDONLY
        if hasattr(os, "O_NOFOLLOW"):
            flags |= os.O_NOFOLLOW
        source_fd = os.open(src, flags)
        try:
            opened_info = os.fstat(source_fd)
            require(
                stat.S_ISREG(opened_info.st_mode)
                and (opened_info.st_dev, opened_info.st_ino) == (before_info.st_dev, before_info.st_ino),
                f"source file changed while opening for copy: {relative}",
            )
            require(stat.S_IMODE(opened_info.st_mode) & 0o777 == mode, f"opened source file permissions differ from snapshot: {relative}")
            copied_digest = hashlib.sha256()
            file_bytes_copied = 0
            with os.fdopen(source_fd, "rb", closefd=False) as input_handle, dest.open("xb") as output_handle:
                while True:
                    read_limit = min(
                        IO_CHUNK_BYTES,
                        MAX_SOURCE_FILE_BYTES - file_bytes_copied + 1,
                        MAX_SOURCE_TREE_BYTES - total_bytes_copied + 1,
                    )
                    chunk = input_handle.read(read_limit)
                    if not chunk:
                        break
                    file_bytes_copied += len(chunk)
                    total_bytes_copied += len(chunk)
                    require(file_bytes_copied <= MAX_SOURCE_FILE_BYTES, f"source file grew beyond the fixed 1 GiB copy limit: {relative}")
                    require(total_bytes_copied <= MAX_SOURCE_TREE_BYTES, "source tree grew beyond the fixed 4 GiB aggregate copy limit")
                    copied_digest.update(chunk)
                    output_handle.write(chunk)
            require(copied_digest.hexdigest() == expected_hash, f"source changed during copy: {relative}")
        finally:
            os.close(source_fd)
        os.chmod(dest, mode)
    # Apply source directory modes after all files are copied, deepest first.
    for path, mode, relative in sorted(directory_modes, key=lambda item: len(item[0].parts), reverse=True):
        current = path.stat(follow_symlinks=False)
        require(stat.S_ISDIR(current.st_mode), f"isolated directory changed type before mode restore: {relative}")
        os.chmod(path, mode)


def dotenv_template_keys(path: Path) -> list[str]:
    require(not path.is_symlink() and path.is_file(), ".env.example must be a regular repository file")
    raw, _ = read_regular_file_no_follow(path, ".env.example", MAX_CONFIG_BYTES)
    try:
        source_lines = raw.decode("utf-8").splitlines()
    except UnicodeError as exc:
        raise RunnerBlocked(f".env.example cannot be read: {exc.__class__.__name__}") from None
    keys: list[str] = []
    for number, line in enumerate(source_lines, start=1):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        require("=" in line, f".env.example line {number} is not a literal key/value assignment")
        key = line.split("=", 1)[0].strip()
        require(bool(re.fullmatch(r"[A-Z_][A-Z0-9_]*", key)), f".env.example line {number} has an invalid key")
        require(key not in keys, f".env.example contains a duplicate key: {key}")
        keys.append(key)
    return keys


def write_private_env(path: Path, env: dict[str, str]) -> None:
    lines: list[str] = []
    for key, value in sorted(env.items()):
        require(bool(re.fullmatch(r"[A-Z_][A-Z0-9_]*", key)), "generated .env has an invalid key")
        require(isinstance(value, str) and bool(re.fullmatch(r"[A-Za-z0-9_./:@%+?,=\-]*", value)), f"generated .env value cannot be represented safely in both shell and literal parsers: {key}")
        lines.append(f"{key}={value}")
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    fd = os.open(path, flags, 0o600)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as handle:
            handle.write("\n".join(lines) + "\n")
        os.chmod(path, 0o400)
    except Exception:
        try:
            os.close(fd)
        except OSError:
            pass
        raise


def validate_cargo_config(root: Path) -> None:
    config_dir = root / ".cargo"
    require(not config_dir.is_symlink(), "project Cargo config directory must not be a symlink")
    require(config_dir.is_dir(), "project Cargo config path must be a directory")
    candidates = [config_dir / "config.toml", config_dir / "config"]
    found = [path for path in candidates if path.exists()]
    require(len(found) == 1, "Cargo tests require exactly one pinned project Cargo config file")
    path = found[0]
    require(not path.is_symlink(), "project Cargo config file must not be a symlink")
    raw, _ = read_regular_file_no_follow(path, "project Cargo config", MAX_CONFIG_BYTES)
    try:
        data = tomllib.loads(raw.decode("utf-8"))
    except (UnicodeError, tomllib.TOMLDecodeError) as exc:
        raise RunnerBlocked(f"project Cargo config is invalid: {exc.__class__.__name__}") from None
    require(isinstance(data, dict), "project Cargo config must be a TOML table")
    require(set(data).issubset({"source", "env"}), "project Cargo config contains an unreviewed target, alias, build, or runner override")
    source = data.get("source")
    require(isinstance(source, dict) and set(source) == {"crates-io", "vendored-sources"}, "Cargo tests require the canonical vendored source mapping")
    crates_io = source.get("crates-io")
    vendored = source.get("vendored-sources")
    require(isinstance(crates_io, dict) and crates_io == {"replace-with": "vendored-sources"}, "Cargo crates.io source must use the canonical vendor replacement")
    require(isinstance(vendored, dict) and set(vendored) == {"directory"} and vendored.get("directory") == "vendor", "Cargo vendor directory must be the repository-local vendor tree")
    vendor_dir = root / "vendor"
    require(vendor_dir.is_dir() and not vendor_dir.is_symlink(), "canonical Cargo vendor directory is missing or unsafe")
    env_settings = data.get("env", {})
    require(isinstance(env_settings, dict), "Cargo env setting must be a table")
    require(set(env_settings).issubset({"ORT_LIB_LOCATION"}), "Cargo config env may define only the repository-relative ORT_LIB_LOCATION path in runner v1")
    blocked_prefixes = ("AMI_", "AMAI_", "PG", "CARGO_HOME", "CARGO_TARGET_DIR", "RUSTUP_HOME", "TMPDIR", "HOME", "XDG_")
    for key, value in env_settings.items():
        require(isinstance(key, str) and not key.startswith(blocked_prefixes), f"Cargo config attempts to override a protected runner environment key: {key}")
        if isinstance(value, dict):
            require(set(value).issubset({"value", "relative", "force"}), f"Cargo env entry has unsupported fields: {key}")
            require(all(field not in value or type(value[field]) is bool for field in ("relative", "force")), f"Cargo env relative/force flags must be booleans: {key}")
            actual = value.get("value")
            require(isinstance(actual, str), f"Cargo env entry must have a string value: {key}")
            if value.get("relative", False):
                candidate = Path(actual)
                require(not candidate.is_absolute() and ".." not in candidate.parts, f"Cargo env relative path escapes the repository: {key}")
                resolved = (root / candidate).resolve(strict=False)
                require(resolved == root or root in resolved.parents, f"Cargo env relative path escapes the repository: {key}")
        else:
            require(isinstance(value, str) and not any(char in value for char in "\x00\r\n"), f"Cargo env value is malformed: {key}")


def canonical_json_bytes(value: Any) -> bytes:
    try:
        return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False).encode("utf-8")
    except (TypeError, ValueError, UnicodeError) as exc:
        raise RunnerBlocked(f"approval payload is not canonical JSON: {exc.__class__.__name__}") from None


def entry_scope_digest(entry_name: str, entry: dict[str, Any]) -> str:
    payload = {
        key: value
        for key, value in entry.items()
        if key not in {"authorization", "scope_sha256"} and not key.startswith("_")
    }
    payload["entry_name"] = entry_name
    return hashlib.sha256(canonical_json_bytes(payload)).hexdigest()


def canonical_runner_phase_plan(execute_timeout_seconds: int) -> list[dict[str, Any]]:
    """The only lifecycle plan currently implemented by the parent runner.

    It supports network-free entries only. The operation identifiers are internal
    fixed operations, never shell command strings or caller-selected cleanup targets.
    """
    plan = [
        {
            "name": "setup",
            "operation_id": "runner.prepare-private-scratch.v1",
            "timeout_seconds": 300,
            "capability": "private-scratch-only",
            "resources": ["source-snapshot", "manifest-copy", "private-env", "bounded-tmpfs-plan", "synthetic-git"],
            "expected_side_effects": ["write-only-run-owned-scratch"],
            "postconditions": ["source-hash-matches", "manifest-hash-matches", "runtime-paths-are-run-owned"],
        },
        {
            "name": "execute",
            "operation_id": "runner.bubblewrap-network-none.v1",
            "timeout_seconds": execute_timeout_seconds,
            "capability": "network-none-and-read-only-source",
            "resources": ["private-mount-namespace", "private-network-namespace", "private-pid-namespace", "read-only-source", "read-only-toolchain-if-cargo", "kernel-byte-and-inode-limited-private-tmpfs", "kernel-bounded-auxiliary-tmpfs", "delegated-cgroup-v2-memory-and-pids", "authenticated-supervisor-channel"],
            "expected_side_effects": ["no-host-filesystem-write", "no-network-access", "no-service-access"],
            "postconditions": ["namespace-inodes-differ", "mount-allowlist-matches", "no-default-route", "rlimits-enforced", "tmpfs-byte-limits-enforced", "tmpfs-inode-limits-enforced", "temporary-mount-capabilities-dropped-before-child", "cgroup-memory-max-enforced", "cgroup-pids-max-enforced"],
        },
        {
            "name": "cleanup",
            "operation_id": "runner.reap-contained-process-tree.v1",
            "timeout_seconds": 30,
            "capability": "complete-pid-namespace-teardown",
            "resources": ["bubblewrap-process-group", "private-pid-namespace", "per-run-cgroup-v2", "run-owned-source-scratch", "private-env-file", "output-log", "HMAC-authenticated-supervisor-result"],
            "expected_side_effects": ["all-sandbox-processes-exited", "run-owned-temporaries-removed"],
            "postconditions": ["containment-empty", "cgroup-populated-zero", "cgroup-removed", "source-scratch-cleanup-complete", "runtime-tmpfs-cleanup-complete"],
        },
        {
            "name": "postcheck",
            "operation_id": "runner.verify-state-and-result.v1",
            "timeout_seconds": 60,
            "capability": "parent-observed-state-accounting",
            "resources": ["source-hash", "manifest-hash", "environment-hash", "result-json", "local-state-digests", "fixture-counts", "output-digest"],
            "expected_side_effects": ["no-undeclared-state-delta"],
            "postconditions": ["exact-result-counts", "state-digests-equal", "authorizations-reverified", "result-ready-for-atomic-persistence"],
        },
    ]
    for phase in plan:
        phase["scope_sha256"] = hashlib.sha256(canonical_json_bytes(phase)).hexdigest()
    return plan


def profile_target_digest(profile_raw: dict[str, Any]) -> str:
    # Exclude only the manifest pin; otherwise this would create a hash cycle.
    payload = json.loads(json.dumps(profile_raw, allow_nan=False))
    section = payload.get("profile")
    require(isinstance(section, dict) and isinstance(section.get("manifest_sha256"), str), "profile has no manifest pin")
    section.pop("manifest_sha256")
    return hashlib.sha256(canonical_json_bytes(payload)).hexdigest()


def require_root_owned_path_chain(path: Path, base: Path) -> None:
    """Reject replaceable parent directories for trust roots and system verifiers."""
    require(path.is_absolute() and base.is_absolute(), "trusted system path must be absolute")
    base_resolved = base.resolve(strict=True)
    verify_no_symlink_components(path, base_resolved)
    current = path
    while True:
        try:
            info = current.stat(follow_symlinks=False)
        except OSError as exc:
            raise RunnerBlocked(f"trusted system path is unavailable: {exc.__class__.__name__}") from None
        require(stat.S_ISDIR(info.st_mode) or current == path, "trusted system path contains a non-directory parent")
        require(info.st_uid == 0 and (stat.S_IMODE(info.st_mode) & 0o022) == 0, "trusted system path component is not root-owned and non-writable")
        if current == base_resolved:
            return
        parent = current.parent
        require(parent != current, "trusted system path escaped its root")
        current = parent


def approval_trust_index() -> dict[str, Any]:
    root = APPROVAL_TRUST_ROOT
    require_root_owned_path_chain(root, Path("/etc"))
    require(root.exists() and not root.is_symlink() and root.is_dir(), "root-owned approval trust store is missing; no entry may execute")
    root_info = root.stat(follow_symlinks=False)
    index_path = root / "index.toml"
    require(not index_path.is_symlink(), "approval trust index must not be a symlink")
    raw, index_info = read_regular_file_no_follow(index_path, "root-owned approval trust index", MAX_CONFIG_BYTES)
    require(index_info.st_uid == 0, "approval trust index must be root-owned")
    require((stat.S_IMODE(index_info.st_mode) & 0o022) == 0, "approval trust index is group/world writable")
    try:
        parsed = tomllib.loads(raw.decode("utf-8"))
    except (UnicodeError, tomllib.TOMLDecodeError) as exc:
        raise RunnerBlocked(f"approval trust index is unavailable or invalid: {exc.__class__.__name__}") from None
    require(
        isinstance(parsed, dict)
        and set(parsed) == {"schema_version", "keys"}
        and type(parsed.get("schema_version")) is int
        and parsed.get("schema_version") == 1
        and isinstance(parsed.get("keys"), dict)
        and bool(parsed["keys"]),
        "approval trust index schema is invalid",
    )
    allowed_roles = {"chief_architect", "security_gate", "owner"}
    public_names: set[str] = set()
    public_key_hashes: set[str] = set()
    trusted_roles: set[str] = set()
    for key_id, key_record in parsed["keys"].items():
        require(isinstance(key_id, str) and re.fullmatch(r"[A-Za-z0-9_.:@/-]{1,160}", key_id), "approval trust index has an invalid key ID")
        require(isinstance(key_record, dict) and set(key_record) == {"roles", "public_key"}, "approval trust index key record has unknown fields")
        roles = key_record.get("roles")
        public_name = key_record.get("public_key")
        require(isinstance(roles, list) and len(roles) == 1 and roles[0] in allowed_roles, "each approval key must be restricted to exactly one authority role")
        require(isinstance(public_name, str) and re.fullmatch(r"[A-Za-z0-9_.-]{1,100}\.pem", public_name), "approval trust index public-key filename is invalid")
        require(public_name not in public_names, "approval authority roles must not share the same public-key file")
        public_names.add(public_name)
        public_path = root / public_name
        require(not public_path.is_symlink(), "trusted public key must not be a symlink")
        try:
            key_bytes, key_info = read_regular_file_no_follow(public_path, "trusted public key", 16384)
            require(stat.S_ISREG(key_info.st_mode) and key_info.st_uid == 0, "trusted public key must be a root-owned regular file")
            require((stat.S_IMODE(key_info.st_mode) & 0o022) == 0, "trusted public key permissions are unsafe")
            require(key_bytes.startswith(b"-----BEGIN PUBLIC KEY-----"), "trusted key file must contain a public key, never private-key material")
            key_hash = hashlib.sha256(key_bytes).hexdigest()
        except OSError as exc:
            raise RunnerBlocked(f"trusted public key is unavailable: {exc.__class__.__name__}") from None
        require(key_hash not in public_key_hashes, "separate authority roles must use different public-key material")
        public_key_hashes.add(key_hash)
        trusted_roles.add(roles[0])
    require(allowed_roles.issubset(trusted_roles), "root trust index must configure distinct chief-architect, security-gate and owner key roles")
    return parsed["keys"]


def verify_trusted_signature(record: dict[str, Any], key_id: str, required_role: str) -> None:
    # The actual trust root is installed by the OS/security owner, not by a manifest
    # author or the project checkout. Missing trust keys fail closed.
    keys = approval_trust_index()
    key_record = keys.get(key_id)
    require(isinstance(key_record, dict) and set(key_record) == {"roles", "public_key"}, "approval key ID is not present or has unsupported fields in the root-owned trust index")
    roles = key_record.get("roles")
    public_name = key_record.get("public_key")
    require(isinstance(roles, list) and roles == [required_role], "approval signing key is not dedicated to the required authority role")
    require(isinstance(public_name, str) and re.fullmatch(r"[A-Za-z0-9_.-]{1,100}\.pem", public_name), "approval public-key filename is invalid")
    public_path = APPROVAL_TRUST_ROOT / public_name
    require_root_owned_path_chain(public_path, Path("/etc"))
    require(not public_path.is_symlink(), "approval public key must not be a symlink")
    try:
        public_info = public_path.stat(follow_symlinks=False)
        require(stat.S_ISREG(public_info.st_mode) and public_info.st_uid == 0, "approval public key must be a root-owned regular file")
        require((stat.S_IMODE(public_info.st_mode) & 0o022) == 0 and public_info.st_size <= 16384, "approval public key permissions/size are unsafe")
        openssl = Path("/usr/bin/openssl")
        require_root_owned_path_chain(openssl, Path("/usr"))
        require(openssl.is_file() and not openssl.is_symlink() and os.access(openssl, os.X_OK), "trusted OpenSSL verifier is unavailable")
        openssl_info = openssl.stat(follow_symlinks=False)
        require(stat.S_ISREG(openssl_info.st_mode) and openssl_info.st_uid == 0 and (stat.S_IMODE(openssl_info.st_mode) & 0o022) == 0, "OpenSSL verifier binary is not trusted root-owned code")
        signature_b64 = record.get("signature_b64")
        require(isinstance(signature_b64, str) and 1 <= len(signature_b64) <= 16384, "approval signature encoding is missing or oversized")
        signature = base64.b64decode(signature_b64, validate=True)
        require(1 <= len(signature) <= 8192, "approval signature length is invalid")
        signed_payload = {key: value for key, value in record.items() if key != "signature_b64"}
        payload = canonical_json_bytes(signed_payload)
        with tempfile.NamedTemporaryFile(prefix="amai-approval-", suffix=".sig", delete=False) as handle:
            signature_path = Path(handle.name)
            handle.write(signature)
            handle.flush()
            os.fchmod(handle.fileno(), 0o600)
        try:
            result = subprocess.run(
                [str(openssl), "dgst", "-sha256", "-verify", str(public_path), "-signature", str(signature_path)],
                input=payload,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                timeout=3,
                check=False,
                env={"PATH": "/usr/bin:/bin", "HOME": str(USER_HOME), "LANG": "C", "LC_ALL": "C"},
            )
            require(result.returncode == 0, "approval signature verification failed")
        finally:
            try:
                signature_path.unlink()
            except FileNotFoundError:
                pass
    except RunnerBlocked:
        raise
    except (OSError, subprocess.TimeoutExpired, ValueError, base64.binascii.Error) as exc:
        raise RunnerBlocked(f"approval signature could not be verified: {exc.__class__.__name__}") from None


def verify_approval_reference(
    root: Path,
    value: str,
    label: str,
    entry_name: str,
    scope_sha256: str,
    source_tree_sha256: str,
    profile_sha256: str,
) -> dict[str, str]:
    """Verify signed, scope-bound authorization evidence against an OS-owned trust root."""
    policy = {
        "chief_architect_acceptance": ("chief_architect_acceptance", "ACCEPT", "chief_architect"),
        "security_gate_reference": ("security_gate", "PASS", "security_gate"),
        "owner_authorization_reference": ("owner_authorization", "APPROVED", "owner"),
    }
    require(label in policy, "unknown approval class")
    expected_kind, expected_decision, expected_role = policy[label]
    match = re.fullmatch(r"workbench:([^#]+)#sha256=([0-9a-f]{64})", value)
    require(match is not None, f"{label} must use workbench:path#sha256=<64-hex>; approval records inside the source repo are forbidden")
    assert match is not None
    relative_text, expected_hash = match.groups()
    origin = "workbench"
    relative = Path(relative_text)
    require(
        relative.suffix == ".json"
        and not relative.is_absolute()
        and ".." not in relative.parts
        and bool(relative.parts)
        and relative.as_posix() == relative_text,
        f"{label} must reference a normalized, contained JSON approval record",
    )
    require(not WORKBENCH_ROOT.is_symlink(), "workbench root must not be a symlink")
    verify_no_symlink_components(WORKBENCH_ROOT, USER_HOME)
    base = WORKBENCH_ROOT.resolve(strict=True)
    candidate = base / relative
    verify_no_symlink_components(candidate, base)
    require(not candidate.is_symlink(), f"{label} evidence file must not be a symlink")
    raw, _ = read_regular_file_no_follow(
        candidate, f"{label} evidence", MAX_APPROVAL_BYTES, require_current_owner=True
    )
    actual_hash = hashlib.sha256(raw).hexdigest()
    require(actual_hash == expected_hash, f"{label} evidence hash does not match the authorization manifest")
    try:
        record = json.loads(raw.decode("utf-8"))
    except (UnicodeError, json.JSONDecodeError):
        raise RunnerBlocked(f"{label} approval record is not valid UTF-8 JSON") from None
    require(isinstance(record, dict), f"{label} approval record must be a JSON object")
    require(canonical_json_bytes(record) == raw, f"{label} approval record must use canonical JSON encoding without duplicate keys")
    base_fields = {
        "schema_version", "record_id", "kind", "decision", "entry_name", "scope_sha256",
        "source_tree_sha256", "profile_target_sha256", "issued_at", "expires_at",
        "issuer_id", "issuer_role", "key_id", "signature_b64",
    }
    gate_fields = {
        "gate_provider_id", "gate_session_id", "gate_decision_id", "gate_phase",
        "gate_participant_ids", "gate_provider_receipt_id",
    }
    expected_fields = base_fields | (gate_fields if expected_kind == "security_gate" else set())
    require(isinstance(record, dict) and set(record) == expected_fields, f"{label} approval record has missing or unsupported fields")
    require(type(record.get("schema_version")) is int and record.get("schema_version") == 1 and record.get("kind") == expected_kind, f"{label} approval record kind/schema does not match")
    require(record.get("decision") == expected_decision and record.get("issuer_role") == expected_role, f"{label} approval decision/issuer role is not approved")
    require(record.get("entry_name") == entry_name, f"{label} approval is for a different entrypoint")
    require(record.get("scope_sha256") == scope_sha256, f"{label} approval is for a different command/scope")
    require(record.get("source_tree_sha256") == source_tree_sha256, f"{label} approval is for a different source revision")
    require(record.get("profile_target_sha256") == profile_sha256, f"{label} approval is for a different disposable profile")
    for field in ("record_id", "issuer_id", "key_id"):
        require(isinstance(record.get(field), str) and re.fullmatch(r"[A-Za-z0-9_.:@/-]{1,160}", record[field]), f"{label} approval has an invalid {field}")
    require(isinstance(record.get("signature_b64"), str) and 1 <= len(record["signature_b64"]) <= 16384, f"{label} approval signature is missing or oversized")
    if expected_kind == "security_gate":
        receipt_fields = ("gate_provider_id", "gate_session_id", "gate_decision_id", "gate_provider_receipt_id")
        require(
            all(
                isinstance(record.get(field), str)
                and re.fullmatch(r"[A-Za-z0-9_.:@/-]{1,200}", record[field])
                for field in receipt_fields
            ),
            "security gate evidence lacks a valid provider/session/decision receipt",
        )
        require(
            isinstance(record.get("gate_phase"), int)
            and not isinstance(record["gate_phase"], bool)
            and record["gate_phase"] in {2, 3},
            "security gate phase must be 2 or 3",
        )
        participants = record.get("gate_participant_ids")
        require(
            isinstance(participants, list)
            and len(participants) >= 2
            and all(isinstance(item, str) and re.fullmatch(r"[A-Za-z0-9_.:@/-]{1,160}", item) for item in participants)
            and len(set(participants)) == len(participants),
            "security gate evidence must name at least two unique participating specialists",
        )
    try:
        issued = dt.datetime.fromisoformat(str(record["issued_at"]).replace("Z", "+00:00"))
        expires = dt.datetime.fromisoformat(str(record["expires_at"]).replace("Z", "+00:00"))
    except (TypeError, ValueError):
        raise RunnerBlocked(f"{label} approval timestamps are invalid") from None
    require(issued.tzinfo is not None and expires.tzinfo is not None, f"{label} approval timestamps must include a timezone")
    now = dt.datetime.now(dt.timezone.utc)
    issued = issued.astimezone(dt.timezone.utc)
    expires = expires.astimezone(dt.timezone.utc)
    require(issued <= now + dt.timedelta(minutes=5), f"{label} approval timestamp is in the future")
    require(now - issued <= dt.timedelta(hours=24), f"{label} approval is stale; maximum age is 24 hours")
    require(now < expires <= issued + dt.timedelta(hours=24), f"{label} approval is expired or has an excessive validity period")
    verify_trusted_signature(record, str(record["key_id"]), expected_role)
    return {
        "origin": origin,
        "path": relative.as_posix(),
        "sha256": actual_hash,
        "record_id": record["record_id"],
        "key_id": record["key_id"],
        "decision": expected_decision,
    }


def verify_entry(
    root: Path,
    entry_name: str,
    manifest: dict[str, Any],
    expected_kind: str | None = None,
    expected_profile_name: str | None = None,
    profile_sha256: str | None = None,
) -> dict[str, Any]:
    require(isinstance(manifest, dict) and set(manifest) == {"schema_version", "entrypoints"}, "proof manifest has unknown or missing top-level fields")
    require(type(manifest.get("schema_version")) is int and manifest.get("schema_version") == SCHEMA_VERSION, "proof manifest schema version is unsupported")
    entries = manifest.get("entrypoints")
    require(isinstance(entries, dict) and entries, "proof manifest has no registered entrypoints; all execution remains blocked")
    entry = entries.get(entry_name)
    require(isinstance(entry, dict), "entrypoint is not registered in the canonical manifest")
    require(entry.get("enabled") is True, "entrypoint is not explicitly enabled")
    require(is_safe_name(entry_name), "manifest entry name is invalid")
    kind = entry.get("kind")
    require(kind in {"cargo_test", "proof_script"}, "entrypoint kind is not supported")
    shared_fields = {
        "enabled", "source_tree_sha256", "profile_name", "scope_sha256", "authorization",
        "argv", "kind", "phase", "side_effects", "env_keys", "timeout_seconds",
        "network_profile", "sandbox_limits", "phase_plan",
    }
    kind_fields = {"expected_test_names"} if kind == "cargo_test" else {
        "result_parser", "expected_count", "fixture_tables", "expected_fixture_delta",
    }
    require(set(entry) == shared_fields | kind_fields, "entrypoint contains unknown or missing fields")
    require(isinstance(expected_profile_name, str) and is_safe_name(expected_profile_name), "expected private profile name is invalid")
    require(isinstance(profile_sha256, str) and re.fullmatch(r"[0-9a-f]{64}", profile_sha256), "private profile hash is missing")
    require(entry.get("profile_name") == expected_profile_name, "entrypoint is bound to a different private profile")
    source_hash = entry.get("source_tree_sha256")
    require(isinstance(source_hash, str) and re.fullmatch(r"[0-9a-f]{64}", source_hash), "entrypoint lacks an exact source-tree SHA-256")
    scope_hash = entry.get("scope_sha256")
    require(isinstance(scope_hash, str) and re.fullmatch(r"[0-9a-f]{64}", scope_hash), "entrypoint lacks an exact scope SHA-256")
    require(scope_hash == entry_scope_digest(entry_name, entry), "entrypoint scope SHA-256 does not match its command/side-effect declaration")

    auth = entry.get("authorization")
    require(isinstance(auth, dict) and set(auth) == {"chief_architect_acceptance", "security_gate_reference", "owner_authorization_reference"}, "entrypoint has no exact authorization record")
    verified_authorizations: dict[str, dict[str, str]] = {}
    for field in ("chief_architect_acceptance", "security_gate_reference", "owner_authorization_reference"):
        value = auth.get(field)
        require(isinstance(value, str) and value.strip() and len(value) <= 768 and not any(char in value for char in "\x00\r\n"), f"entrypoint has no valid {field}")
        verified_authorizations[field] = verify_approval_reference(
            root, value, field, entry_name, scope_hash, source_hash, profile_sha256
        )
    entry["_verified_authorizations"] = verified_authorizations
    argv = entry.get("argv")
    require(isinstance(argv, list) and argv and all(isinstance(value, str) and value and "\x00" not in value and "\n" not in value for value in argv), "entrypoint argv must be a fixed string array")
    if expected_kind is not None:
        require(kind == expected_kind, "entrypoint kind does not match the wrapper used")
    if kind == "cargo_test":
        require(argv[0] == "cargo" and len(argv) in {3, 4} and argv[1] == "test" and argv[2] == "--lib", "Cargo entrypoint must be exactly 'cargo test --lib [one-test-filter]'")
        if len(argv) == 4:
            require(bool(re.fullmatch(r"[A-Za-z0-9_:.-]{1,160}", argv[3])), "Cargo test filter contains unsupported characters")
        expected_test_names = entry.get("expected_test_names")
        require(isinstance(expected_test_names, list) and expected_test_names and len(expected_test_names) <= 10000, "cargo entrypoint must enumerate 1-10000 exact expected test names")
        require(all(isinstance(name, str) and name and len(name) <= 256 and not any(char in name for char in "\x00\r\n") for name in expected_test_names), "expected test names must be non-empty bounded plain strings")
        require(len(set(expected_test_names)) == len(expected_test_names), "expected test names must be unique")
    else:
        require(len(argv) == 1, "runner v1 proof scripts receive no positional arguments; inputs must be fixed by approved environment/config")
        script = Path(argv[0])
        require(not script.is_absolute() and ".." not in script.parts and script.as_posix().startswith("scripts/") and script.suffix == ".sh", "proof entrypoint must be a fixed repository-relative script under scripts/")
        require(script.as_posix() not in {"scripts/test_isolated.sh", "scripts/proof_isolated.sh", "scripts/canonical_proof_runner.py"}, "wrapper recursion is not allowed")
        require(entry.get("result_parser") == "proof_json", "proof script must emit the canonical JSON result manifest")
        require(type(entry.get("expected_count")) is int and 1 <= entry["expected_count"] <= 10000, "proof script must declare an integer expected result count from 1 to 10000")
    phase = entry.get("phase")
    require(phase == "execute", "manifest command phase must be execute; parent-owned setup/execute/cleanup/postcheck is separately bound by phase_plan")
    side_effects = entry.get("side_effects")
    expected_side_effect_keys = {"postgres", "qdrant", "s3", "nats", "local_state", "schema_changes", "starts_services", "external_network"}
    require(isinstance(side_effects, dict) and set(side_effects) == expected_side_effect_keys, "entrypoint must declare every supported side-effect class")
    require(all(isinstance(value, bool) for value in side_effects.values()), "entrypoint side-effect declarations must be booleans")
    require(side_effects["external_network"] is False, "external network access is never an approved runner target")
    require(side_effects["starts_services"] is False, "service/container start must use a separate reviewed setup mechanism")
    require(side_effects["local_state"] is False, "runner v1 requires .amai/home/tmp state to remain unchanged; local_state side effects are unsupported")
    require(
        all(side_effects[key] is False for key in ("qdrant", "s3", "nats")),
        "runner v1 cannot independently snapshot and clean Qdrant/S3/NATS state; stateful entries for these services remain blocked",
    )
    if phase == "execute":
        require(side_effects["schema_changes"] is False, "schema/bootstrap changes must be a separate setup phase")
    require(entry.get("network_profile") == "none", "runner v1 supports only network_profile='none'; service-backed entries remain blocked")
    require(
        not any(side_effects[key] for key in ("postgres", "qdrant", "s3", "nats")),
        "network_profile='none' cannot declare PostgreSQL/Qdrant/S3/NATS access; service-backed entries remain blocked until an isolated disposable-services backend exists",
    )
    if kind == "cargo_test":
        require(not any(side_effects[key] for key in ("postgres", "qdrant", "s3", "nats", "local_state", "schema_changes", "starts_services", "external_network")), "Cargo test entrypoints are restricted to pure tests; DB-backed/stateful checks require a reviewed proof-script entry")
        entry["_validated_fixture_tables"] = []
        entry["_validated_fixture_delta"] = {}
    else:
        fixture_tables = entry.get("fixture_tables")
        fixture_delta = entry.get("expected_fixture_delta")
        require(isinstance(fixture_tables, list) and all(isinstance(name, str) and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*\.[A-Za-z_][A-Za-z0-9_]*", name) for name in fixture_tables), "proof entrypoint must declare an exact list of schema-qualified fixture tables")
        require(len(fixture_tables) <= 64, "runner v1 fixture-table inventory is limited to 64 tables")
        require(len(set(fixture_tables)) == len(fixture_tables), "fixture table inventory contains duplicates")
        require(all(len(name.split(".", 1)[0]) <= 63 and len(name.split(".", 1)[1]) <= 63 for name in fixture_tables), "PostgreSQL fixture schema/table identifiers exceed the 63-character limit")
        require(isinstance(fixture_delta, dict), "proof entrypoint must declare exact expected_fixture_delta, even when empty")
        require(set(fixture_delta) == set(fixture_tables), "expected fixture delta keys must exactly match fixture_tables")
        require(all(isinstance(value, int) and not isinstance(value, bool) and value == 0 for value in fixture_delta.values()), "runner v1 requires zero net row-count delta for every fixture table after cleanup")
        require(not fixture_tables or side_effects["postgres"], "fixture table inventory requires declared PostgreSQL access")
        require(not side_effects["postgres"] or bool(fixture_tables), "PostgreSQL-using proof entrypoints must enumerate tables for before/after counts")
        entry["_validated_fixture_tables"] = fixture_tables
        entry["_validated_fixture_delta"] = fixture_delta
    env_keys = entry.get("env_keys")
    require(isinstance(env_keys, list) and all(isinstance(key, str) for key in env_keys), "entrypoint env_keys must be an array")
    require(len(set(env_keys)) == len(env_keys), "entrypoint env_keys must not contain duplicates")
    require(set(env_keys).issubset(set(CORE_ENV_KEYS) | SAFE_EXTRA_ENV_KEYS), "entrypoint requests an environment key outside the approved allowlist")
    require(not (set(env_keys) & FORBIDDEN_ENV_KEYS), "entrypoint requests a forbidden runner-control variable")
    timeout_s = entry.get("timeout_seconds")
    require(type(timeout_s) is int and 1 <= timeout_s <= 3600, "entrypoint must specify an integer timeout between 1 and 3600 seconds")
    phase_plan = entry.get("phase_plan")
    require(
        isinstance(phase_plan, list) and phase_plan == canonical_runner_phase_plan(timeout_s),
        "entrypoint phase_plan must exactly match the signed parent-owned setup/execute/cleanup/postcheck operations",
    )
    sandbox_limits = entry.get("sandbox_limits")
    require(
        isinstance(sandbox_limits, dict)
        and set(sandbox_limits) == {"cpu_seconds", "address_space_bytes", "process_count", "file_size_bytes", "open_files", "scratch_bytes", "scratch_entries", "memory_max_bytes"},
        "entrypoint must provide the exact bounded sandbox_limits table",
    )
    require(type(sandbox_limits["cpu_seconds"]) is int and 1 <= sandbox_limits["cpu_seconds"] <= timeout_s, "sandbox CPU limit must be within the entry timeout")
    require(type(sandbox_limits["address_space_bytes"]) is int and 536_870_912 <= sandbox_limits["address_space_bytes"] <= 68_719_476_736, "sandbox address-space limit must be between 512 MiB and 64 GiB")
    require(type(sandbox_limits["process_count"]) is int and 16 <= sandbox_limits["process_count"] <= 512, "sandbox process limit must be between 16 and 512")
    require(type(sandbox_limits["file_size_bytes"]) is int and 1_048_576 <= sandbox_limits["file_size_bytes"] <= 1_073_741_824, "sandbox file-size limit must be between 1 MiB and 1 GiB")
    require(type(sandbox_limits["open_files"]) is int and 32 <= sandbox_limits["open_files"] <= 4096, "sandbox open-file limit must be between 32 and 4096")
    require(type(sandbox_limits["memory_max_bytes"]) is int and 536_870_912 <= sandbox_limits["memory_max_bytes"] <= 68_719_476_736, "sandbox cgroup memory.max must be between 512 MiB and 64 GiB")
    require(type(sandbox_limits["scratch_bytes"]) is int and 16_777_216 <= sandbox_limits["scratch_bytes"] <= 8_589_934_592, "sandbox writable scratch budget must be between 16 MiB and 8 GiB")
    page_size = os.sysconf("SC_PAGE_SIZE")
    require(type(page_size) is int and page_size > 0, "host page size is unavailable for scratch-limit validation")
    require(sandbox_limits["scratch_bytes"] % page_size == 0, "sandbox writable scratch budget must be page-aligned before any sandbox resources are created")
    require(type(sandbox_limits["scratch_entries"]) is int and 100 <= sandbox_limits["scratch_entries"] <= 100_000, "sandbox writable scratch entry budget must be between 100 and 100000")
    entry["_validated_sandbox_limits"] = dict(sandbox_limits)
    return entry


def reverify_entry_authorizations(
    root: Path,
    entry_name: str,
    entry: dict[str, Any],
    profile_targets_sha256: str,
) -> dict[str, dict[str, str]]:
    """Recheck signed evidence and the root-owned trust store at the execution boundary."""
    auth = entry.get("authorization")
    require(isinstance(auth, dict), "entrypoint authorization record disappeared")
    scope_hash = str(entry["scope_sha256"])
    source_hash = str(entry["source_tree_sha256"])
    current: dict[str, dict[str, str]] = {}
    for field in ("chief_architect_acceptance", "security_gate_reference", "owner_authorization_reference"):
        value = auth.get(field)
        require(isinstance(value, str), f"{field} authorization reference disappeared")
        current[field] = verify_approval_reference(
            root, value, field, entry_name, scope_hash, source_hash, profile_targets_sha256
        )
    require(
        current == entry.get("_verified_authorizations"),
        "signed approval evidence or trusted-key state changed during the run",
    )
    return current


def prepare_cargo_home(destination: Path) -> None:
    # A private empty Cargo home plus the mandatory repository-local vendored source
    # is the only supported offline v1 configuration. Never copy large/user-sensitive
    # host Cargo caches into the run workspace.
    ensure_private_directory(destination, "per-run Cargo home")


def resolve_rustup_toolchain(root: Path, expected_channel: str) -> str:
    """Resolve only the profile-approved installed toolchain; never trust Rustup's mutable default."""
    channel: str | None = None
    toml_path = root / "rust-toolchain.toml"
    legacy_path = root / "rust-toolchain"
    if toml_path.exists():
        require(not toml_path.is_symlink(), "rust-toolchain.toml must not be a symlink")
        toml_info = toml_path.stat(follow_symlinks=False)
        require(stat.S_ISREG(toml_info.st_mode) and toml_info.st_size <= MAX_CONFIG_BYTES, "rust-toolchain.toml is not a bounded regular file")
        try:
            raw, _ = read_regular_file_no_follow(toml_path, "rust-toolchain.toml", MAX_CONFIG_BYTES)
            config = tomllib.loads(raw.decode("utf-8"))
            toolchain = config.get("toolchain")
            require(isinstance(toolchain, dict), "rust-toolchain.toml lacks [toolchain]")
            channel = toolchain.get("channel")
        except (OSError, UnicodeError, tomllib.TOMLDecodeError) as exc:
            raise RunnerBlocked(f"rust-toolchain.toml is invalid: {exc.__class__.__name__}") from None
    elif legacy_path.exists():
        require(not legacy_path.is_symlink(), "rust-toolchain must not be a symlink")
        legacy_info = legacy_path.stat(follow_symlinks=False)
        require(stat.S_ISREG(legacy_info.st_mode) and legacy_info.st_size <= MAX_CONFIG_BYTES, "rust-toolchain is not a bounded regular file")
        try:
            raw, _ = read_regular_file_no_follow(legacy_path, "rust-toolchain", MAX_CONFIG_BYTES)
            channel = raw.decode("utf-8").splitlines()[0].strip()
        except (OSError, UnicodeError, IndexError):
            raise RunnerBlocked("rust-toolchain is empty or unreadable") from None
    else:
        channel = expected_channel
    require(isinstance(channel, str) and bool(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.+-]{0,127}", channel)), "Rust toolchain name is missing or malformed")
    require(channel == expected_channel, "repository-pinned Rust toolchain channel differs from the signed private-profile pin")
    rustup_root = USER_HOME / ".rustup"
    toolchains_root = rustup_root / "toolchains"
    require(toolchains_root.is_dir() and not toolchains_root.is_symlink(), "installed Rustup toolchains directory is missing or unsafe")
    direct = toolchains_root / channel
    if direct.is_dir() and not direct.is_symlink():
        return channel
    candidates = sorted(
        item.name for item in toolchains_root.iterdir()
        if item.is_dir() and not item.is_symlink() and item.name.startswith(channel + "-")
    )
    require(len(candidates) == 1, "requested Rust toolchain is not already installed uniquely; network/toolchain installation is forbidden")
    return candidates[0]


def make_scratch_env(
    source_env: dict[str, str],
    entry: dict[str, Any],
    profile: dict[str, Any],
    scratch: Path,
    cargo_path: str | None,
    db_targets: dict[str, Any],
    rust_toolchain: str | None,
) -> dict[str, str]:
    allow = set(CORE_ENV_KEYS) | set(entry.get("env_keys", []))
    child = {key: source_env[key] for key in allow if key in source_env}
    # Never propagate application credentials or endpoint values; use only test-profile values.
    child.pop("AMI_QDRANT_API_KEY", None)
    child.pop("AMAI_TEST_ISOLATED_LOCK_HELD", None)
    child.pop("AMAI_PROOF_RUNNER_LOCK_FD", None)
    child.pop("AMAI_PROOF_RUNNER_BUILD_LOCK_FD", None)
    child.pop("AMAI_ISOLATED_PROOF", None)
    child["RUST_TEST_THREADS"] = "1"
    child["CARGO_NET_OFFLINE"] = "true"
    child["HOME"] = "/run/amai/writable/home"
    child["TMPDIR"] = "/run/amai/writable/tmp"
    child["XDG_CONFIG_HOME"] = "/run/amai/writable/home/.config"
    child["XDG_CACHE_HOME"] = "/run/amai/writable/home/.cache"
    child["CARGO_TARGET_DIR"] = "/run/amai/writable/target"
    child["AMI_STACK_NAME"] = "amai-test"
    side_effects = entry["side_effects"]
    if side_effects["postgres"]:
        child["AMI_PG_HOST"] = profile["postgres"]["host"]
        child["AMI_PG_PORT"] = str(profile["postgres"]["port"])
        child["AMI_PG_DB"] = profile["postgres"]["database"]
        # Never expose the database-owner/admin credential to a child process. The
        # parent retains it solely for read-only identity checks and fixture-count snapshots.
        child["AMI_PG_USER"] = profile["postgres"]["app_role"]
        child["AMI_PG_PASSWORD"] = profile["postgres"]["app_password"]
        child["AMI_POSTGRES_DSN"] = db_targets["app_dsn"]
        child["AMI_APP_POSTGRES_DSN"] = db_targets["app_dsn"]
        child["AMI_APP_DB_USER"] = db_targets["app"]["user"]
        child["AMI_APP_DB_PASSWORD"] = db_targets["app"]["password"]
    else:
        # False means no usable DB capability is passed to the child. The parent may
        # still use its private admin DSN for approved read-only preflight/accounting.
        disabled_dsn = "postgresql://amai_disabled:disabled@127.0.0.1:1/amai_test"
        child["AMI_PG_HOST"] = "127.0.0.1"
        child["AMI_PG_PORT"] = "1"
        child["AMI_PG_DB"] = "amai_test"
        child["AMI_PG_USER"] = "amai_disabled"
        child["AMI_PG_PASSWORD"] = "disabled"
        child["AMI_POSTGRES_DSN"] = disabled_dsn
        child["AMI_APP_POSTGRES_DSN"] = disabled_dsn
        child["AMI_APP_DB_USER"] = "amai_disabled"
        child["AMI_APP_DB_PASSWORD"] = "disabled"
    if side_effects["qdrant"]:
        child["AMI_QDRANT_HTTP_URL"] = profile["qdrant"]["http_url"]
        child["AMI_QDRANT_URL"] = profile["qdrant"]["grpc_url"]
        child["AMI_BENCHMARK_QDRANT_HTTP_URL"] = profile["qdrant"]["http_url"]
        child["AMI_BENCHMARK_QDRANT_COLLECTION_CODE"] = profile["qdrant"]["collection_code"]
        child["AMI_QDRANT_COLLECTION_CODE"] = profile["qdrant"]["collection_code"]
        child["AMI_QDRANT_ALIAS_CODE"] = profile["qdrant"]["alias_code"]
        child["AMI_QDRANT_COLLECTION_MEMORY"] = profile["qdrant"]["collection_memory"]
        child["AMI_QDRANT_ALIAS_MEMORY"] = profile["qdrant"]["alias_memory"]
        if profile["qdrant"]["api_key"]:
            child["AMI_QDRANT_API_KEY"] = profile["qdrant"]["api_key"]
    else:
        child["AMI_QDRANT_HTTP_URL"] = "http://127.0.0.1:1"
        child["AMI_QDRANT_URL"] = "http://127.0.0.1:1"
        child["AMI_BENCHMARK_QDRANT_HTTP_URL"] = "http://127.0.0.1:1"
        child["AMI_BENCHMARK_QDRANT_COLLECTION_CODE"] = "amai_disabled_code_test"
        child["AMI_QDRANT_COLLECTION_CODE"] = "amai_disabled_code_test"
        child["AMI_QDRANT_ALIAS_CODE"] = "amai_disabled_code_alias_test"
        child["AMI_QDRANT_COLLECTION_MEMORY"] = "amai_disabled_memory_test"
        child["AMI_QDRANT_ALIAS_MEMORY"] = "amai_disabled_memory_alias_test"
        child.pop("AMI_QDRANT_API_KEY", None)
    child["AMI_EDGE_CACHE_PATH"] = "/run/amai/writable/.amai/edge-cache.sqlite3"
    if side_effects["s3"]:
        child["AMI_S3_ENDPOINT"] = profile["s3"]["endpoint"]
        child["AMI_S3_REGION"] = profile["s3"]["region"]
        child["AMI_S3_ACCESS_KEY"] = profile["s3"]["access_key"]
        child["AMI_S3_SECRET_KEY"] = profile["s3"]["secret_key"]
        child["AMI_S3_BUCKET_ARTIFACTS"] = profile["s3"]["bucket_artifacts"]
        child["AMI_S3_BUCKET_TRANSCRIPTS"] = profile["s3"]["bucket_transcripts"]
        child["AMI_S3_BUCKET_CONTEXT"] = profile["s3"]["bucket_context"]
    else:
        child["AMI_S3_ENDPOINT"] = "http://127.0.0.1:1"
        child["AMI_S3_REGION"] = profile["s3"]["region"]
        child["AMI_S3_ACCESS_KEY"] = ""
        child["AMI_S3_SECRET_KEY"] = ""
        child["AMI_S3_BUCKET_ARTIFACTS"] = "amai-disabled-artifacts-test"
        child["AMI_S3_BUCKET_TRANSCRIPTS"] = "amai-disabled-transcripts-test"
        child["AMI_S3_BUCKET_CONTEXT"] = "amai-disabled-context-test"
    if side_effects["nats"]:
        child["AMI_NATS_URL"] = profile["nats"]["url"]
        child["AMI_NATS_HTTP_URL"] = profile["nats"]["http_url"]
    else:
        child["AMI_NATS_URL"] = "nats://127.0.0.1:1"
        child["AMI_NATS_HTTP_URL"] = "http://127.0.0.1:1"
    child["PATH"] = "/opt/amai-rust/bin:/usr/bin:/bin" if cargo_path else "/usr/bin:/bin"
    child["LANG"] = "C.UTF-8"
    child["LC_ALL"] = "C.UTF-8"
    # Cargo home is empty; only the repository-pinned vendor tree is an offline source.
    # The host Rust toolchain is read-only input; no toolchain auto-install is allowed.
    child["CARGO_HOME"] = "/run/amai/writable/cargo-home"
    # Invoke the pinned toolchain binaries directly, never the rustup shims.
    # RUSTUP_HOME/RUSTUP_TOOLCHAIN are deliberately absent from the child environment.
    missing = sorted(set(CORE_ENV_KEYS) - set(child))
    require(not missing, "required test environment values are missing after profile resolution: " + ", ".join(missing))
    return child


def check_cargo_executable(root: Path, toolchain_pin: dict[str, str]) -> tuple[str, str]:
    toolchain = resolve_rustup_toolchain(root, toolchain_pin["channel"])
    toolchain_root = USER_HOME / ".rustup" / "toolchains" / toolchain
    require(not toolchain_root.is_symlink() and toolchain_root.is_dir(), "pinned Rust toolchain root is missing or unsafe")
    bin_dir = toolchain_root / "bin"
    require(not bin_dir.is_symlink() and bin_dir.is_dir(), "pinned Rust toolchain bin directory is missing or unsafe")
    cargo = bin_dir / "cargo"
    rustc = bin_dir / "rustc"
    for label, executable in (("cargo", cargo), ("rustc", rustc)):
        require(not executable.is_symlink(), f"pinned toolchain {label} binary must not be a symlink")
        try:
            info = executable.stat(follow_symlinks=False)
        except OSError as exc:
            raise RunnerBlocked(f"pinned toolchain {label} is unavailable: {exc.__class__.__name__}") from None
        require(stat.S_ISREG(info.st_mode) and os.access(executable, os.X_OK), f"pinned toolchain {label} is not an executable regular file")
    require(file_sha256(cargo) == toolchain_pin["cargo_sha256"], "installed cargo binary SHA-256 differs from the signed private-profile pin")
    require(file_sha256(rustc) == toolchain_pin["rustc_sha256"], "installed rustc binary SHA-256 differs from the signed private-profile pin")
    require(not (USER_HOME / ".rustup").is_symlink(), "RUSTUP_HOME cannot be a symlink")
    return str(cargo), toolchain


def safe_result_directory() -> Path:
    ensure_private_directory(RESULT_ROOT, "proof-runner result directory")
    verify_no_symlink_components(RESULT_ROOT, USER_HOME)
    return RESULT_ROOT


def assert_no_pending_sandbox_recovery(cgroup_parent_raw: str) -> None:
    """A prior recovery marker or orphaned run scratch blocks every later run."""
    if RECOVERY_MARKER.is_symlink() or RECOVERY_MARKER.exists():
        private_regular_file(RECOVERY_MARKER, "sandbox containment recovery marker")
        raise RunnerBlocked("a prior run left unproven sandbox containment; pending recovery marker blocks all new runs")
    deadline = time.monotonic() + MAX_PREFLIGHT_SCAN_SECONDS
    scanned = 0
    try:
        with os.scandir(SCRATCH_ROOT) as entries:
            for item in entries:
                scanned += 1
                require(scanned <= MAX_SOURCE_TREE_ENTRIES, "runner scratch preflight exceeded its 100000-entry inventory limit")
                if scanned % 256 == 0 and time.monotonic() >= deadline:
                    raise RunnerBlocked("runner scratch preflight exceeded its 5-second deadline")
                if (
                    item.name.startswith("amai-proof-run-")
                    or item.name.endswith(".runner-env.json")
                    or item.name.endswith(".child-output.log")
                    or item.name.endswith(".proof-result.json")
                ):
                    raise RunnerBlocked("orphaned prior-run scratch prevents a new run; inspect and reconcile it before continuing")
    except OSError as exc:
        raise RunnerBlocked(f"cannot inventory prior runner scratch state: {exc.__class__.__name__}") from None
    require(time.monotonic() < deadline, "runner scratch preflight exceeded its 5-second deadline")
    cgroup_parent = Path(cgroup_parent_raw)
    require(cgroup_parent.is_absolute() and cgroup_parent.is_relative_to(CGROUP_V2_ROOT), "cgroup-v2 recovery parent is outside the approved hierarchy")
    verify_no_symlink_components(cgroup_parent, CGROUP_V2_ROOT)
    cgroup_children = list_cgroup_children(cgroup_parent)
    require(not cgroup_children, "delegated cgroup-v2 parent contains residual/unknown child cgroups; reconcile that subtree before any new run")


def write_sandbox_recovery_marker(run_id: str, scratch: Path, reason: str, cgroup_name: str | None = None) -> None:
    """Persist a private no-retry barrier without overwriting earlier recovery evidence."""
    ensure_private_directory(SCRATCH_ROOT, "proof-runner scratch root")
    payload = canonical_json_bytes({
        "schema_version": 1,
        "run_id": run_id,
        "scratch_name": scratch.name,
        "runtime_mount": "private-tmpfs-inside-bubblewrap-namespace",
        "cgroup_name": cgroup_name,
        "created_at": utc_now(),
        "status": "manual_recovery_required",
        "reason": reason[:512],
    }) + b"\n"
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    try:
        descriptor = os.open(RECOVERY_MARKER, flags, 0o600)
    except OSError as exc:
        raise RunnerBlocked(f"could not persist the sandbox recovery barrier: {exc.__class__.__name__}") from None
    try:
        with os.fdopen(descriptor, "wb", closefd=False) as handle:
            handle.write(payload)
            handle.flush()
        # Persist both contents and final mode before making the directory entry
        # durable; the recovery barrier must survive a host crash or power loss.
        os.fchmod(descriptor, 0o600)
        os.fsync(descriptor)
    finally:
        os.close(descriptor)
    directory_fd = os.open(
        SCRATCH_ROOT,
        os.O_RDONLY | getattr(os, "O_DIRECTORY", 0) | getattr(os, "O_NOFOLLOW", 0),
    )
    try:
        os.fsync(directory_fd)
    finally:
        os.close(directory_fd)


def write_result(record: dict[str, Any]) -> Path:
    """Persist the final record atomically without ever replacing earlier evidence."""
    directory = safe_result_directory()
    target = directory / f"{record['run_id']}.json"
    temporary = directory / f".{record['run_id']}.{uuid.uuid4().hex}.tmp"
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    descriptor = os.open(temporary, flags, 0o600)
    try:
        with os.fdopen(descriptor, "w", encoding="utf-8") as handle:
            json.dump(record, handle, indent=2, sort_keys=True)
            handle.write("\n")
            handle.flush()
            os.fsync(handle.fileno())
        os.link(temporary, target, follow_symlinks=False)
        os.unlink(temporary)
        directory_fd = os.open(directory, os.O_RDONLY | getattr(os, "O_DIRECTORY", 0))
        try:
            os.fsync(directory_fd)
        finally:
            os.close(directory_fd)
    except BaseException:
        try:
            temporary.unlink(missing_ok=True)
        except OSError:
            pass
        raise
    return target


def file_sha256(
    path: Path,
    *,
    max_bytes: int | None = None,
    aggregate_bytes_read: list[int] | None = None,
) -> str:
    digest = hashlib.sha256()
    flags = os.O_RDONLY
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    fd = os.open(path, flags)
    try:
        info = os.fstat(fd)
        require(stat.S_ISREG(info.st_mode), "refusing to hash a non-regular file")
        if max_bytes is not None:
            require(0 <= info.st_size <= max_bytes, "file exceeds its fixed hashing byte limit")
        file_bytes_read = 0
        while True:
            read_limit = IO_CHUNK_BYTES
            if max_bytes is not None:
                read_limit = min(read_limit, max_bytes - file_bytes_read + 1)
            if aggregate_bytes_read is not None:
                read_limit = min(read_limit, MAX_SOURCE_TREE_BYTES - aggregate_bytes_read[0] + 1)
            chunk = os.read(fd, read_limit)
            if not chunk:
                break
            file_bytes_read += len(chunk)
            if max_bytes is not None:
                require(file_bytes_read <= max_bytes, "file grew beyond its fixed hashing byte limit")
            if aggregate_bytes_read is not None:
                aggregate_bytes_read[0] += len(chunk)
                require(aggregate_bytes_read[0] <= MAX_SOURCE_TREE_BYTES, "tree grew beyond its fixed 4 GiB aggregate hashing byte limit")
            digest.update(chunk)
    finally:
        os.close(fd)
    return digest.hexdigest()


def directory_digest(path: Path) -> str:
    require(path.exists() and not path.is_symlink() and path.is_dir(), "runner state path is missing or unsafe")
    root_info = path.stat(follow_symlinks=False)
    require(stat.S_ISDIR(root_info.st_mode), "runner state root is not a directory")
    digest = hashlib.sha256()
    digest.update(b"./\0" + oct(stat.S_IMODE(root_info.st_mode) & 0o777).encode("ascii") + b"\n")
    pending_directories = [path]
    visited_entries = 0
    state_bytes_hashed = [0]
    while pending_directories:
        current_path = pending_directories.pop()
        try:
            with os.scandir(current_path) as scan:
                entries = []
                for entry in scan:
                    visited_entries += 1
                    require(visited_entries <= MAX_SOURCE_TREE_ENTRIES, "runner state exceeds the fixed 100000-entry digest limit")
                    entries.append(entry)
        except OSError as exc:
            raise_walk_error(exc)
        # Only a bounded per-directory list is held; the global entry ceiling
        # prevents one huge state directory from materializing without limit.
        entries.sort(key=lambda entry: entry.name)
        directory_entries = [entry for entry in entries if entry.is_dir(follow_symlinks=False)]
        file_entries = [entry for entry in entries if not entry.is_dir(follow_symlinks=False)]
        for entry in directory_entries:
            child = current_path / entry.name
            require(not child.is_symlink(), "runner state contains a symlink")
            info = entry.stat(follow_symlinks=False)
            require(stat.S_ISDIR(info.st_mode), "runner state contains a non-directory")
            digest.update(child.relative_to(path).as_posix().encode("utf-8") + b"/\0")
            digest.update(oct(stat.S_IMODE(info.st_mode) & 0o777).encode("ascii") + b"\n")
        pending_directories.extend(reversed([path / entry.name for entry in directory_entries]))
        for entry in file_entries:
            child = current_path / entry.name
            require(not child.is_symlink(), "runner state contains a symlink")
            info = entry.stat(follow_symlinks=False)
            require(stat.S_ISREG(info.st_mode), "runner state contains a non-regular file")
            require(0 <= info.st_size <= MAX_SOURCE_FILE_BYTES, "runner state file exceeds the fixed 1 GiB digest limit")
            digest.update(child.relative_to(path).as_posix().encode("utf-8") + b"\0")
            digest.update(
                file_sha256(
                    child,
                    max_bytes=MAX_SOURCE_FILE_BYTES,
                    aggregate_bytes_read=state_bytes_hashed,
                ).encode("ascii") + b"\0"
            )
            digest.update(oct(stat.S_IMODE(info.st_mode) & 0o777).encode("ascii") + b"\n")
    return digest.hexdigest()


def snapshot_local_state(scratch: Path) -> dict[str, str]:
    paths = {
        ".amai": scratch / ".amai",
        "home": scratch / "home",
        "tmp": scratch / "tmp",
    }
    return {name: directory_digest(path) for name, path in paths.items()}


def assert_scratch_root_contents(scratch: Path, source_records: list[tuple[str, str, int, bool]]) -> None:
    expected = {record[0].split("/", 1)[0] for record in source_records}
    expected.add("config")  # the separately pinned manifest is excluded from the source digest
    # Source snapshot root is read-only to the sandbox child. Only the synthetic
    # Git metadata and generated immutable .env are parent-owned root-level extras;
    # runtime state/results live under the private tmpfs and in parent-only sidecars.
    runtime_names = {".git", ".env"}
    actual = {item.name for item in scratch.iterdir()}
    unexpected = sorted(actual - expected - runtime_names)
    require(not unexpected, "child created unapproved files at the isolated repository root: " + ", ".join(unexpected))
    for current, dirs, files in os.walk(scratch, topdown=True, onerror=raise_walk_error, followlinks=False):
        current_path = Path(current)
        for name in dirs:
            item = current_path / name
            require(not item.is_symlink() and item.is_dir(), f"isolated workspace contains a symlink or non-directory after child execution: {item.relative_to(scratch)}")
        for name in files:
            item = current_path / name
            require(not item.is_symlink() and item.is_file(), f"isolated workspace contains a symlink or non-regular file after child execution: {item.relative_to(scratch)}")


def parse_cargo_result(output: str, expected_names: list[str]) -> dict[str, Any]:
    found: dict[str, str] = {}
    pattern = re.compile(r"^test (.+) \.\.\. (ok|FAILED|ignored)$")
    summary_pattern = re.compile(
        r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; "
        r"(\d+) ignored; (\d+) measured; (\d+) filtered out; finished in [0-9]+(?:\.[0-9]+)?s$"
    )
    summaries: list[tuple[str, int, int, int, int, int]] = []
    for line in output.splitlines():
        stripped = line.strip()
        match = pattern.match(stripped)
        if match:
            name, status = match.group(1), match.group(2)
            require(name not in found, f"cargo result contains a duplicate test record: {name}")
            found[name] = status
        summary = summary_pattern.match(stripped)
        if summary:
            summaries.append((summary.group(1), *(int(summary.group(index)) for index in range(2, 7))))
    expected = set(str(name) for name in expected_names)
    actual = set(found)
    missing = sorted(expected - actual)
    extra = sorted(actual - expected)
    require(not missing, "one or more expected tests did not execute: " + ", ".join(missing))
    require(not extra, "unregistered test cases executed: " + ", ".join(extra))
    failed = sorted(name for name, status in found.items() if status != "ok")
    require(not failed, "one or more registered tests did not pass: " + ", ".join(failed))
    require(len(summaries) == 1, "Cargo output must contain exactly one authoritative test-harness summary")
    summary_status, summary_passed, summary_failed, summary_ignored, summary_measured, summary_filtered = summaries[0]
    require(
        summary_status == "ok"
        and summary_passed == len(expected)
        and summary_failed == 0
        and summary_ignored == 0
        and summary_measured == 0
        and summary_filtered >= 0,
        "Cargo's test-harness summary disagrees with the exact expected test set",
    )
    require(len(found) == summary_passed, "Cargo per-test records disagree with the authoritative test-harness summary")
    return {
        "expected": len(expected),
        "executed": len(found),
        "passed": len(found),
        "failed": 0,
        "skipped": 0,
        "test_names": sorted(found),
        "fixture_counts_before": {},
        "fixture_counts_after": {},
        "fixture_count_delta": {},
        "state_digests_before": {},
        "state_digests_after": {},
        "postconditions": [{"name": "exact expected Cargo test set", "passed": True}],
        "entry_cleanup_passed": True,
    }


def parse_proof_json(path: Path, expected: int, expected_fixture_delta: dict[str, int]) -> dict[str, Any]:
    raw, _ = read_regular_file_no_follow(
        path, "proof result JSON", MAX_PROOF_RESULT_BYTES, require_current_owner=True
    )
    try:
        record = json.loads(raw.decode("utf-8"))
    except (UnicodeError, json.JSONDecodeError):
        raise RunnerBlocked("proof result JSON is missing or invalid") from None
    require(isinstance(record, dict) and type(record.get("schema_version")) is int and record.get("schema_version") == SCHEMA_VERSION, "proof result schema version is invalid")
    for field in ("expected", "executed", "passed", "failed", "skipped"):
        value = record.get(field)
        require(isinstance(value, int) and not isinstance(value, bool) and value >= 0, f"proof result field {field} is invalid")
    require(record.get("expected") == expected, "proof result expected count differs from manifest")
    require(record["executed"] == expected and record["passed"] == expected and record["failed"] == 0 and record["skipped"] == 0, "proof result is incomplete or failed")
    require(record.get("status") == "PASS", "proof result does not report explicit PASS")
    require(record.get("cleanup_passed") is True, "proof did not attest successful fixture and state cleanup")
    postconditions = record.get("postconditions")
    require(isinstance(postconditions, list) and postconditions and all(item is True or (isinstance(item, dict) and item.get("passed") is True) for item in postconditions), "proof result lacks successful postconditions")

    fixture_before = record.get("fixture_before")
    fixture_after = record.get("fixture_after")
    require(isinstance(fixture_before, dict) and isinstance(fixture_after, dict), "proof result must record fixture counts before and after")
    require(set(fixture_before) == set(fixture_after), "proof fixture before/after count keys differ")
    require(set(fixture_before) == set(expected_fixture_delta), "proof fixture counts do not match the exact manifest inventory")
    for label, counts in (("before", fixture_before), ("after", fixture_after)):
        for key, value in counts.items():
            require(isinstance(key, str) and key and not any(char in key for char in "\x00\r\n"), f"proof fixture {label} key is invalid")
            require(isinstance(value, int) and not isinstance(value, bool) and value >= 0, f"proof fixture {label} count is invalid")
    actual_fixture_delta = {key: fixture_after[key] - fixture_before[key] for key in fixture_before}
    require(actual_fixture_delta == expected_fixture_delta, "observed fixture-count delta differs from the exact manifest declaration")

    state_before = record.get("state_before")
    state_after = record.get("state_after")
    require(isinstance(state_before, dict) and isinstance(state_after, dict), "proof result must record state-file digests before and after")
    require(set(state_before) == set(state_after), "proof state before/after path keys differ")
    for label, states in (("before", state_before), ("after", state_after)):
        for relative, digest in states.items():
            require(isinstance(relative, str) and relative and not Path(relative).is_absolute() and ".." not in Path(relative).parts and not any(char in relative for char in "\x00\r\n"), f"proof state {label} path is invalid")
            require(digest is None or (isinstance(digest, str) and re.fullmatch(r"[0-9a-f]{64}", digest)), f"proof state {label} digest is invalid")
    require(state_before == state_after, "proof left local state-file digest differences after cleanup")
    return {
        "expected": record["expected"],
        "executed": record["executed"],
        "passed": record["passed"],
        "failed": record["failed"],
        "skipped": record["skipped"],
        "proof_report_fixture_counts_before": fixture_before,
        "proof_report_fixture_counts_after": fixture_after,
        "proof_report_fixture_count_delta": actual_fixture_delta,
        "proof_report_state_digests_before": state_before,
        "proof_report_state_digests_after": state_after,
        "postconditions": postconditions,
        "entry_cleanup_passed": True,
    }


def terminate_child_group(process: subprocess.Popen[bytes]) -> None:
    # Signal the whole session/process group, not only the leader. The leader may
    # already have exited while a descendant still holds the output pipe open.
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass

    grace_deadline = time.monotonic() + 0.5
    while time.monotonic() < grace_deadline:
        try:
            os.killpg(process.pid, 0)
        except ProcessLookupError:
            break
        time.sleep(0.025)

    # Escalate regardless of whether wait() on the group leader would return. This
    # ensures remaining descendants cannot outlive the disposable workspace.
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    try:
        process.wait(timeout=2)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        try:
            process.wait(timeout=2)
        except subprocess.TimeoutExpired:
            raise SandboxContainmentFailure("sandbox launcher did not terminate after bounded SIGKILL wait") from None

    try:
        os.killpg(process.pid, 0)
        group_still_exists = True
    except ProcessLookupError:
        group_still_exists = False
    except PermissionError:
        group_still_exists = True
    if group_still_exists:
        raise SandboxContainmentFailure("sandbox host process group remained after SIGKILL and wait")

    if process.stdout is not None:
        try:
            process.stdout.close()
        except OSError:
            pass


def write_sandbox_environment(scratch: Path, environment: dict[str, str]) -> tuple[Path, str]:
    """Publish a hash-bound, read-only env file outside the mounted source snapshot."""
    target = scratch.parent / f"{scratch.name}.runner-env.json"
    content = canonical_json_bytes(environment)
    require(0 < len(content) <= 1_048_576, "child environment exceeds the sandbox env-file limit")
    flags = os.O_WRONLY | os.O_CREAT | os.O_EXCL
    if hasattr(os, "O_NOFOLLOW"):
        flags |= os.O_NOFOLLOW
    try:
        descriptor = os.open(target, flags, 0o600)
    except OSError as exc:
        raise RunnerBlocked(f"cannot create the private sandbox env file: {exc.__class__.__name__}") from None
    try:
        with os.fdopen(descriptor, "wb", closefd=False) as handle:
            handle.write(content)
            handle.flush()
            os.fsync(handle.fileno())
        os.fchmod(descriptor, 0o400)
    except BaseException:
        os.close(descriptor)
        try:
            target.unlink(missing_ok=True)
        except OSError:
            pass
        raise
    else:
        os.close(descriptor)
    return target, hashlib.sha256(content).hexdigest()


def make_bwrap_argv(
    bwrap_path: Path,
    scratch: Path,
    env_path: Path,
    env_sha256: str,
    child_argv: list[str],
    sandbox_limits: dict[str, int],
    *,
    toolchain_root: Path | None,
    gate_token: str,
    timeout_seconds: int,
) -> list[str]:
    """Build the one supported network-free filesystem/PID namespace invocation."""
    require(bool(child_argv) and all("\0" not in item for item in child_argv), "sandbox child command is invalid")
    require(env_path.is_file() and not env_path.is_symlink(), "sandbox environment file is missing or unsafe")
    host_namespaces = {name: str(os.stat(f"/proc/self/ns/{name}").st_ino) for name in ("user", "mnt", "net", "pid")}
    toolchain_mounted = toolchain_root is not None
    try:
        sbin_target = Path("/usr/sbin").resolve(strict=True)
    except OSError:
        sbin_target = Path("/usr/bin")
    try:
        lib64_target = Path("/usr/lib64").resolve(strict=True)
    except OSError:
        lib64_target = Path("/usr/lib")
    require(sbin_target in {Path("/usr/sbin"), Path("/usr/bin")}, "host /usr/sbin alias resolves outside the approved system binary directories")
    require(lib64_target == Path("/usr/lib") or lib64_target == Path("/usr/lib64") or lib64_target.is_relative_to(Path("/usr/lib")), "host /usr/lib64 alias resolves outside the approved system library directories")
    command = [
        str(bwrap_path),
        "--die-with-parent",
        "--unshare-user", "--unshare-ipc", "--unshare-pid", "--unshare-net", "--unshare-uts",
        # The trusted gate must stay in the user namespace that owns this
        # mount namespace while it applies tmpfs nr_inodes. It then performs
        # bubblewrap's disable-userns sequence and drops all caps before the leaf.
        "--new-session", "--cap-drop", "ALL",
        "--cap-add", "CAP_SYS_ADMIN", "--cap-add", "CAP_SETPCAP",
        "--clearenv",
        "--ro-bind", "/usr", "/usr",
        "--symlink", "usr/bin", "/bin",
        "--symlink", sbin_target.relative_to("/").as_posix(), "/sbin",
        "--symlink", "usr/lib", "/lib",
        "--symlink", lib64_target.relative_to("/").as_posix(), "/lib64",
        "--dir", "/etc",
        "--dir", "/opt",
    ]
    if toolchain_root is not None:
        require(toolchain_root.is_dir() and not toolchain_root.is_symlink(), "pinned Rust toolchain root is missing or unsafe")
        command.extend(["--ro-bind", str(toolchain_root), "/opt/amai-rust"])
    command.extend([
        "--ro-bind", str(scratch), "/workspace",
        "--proc", "/proc",
        "--dev", "/dev",
        "--size", "16777216", "--tmpfs", "/tmp",
        "--dir", "/run",
        "--dir", "/run/amai",
        "--ro-bind", str(env_path), "/run/amai/runner-env.json",
        "--perms", "0700", "--size", str(sandbox_limits["scratch_bytes"]), "--tmpfs", "/run/amai/writable",
        "--remount-ro", "/",
        "--setenv", "PATH", "/usr/bin:/bin",
        "--setenv", "HOME", "/run/amai/writable/home",
        "--setenv", "LANG", "C.UTF-8",
        "--setenv", "LC_ALL", "C.UTF-8",
        "--chdir", "/workspace",
        "--",
        "/usr/bin/python3", "/workspace/scripts/proof_runner_sandbox_gate.py",
        "--token", gate_token,
        "--host-user-ns", host_namespaces["user"],
        "--host-mount-ns", host_namespaces["mnt"],
        "--host-net-ns", host_namespaces["net"],
        "--host-pid-ns", host_namespaces["pid"],
        "--env-sha256", env_sha256,
        "--cpu-seconds", str(sandbox_limits["cpu_seconds"]),
        "--address-space-bytes", str(sandbox_limits["address_space_bytes"]),
        "--process-count", str(sandbox_limits["process_count"]),
        "--file-size-bytes", str(sandbox_limits["file_size_bytes"]),
        "--open-files", str(sandbox_limits["open_files"]),
        "--scratch-bytes", str(sandbox_limits["scratch_bytes"]),
        "--scratch-entries", str(sandbox_limits["scratch_entries"]),
        "--max-output-bytes", str(MAX_CHILD_OUTPUT_BYTES),
        "--timeout-seconds", str(timeout_seconds),
        "--toolchain-mounted", "yes" if toolchain_mounted else "no",
        "--",
        *child_argv,
    ])
    return command


def wait_for_pid_namespace_empty(namespace_inode: int, timeout_seconds: float = 5.0) -> None:
    """Verify via host /proc that no process remains in the sandbox PID namespace."""
    require(type(namespace_inode) is int and namespace_inode > 0, "sandbox PID namespace inode is invalid")
    require(type(timeout_seconds) in {int, float} and 0 < timeout_seconds <= 30, "sandbox PID namespace teardown deadline is invalid")
    deadline = time.monotonic() + timeout_seconds
    consecutive_empty = 0
    while time.monotonic() < deadline:
        member_found = False
        try:
            with os.scandir("/proc") as proc_entries:
                for index, process_entry in enumerate(proc_entries):
                    # Do not materialize the whole host process table in memory.
                    # Also bound a single scan: an oversized or stalled /proc
                    # enumeration must not silently overrun the teardown budget.
                    if index % 256 == 0 and time.monotonic() >= deadline:
                        raise SandboxContainmentFailure("host process-table scan exceeded the PID namespace teardown deadline")
                    if not process_entry.name.isdigit():
                        continue
                    namespace_path = f"/proc/{process_entry.name}/ns/pid"
                    try:
                        info = os.stat(namespace_path)
                    except (FileNotFoundError, ProcessLookupError):
                        continue  # the process exited during enumeration
                    except PermissionError:
                        raise SandboxContainmentFailure("host process namespace state cannot be inspected completely") from None
                    except OSError as exc:
                        raise SandboxContainmentFailure(f"host process namespace state is unreadable: {exc.__class__.__name__}") from None
                    if info.st_ino == namespace_inode:
                        member_found = True
                        # One visible member proves this scan is not empty. A
                        # later complete scan will be required before acceptance.
                        break
        except OSError as exc:
            raise SandboxContainmentFailure(f"cannot enumerate host process state: {exc.__class__.__name__}") from None
        if member_found:
            consecutive_empty = 0
        else:
            consecutive_empty += 1
            if consecutive_empty >= 3:
                require(time.monotonic() < deadline, "PID namespace became empty only after the teardown deadline")
                return
        time.sleep(0.05)
    raise SandboxContainmentFailure("sandbox PID namespace still has visible process members after bounded teardown wait")


def execute_child_bounded(
    sandbox_argv: list[str],
    cwd: Path,
    host_env: dict[str, str],
    timeout_seconds: int,
    log_path: Path,
    gate_token: str,
    launch_state: dict[str, Any],
    sandbox_limits: dict[str, int],
    cgroup_context: dict[str, Any],
) -> tuple[int, float, int, str, bytes, int, dict[str, Any]]:
    """Run bubblewrap, verify the gate's authenticated completion frame, then prove teardown."""
    started = time.monotonic()
    output_buffer = bytearray()
    control_key = os.urandom(32)
    raw_limit = MAX_CHILD_OUTPUT_BYTES + MAX_CONTROL_FRAME_BYTES
    process: subprocess.Popen[bytes] | None = None
    selector: selectors.BaseSelector | None = None
    pidns_inode: int | None = None
    try:
        with log_path.open("x+b") as log_handle:
            initial_info = os.fstat(log_handle.fileno())
            require(stat.S_ISREG(initial_info.st_mode), "child output log is not a regular file")
            attach_fd = cgroup_context.get("attach_fd")
            require(type(attach_fd) is int and attach_fd >= 0, "per-run cgroup-v2 process-attachment descriptor is missing")

            def attach_process_to_cgroup() -> None:
                payload = f"{os.getpid()}\n".encode("ascii")
                written = os.write(attach_fd, payload)
                if written != len(payload):
                    raise OSError("short write while attaching bubblewrap to cgroup-v2")
                os.close(attach_fd)

            try:
                process = subprocess.Popen(
                    sandbox_argv,
                    cwd=cwd,
                    env=host_env,
                    stdin=subprocess.PIPE,
                    stdout=subprocess.PIPE,
                    stderr=subprocess.STDOUT,
                    bufsize=0,
                    close_fds=True,
                    pass_fds=(attach_fd,),
                    preexec_fn=attach_process_to_cgroup,
                    start_new_session=True,
                )
                launch_state["cgroup_attached_before_exec"] = True
            finally:
                try:
                    os.close(attach_fd)
                except OSError:
                    pass
                cgroup_context["attach_fd"] = None
            launch_state["started"] = True
            require(process.stdin is not None and process.stdout is not None, "sandbox control/output pipes were not created")
            process.stdin.write(control_key)
            process.stdin.flush()
            process.stdin.close()
            selector = selectors.DefaultSelector()
            selector.register(process.stdout, selectors.EVENT_READ)
            deadline = started + timeout_seconds
            try:
                while process.poll() is None or selector.get_map():
                    remaining = deadline - time.monotonic()
                    if remaining <= 0:
                        raise subprocess.TimeoutExpired(sandbox_argv, timeout_seconds)
                    events = selector.select(min(0.1, remaining))
                    for key, _ in events:
                        chunk = os.read(key.fileobj.fileno(), 65_536)
                        if not chunk:
                            selector.unregister(key.fileobj)
                            key.fileobj.close()
                            continue
                        if len(output_buffer) + len(chunk) > raw_limit:
                            terminate_child_group(process)
                            namespace_inode = launch_state.get("pidns_inode")
                            if namespace_inode is None:
                                raise SandboxContainmentFailure("sandbox protocol exceeded its frame limit before namespace attestation")
                            wait_for_pid_namespace_empty(namespace_inode)
                            launch_state["namespace_empty"] = True
                            raise ChildOutputLimitExceeded("sandbox output/control stream exceeded its fixed aggregate limit")
                        log_handle.write(chunk)
                        output_buffer.extend(chunk)
                        if launch_state.get("pidns_inode") is None:
                            first_line, sep, _ = bytes(output_buffer).partition(b"\n")
                            prefix = f"AMAI_SANDBOX_GATE_PASS:{gate_token}:".encode("ascii")
                            if sep and first_line.startswith(prefix):
                                encoded_inode = first_line[len(prefix):]
                                if not encoded_inode.isdigit():
                                    raise SandboxContainmentFailure("sandbox gate returned a malformed PID namespace inode")
                                launch_state["pidns_inode"] = int(encoded_inode)
                exit_code_outer = process.wait(timeout=2.0)
            except subprocess.TimeoutExpired:
                terminate_child_group(process)
                namespace_inode = launch_state.get("pidns_inode")
                if namespace_inode is None:
                    raise SandboxContainmentFailure("sandbox did not attest its PID namespace before timeout") from None
                wait_for_pid_namespace_empty(namespace_inode)
                raise
            log_handle.flush()
            fd_info = os.fstat(log_handle.fileno())
            path_info = log_path.stat(follow_symlinks=False)
            require(
                stat.S_ISREG(path_info.st_mode)
                and (fd_info.st_dev, fd_info.st_ino) == (path_info.st_dev, path_info.st_ino),
                "sandbox output log was replaced or unlinked",
            )
            require(fd_info.st_size == len(output_buffer) and path_info.st_size == len(output_buffer), "sandbox output log size does not match the parent stream")
            os.lseek(log_handle.fileno(), 0, os.SEEK_SET)
            persisted_digest = hashlib.sha256()
            persisted_size = 0
            while True:
                chunk = os.read(log_handle.fileno(), 65_536)
                if not chunk:
                    break
                persisted_digest.update(chunk)
                persisted_size += len(chunk)
            require(
                persisted_size == len(output_buffer) and persisted_digest.hexdigest() == hashlib.sha256(output_buffer).hexdigest(),
                "parent-streamed sandbox output differs from the on-disk log",
            )
        raw = bytes(output_buffer)
        first_line, sep, remainder = raw.partition(b"\n")
        gate_prefix = f"AMAI_SANDBOX_GATE_PASS:{gate_token}:".encode("ascii")
        if not sep or not first_line.startswith(gate_prefix):
            raise SandboxContainmentFailure("sandbox did not attest successful namespace/mount/network checks before child execution")
        inode_bytes = first_line[len(gate_prefix):]
        if not inode_bytes.isdigit():
            raise SandboxContainmentFailure("sandbox gate PID namespace inode is malformed")
        pidns_inode = int(inode_bytes)
        require(launch_state.get("pidns_inode") == pidns_inode, "sandbox gate PID namespace identity changed")
        footer_at = raw.rfind(b"\0AMAI_CONTROL_V1:")
        if footer_at < len(first_line) + 1:
            raise SandboxContainmentFailure("sandbox did not return an authenticated final control frame")
        footer = raw[footer_at + len(b"\0AMAI_CONTROL_V1:"):]
        require(footer.endswith(b"\n") and footer.count(b"\n") == 1, "sandbox control frame is not the final stream record")
        encoded, separator, tag = footer[:-1].rpartition(b":")
        require(bool(separator) and re.fullmatch(rb"[0-9a-f]{64}", tag) is not None, "sandbox control frame authentication tag is malformed")
        try:
            payload = base64.b64decode(encoded, validate=True)
            metadata = json.loads(payload.decode("utf-8"))
        except (ValueError, UnicodeError, json.JSONDecodeError) as exc:
            raise SandboxContainmentFailure("sandbox control frame payload is invalid") from None
        expected_tag = hmac.new(control_key, payload, hashlib.sha256).hexdigest().encode("ascii")
        require(hmac.compare_digest(tag, expected_tag), "sandbox control frame authentication failed")
        required_keys = {
            "schema_version", "token", "pidns_inode", "supervisor_status", "exit_code",
            "runtime_seconds", "state_before", "state_after", "runtime_bytes",
            "runtime_entries", "proof_result_b64",
        }
        require(isinstance(metadata, dict) and set(metadata) == required_keys, "sandbox control frame has unknown or missing fields")
        require(metadata["schema_version"] == 1 and metadata["token"] == gate_token, "sandbox control frame identifies another run")
        require(type(metadata["pidns_inode"]) is int and metadata["pidns_inode"] == pidns_inode, "sandbox control frame PID namespace differs from the gate attestation")
        require(metadata["supervisor_status"] in {"completed", "timeout", "output_limit", "scratch_limit", "containment_failure"}, "sandbox supervisor status is unknown")
        require(type(metadata["exit_code"]) is int, "sandbox child exit status is malformed")
        if metadata["supervisor_status"] == "completed":
            require(0 <= metadata["exit_code"] <= 255, "completed sandbox child exit status is invalid")
        else:
            require(-255 <= metadata["exit_code"] <= 255, "failed sandbox child exit status is invalid")
        require(isinstance(metadata["state_before"], dict) and set(metadata["state_before"]) == {".amai", "home", "tmp"}, "sandbox initial state snapshot is malformed")
        require(isinstance(metadata["state_after"], dict) and set(metadata["state_after"]) == {".amai", "home", "tmp"}, "sandbox final state snapshot is malformed")
        require(type(metadata["runtime_bytes"]) is int and 0 <= metadata["runtime_bytes"] <= sandbox_limits["scratch_bytes"], "sandbox byte accounting exceeds the signed limit")
        require(type(metadata["runtime_entries"]) is int and 0 <= metadata["runtime_entries"] <= sandbox_limits["scratch_entries"], "sandbox entry accounting exceeds the signed limit")
        require(isinstance(metadata["proof_result_b64"], (str, type(None))), "sandbox proof result payload is malformed")
        child_output = remainder[:footer_at - len(first_line) - 1]
        require(len(child_output) <= MAX_CHILD_OUTPUT_BYTES, "registered child exceeded the bounded output limit")
        wait_for_pid_namespace_empty(pidns_inode)
        launch_state["namespace_empty"] = True
        if metadata["supervisor_status"] == "timeout":
            raise subprocess.TimeoutExpired(sandbox_argv, timeout_seconds)
        if metadata["supervisor_status"] in {"output_limit", "scratch_limit"}:
            raise ChildOutputLimitExceeded("sandbox supervisor enforced an output or writable-tmpfs quota")
        if metadata["supervisor_status"] != "completed":
            raise SandboxContainmentFailure("sandbox supervisor could not prove complete descendant teardown")
        require(exit_code_outer == metadata["exit_code"], "bubblewrap exit status differs from authenticated gate exit status")
        child_digest = hashlib.sha256(child_output).hexdigest()
        return (
            metadata["exit_code"] if metadata["supervisor_status"] == "completed" else 1,
            round(time.monotonic() - started, 3),
            len(child_output),
            child_digest,
            child_output,
            pidns_inode,
            metadata,
        )
    finally:
        if selector is not None:
            selector.close()
        if process is not None:
            if process.poll() is None:
                try:
                    terminate_child_group(process)
                except SandboxContainmentFailure:
                    pass
            if process.stdin is not None and not process.stdin.closed:
                process.stdin.close()
            if process.stdout is not None and not process.stdout.closed:
                process.stdout.close()


def run_entry(root: Path, entry_name: str, profile_name: str, expected_kind: str | None = None) -> int:
    run_id = str(uuid.uuid4())
    record: dict[str, Any] = {
        "schema_version": SCHEMA_VERSION,
        "run_id": run_id,
        "started_at": utc_now(),
        "entry": entry_name,
        "profile": profile_name,
        "phase": None,
        "side_effects": None,
        "status": "BLOCKED",
        "source_tree_sha256": None,
        "target_fingerprint": None,
        "manifest_sha256": None,
        "verified_authorizations": {},
        "profile_sha256": None,
        "toolchain": None,
        "sandbox_backend": "bubblewrap-network-none-v1",
        "sandbox_backend_sha256": None,
        "sandbox_backend_version": None,
        "child_env_sha256": None,
        "sandbox_gate_passed": False,
        "containment_kind": "bubblewrap-private-pid-namespace-plus-cgroup-v2-memory-pids-and-host-proc-verification",
        "child_pid_namespace_inode": None,
        "containment_empty": False,
        "sandbox_cleanup_passed": False,
        "cgroup_backend": "cgroup-v2-memory-pids",
        "cgroup_name": None,
        "cgroup_memory_max_bytes": None,
        "cgroup_pids_max": None,
        "cgroup_cleanup_passed": False,
        "cgroup_memory_oom_delta": {},
        "source_env_sha256": None,
        "expected": 0,
        "executed": 0,
        "passed": 0,
        "failed": 0,
        "skipped": 0,
        "exit_code": None,
        "child_started": False,
        "output_sha256": None,
        "test_env_sha256_before": None,
        "test_env_sha256_after": None,
        "runner_local_state_before": None,
        "runner_local_state_after": None,
        "git_metadata_sha256_before": None,
        "git_metadata_sha256_after": None,
        "fixture_counts_before": {},
        "fixture_counts_after": {},
        "fixture_count_delta": {},
        "state_digests_before": {},
        "state_digests_after": {},
        "postconditions": [],
        "entry_cleanup_passed": False,
        "cleanup_passed": False,
        "scratch_removed": False,
        "runtime_scratch_removed": False,
        "preserved_for_recovery": False,
        "recovery_marker": None,
        "lifecycle_phase_plan": [],
        "lifecycle": {
            name: {"status": "not_started", "started_at": None, "finished_at": None, "reason": ""}
            for name in ("plan", "target_admission", "setup", "execute", "cleanup", "postcheck")
        },
        "reason": "",
    }
    scratch: Path | None = None
    lock_fd: int | None = None
    build_lock_fd: int | None = None
    report_persisted = False
    active_lifecycle_phase: str | None = None
    runner_env_path: Path | None = None
    log_path: Path | None = None
    proof_result_path: Path | None = None
    sandbox_metadata: dict[str, Any] | None = None
    cgroup_context: dict[str, Any] | None = None
    cgroup_setup_attempted = False
    expected_cgroup_name: str | None = None
    cgroup_creation_state: dict[str, bool] = {"created_by_this_run": False}
    child_launch_state: dict[str, Any] = {"started": False, "pidns_inode": None, "cgroup_attached_before_exec": False, "namespace_empty": False}

    def start_lifecycle_phase(name: str) -> None:
        nonlocal active_lifecycle_phase
        state = record["lifecycle"][name]
        require(state["status"] == "not_started", f"lifecycle phase {name} cannot start twice")
        state["status"] = "running"
        state["started_at"] = utc_now()
        active_lifecycle_phase = name

    def finish_lifecycle_phase(name: str, status: str, reason: str = "") -> None:
        nonlocal active_lifecycle_phase
        state = record["lifecycle"][name]
        if state["status"] not in {"running", "not_started"}:
            if state["status"] == status:
                return
            state["status"] = status
        else:
            state["status"] = status
            state["started_at"] = state["started_at"] or utc_now()
        state["finished_at"] = utc_now()
        state["reason"] = reason
        if active_lifecycle_phase == name:
            active_lifecycle_phase = None

    try:
        start_lifecycle_phase("plan")
        require(is_safe_name(entry_name), "invalid manifest entry name")
        manifest, manifest_digest, manifest_bytes = load_repository_manifest(root)
        record["manifest_sha256"] = manifest_digest
        entrypoints = manifest.get("entrypoints")
        require(isinstance(entrypoints, dict) and bool(entrypoints), "proof manifest has no registered entrypoints; all execution remains blocked")
        require(entry_name in entrypoints, "requested proof entrypoint is not registered")

        # The private profile binds the manifest hash, and its target digest is itself
        # bound into each signed approval record before any endpoint is contacted.
        profile_file = profile_path(profile_name)
        profile_raw, profile_digest = load_toml_private(profile_file, "private disposable-target profile", PROFILE_ROOT)
        record["profile_sha256"] = profile_digest
        profile = validate_profile(profile_raw)
        require(profile["profile_name"] == profile_name, "private profile content name differs from the selected profile filename")
        require(profile["manifest_sha256"] == manifest_digest, "manifest SHA-256 differs from the private profile approval")
        profile_targets_sha256 = profile_target_digest(profile_raw)
        entry = verify_entry(
            root,
            entry_name,
            manifest,
            expected_kind,
            profile_name,
            profile_targets_sha256,
        )
        record["lifecycle_phase_plan"] = entry["phase_plan"]
        bwrap_path = verify_bwrap_backend(profile["sandbox"])
        record["sandbox_backend_sha256"] = profile["sandbox"]["bwrap_sha256"]
        record["sandbox_backend_version"] = profile["sandbox"]["bwrap_version"]
        record["scope_sha256"] = entry["scope_sha256"]
        if entry["kind"] == "cargo_test":
            validate_cargo_config(root)
        record["phase"] = entry["phase"]
        record["side_effects"] = entry["side_effects"]
        record["verified_authorizations"] = entry["_verified_authorizations"]
        source_hash, records = tree_digest(root)
        record["source_tree_sha256"] = source_hash
        require(source_hash == entry["source_tree_sha256"], "current source tree SHA-256 differs from the authorized manifest")
        lock_fd = acquire_lock()
        build_lock_fd = acquire_build_lock()
        require(not process_builds_present(), "another cargo/rustc process is active; refusing concurrent build/test")
        finish_lifecycle_phase("plan", "passed", "manifest, signed profile/entry, source hash and project locks verified")
        start_lifecycle_phase("target_admission")

        env_file = root / ".env"
        literal_env, source_env_digest = parse_literal_env_file(env_file)
        record["source_env_sha256"] = source_env_digest
        db_targets = validate_db_targets(literal_env, profile)
        declared_targets: list[str] = []
        if entry["side_effects"]["postgres"]:
            declared_targets.extend((
                "postgres",
                profile["postgres"]["host"],
                str(profile["postgres"]["port"]),
                profile["postgres"]["database"],
            ))
        if entry["side_effects"]["qdrant"]:
            declared_targets.extend(("qdrant", profile["qdrant"]["http_url"], profile["qdrant"]["grpc_url"]))
        if entry["side_effects"]["s3"]:
            declared_targets.extend(("s3", profile["s3"]["endpoint"]))
        if entry["side_effects"]["nats"]:
            declared_targets.extend(("nats", profile["nats"]["url"], profile["nats"]["http_url"]))
        record["target_fingerprint"] = hashlib.sha256(
            "|".join(declared_targets or ["no-declared-runtime-service-targets"]).encode("utf-8")
        ).hexdigest()[:16]
        fixture_tables = list(entry["_validated_fixture_tables"])
        expected_fixture_delta = dict(entry["_validated_fixture_delta"])
        record["fixture_tables"] = fixture_tables
        record["expected_fixture_delta"] = expected_fixture_delta

        # Parse and compare source/test target configuration locally first. This does not
        # connect to an endpoint. Parent-side network checks are permitted only for a
        # service explicitly declared by this signed entry; undeclared services must not
        # be probed merely because a profile happens to contain their configuration.
        base_path = os.pathsep.join(["/usr/bin", "/bin"])
        if entry["side_effects"]["postgres"]:
            validate_postgres_server(
                db_targets["admin"], {"PATH": base_path, "HOME": str(USER_HOME)},
                "admin PostgreSQL", True, profile["postgres"]["app_role"],
            )
            validate_postgres_server(
                db_targets["app"], {"PATH": base_path, "HOME": str(USER_HOME)},
                "app PostgreSQL", False, profile["postgres"]["admin_role"],
            )
            validate_app_database_privileges(
                db_targets["app"],
                fixture_tables,
                {"PATH": base_path, "HOME": str(USER_HOME)},
            )
        if entry["side_effects"]["qdrant"]:
            validate_qdrant_target({}, profile)
        if entry["side_effects"]["s3"]:
            verify_loopback_http_health(profile["s3"]["endpoint"], "/minio/health/live", "S3/MinIO test service")
        if entry["side_effects"]["nats"]:
            verify_loopback_http_health(profile["nats"]["http_url"], "/healthz", "NATS test service")

        if entry["side_effects"]["postgres"]:
            record["fixture_counts_before"] = collect_fixture_counts(
                db_targets["admin"], fixture_tables, {"PATH": base_path, "HOME": str(USER_HOME)}
            )
            require(
                all(count == 0 for count in record["fixture_counts_before"].values()),
                "runner v1 requires every declared PostgreSQL fixture table to be empty before execution",
            )

        require(entry["network_profile"] == "none", "service-backed network profiles are not supported by this runner version")
        require(not any(entry["side_effects"][key] for key in ("postgres", "qdrant", "s3", "nats")), "network-free sandbox has a declared service capability")

        rust_toolchain: str | None = None
        if entry["kind"] == "cargo_test":
            require(entry["phase"] == "execute", "Cargo tests may run only in the execute phase")
            require(entry["side_effects"]["schema_changes"] is False, "Cargo execute phase cannot perform schema/bootstrap changes")
            cargo_path, rust_toolchain = check_cargo_executable(root, profile["toolchain"])
            record["toolchain"] = {
                "channel": rust_toolchain,
                "cargo_sha256": profile["toolchain"]["cargo_sha256"],
                "rustc_sha256": profile["toolchain"]["rustc_sha256"],
            }
        else:
            cargo_path = None
        expected_digest, expected_records = tree_digest(root)
        require(expected_digest == source_hash and expected_records == records, "source tree changed during preflight")

        finish_lifecycle_phase("target_admission", "passed", "local target parsing completed; no runtime service endpoints were contacted")
        start_lifecycle_phase("setup")

        ensure_private_directory(SCRATCH_ROOT, "proof-runner scratch root")
        verify_no_symlink_components(SCRATCH_ROOT, USER_HOME)
        assert_no_pending_sandbox_recovery(profile["sandbox"]["cgroup_v2_parent"])
        expected_cgroup_name = "amai-proof-run-" + run_id.replace("-", "")
        cgroup_setup_attempted = True
        record["cgroup_name"] = expected_cgroup_name
        cgroup_context = prepare_run_cgroup_v2(
            profile["sandbox"]["cgroup_v2_parent"],
            run_id,
            entry["_validated_sandbox_limits"]["memory_max_bytes"],
            entry["_validated_sandbox_limits"]["process_count"],
            cgroup_creation_state,
        )
        record["cgroup_name"] = cgroup_context["name"]
        record["cgroup_memory_max_bytes"] = cgroup_context["memory_max_bytes"]
        record["cgroup_pids_max"] = cgroup_context["pids_max"]
        scratch = Path(tempfile.mkdtemp(prefix="amai-proof-run-", dir=SCRATCH_ROOT))
        os.chmod(scratch, 0o700)
        copy_source_tree(root, scratch, records)
        manifest_copy = scratch / MANIFEST_REL
        manifest_copy.parent.mkdir(parents=True, exist_ok=True)
        with manifest_copy.open("xb") as handle:
            handle.write(manifest_bytes)
        copied_hash, _ = tree_digest(scratch)
        require(copied_hash == source_hash, "disposable source copy does not match the authorized source hash")
        child_env = make_scratch_env(literal_env, entry, profile, scratch, cargo_path, db_targets, rust_toolchain)
        # Do not pass either lock descriptor to the child. The parent retains both locks
        # for the complete run; v1 rejects nested runner invocations before any side effect.
        # Legacy nested proof scripts may use this marker to avoid reacquiring the same
        # lock. The canonical runner itself never trusts the marker; it verifies/acquires
        # the real descriptor and only then inserts this compatibility value for children.
        child_env["AMAI_TEST_ISOLATED_LOCK_HELD"] = "1"
        child_env["AMAI_PROOF_RESULT_PATH"] = "/run/amai/writable/output/proof-result.json"

        # Provide a synthetic local Git checkout in scratch. Secrets and mutable app state
        # are added only after the source snapshot has been committed.
        git_bin = shutil.which("git", path=os.pathsep.join(["/usr/bin", "/bin"]))
        require(git_bin is not None, "git is required to prepare the isolated source snapshot")
        git_exe = str(Path(git_bin).absolute())
        git_env = {
            "PATH": os.pathsep.join(["/usr/bin", "/bin"]),
            "HOME": str(scratch),
            "LANG": "C.UTF-8",
            "LC_ALL": "C.UTF-8",
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_CONFIG_SYSTEM": os.devnull,
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_ATTR_NOSYSTEM": "1",
        }

        def run_git(args: list[str]) -> None:
            result = subprocess.run(
                [git_exe, *args],
                cwd=scratch,
                env=git_env,
                # Git setup output is never part of the proof result; discard it
                # instead of accumulating potentially unbounded diagnostic text
                # from a large or malformed source snapshot in parent memory.
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=30,
                check=False,
                close_fds=True,
            )
            require(result.returncode == 0, "failed to prepare isolated Git snapshot; details redacted")

        run_git(["init", "--quiet"])
        run_git(["config", "user.name", "Amai proof runner"])
        run_git(["config", "user.email", "proof-runner@localhost"])
        run_git(["config", "core.hooksPath", os.devnull])
        exclude_path = scratch / ".git" / "info" / "exclude"
        with exclude_path.open("a", encoding="utf-8") as handle:
            handle.write("\n/cargo-home/\n/home/\n/tmp/\n/.amai/\n/.env\n/target/\n/output/\n/child-output.log\n/proof-result.json\n")
        run_git(["add", "-A"])
        run_git(["commit", "--quiet", "-m", "Isolated Amai proof snapshot"])

        template_keys = dotenv_template_keys(root / ".env.example")
        require(set(CORE_ENV_KEYS).issubset(template_keys), ".env.example does not declare every required test-environment key")
        dotenv_values = {key: "" for key in template_keys}
        dotenv_values.update({key: value for key, value in child_env.items() if key in dotenv_values})
        write_private_env(scratch / ".env", dotenv_values)
        record["test_env_sha256_before"] = file_sha256(scratch / ".env")
        # Runtime home/tmp/.amai directories live only on the private bounded tmpfs
        # created inside bubblewrap. The trusted supervisor returns their digests later.
        record["runner_local_state_before"] = None
        record["state_digests_before"] = {}
        record["git_metadata_sha256_before"] = directory_digest(scratch / ".git")

        argv = list(entry["argv"])
        toolchain_root: Path | None = None
        if entry["kind"] == "cargo_test":
            require(rust_toolchain is not None, "Cargo entry has no resolved toolchain")
            toolchain_root = USER_HOME / ".rustup" / "toolchains" / rust_toolchain
            argv[0] = "/opt/amai-rust/bin/cargo"
            argv.insert(2, "--offline")
        else:
            script = Path(argv[0])
            child_path = scratch / script
            require(child_path.is_file() and not child_path.is_symlink(), "registered proof script is missing from the isolated source copy")
            argv[0] = f"/workspace/{script.as_posix()}"

        runner_env_path, runner_env_sha256 = write_sandbox_environment(scratch, child_env)
        record["child_env_sha256"] = runner_env_sha256
        log_path = scratch.parent / f"{scratch.name}.child-output.log"
        gate_token = uuid.uuid4().hex
        sandbox_argv = make_bwrap_argv(
            bwrap_path,
            scratch,
            runner_env_path,
            runner_env_sha256,
            argv,
            entry["_validated_sandbox_limits"],
            toolchain_root=toolchain_root,
            gate_token=gate_token,
            timeout_seconds=int(entry["timeout_seconds"]),
        )
        host_env = {"PATH": "/usr/bin:/bin", "HOME": str(USER_HOME), "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}
        finish_lifecycle_phase("setup", "passed", "read-only source snapshot, hash-bound environment and delegated per-run cgroup-v2 memory/pids boundary prepared; bubblewrap creates the kernel-size-limited private tmpfs")
        start_lifecycle_phase("execute")
        require(not process_builds_present(), "a Cargo/rustc process appeared during preflight; refusing concurrent execution")
        record["verified_authorizations"] = reverify_entry_authorizations(
            root, entry_name, entry, profile_targets_sha256
        )
        exit_code, runtime_s, output_size, output_sha256, output_bytes, child_pidns_inode, sandbox_metadata = execute_child_bounded(
            sandbox_argv,
            scratch,
            host_env,
            int(entry["timeout_seconds"]),
            log_path,
            gate_token,
            child_launch_state,
            entry["_validated_sandbox_limits"],
            cgroup_context,
        )
        record["runner_local_state_before"] = sandbox_metadata["state_before"]
        record["runner_local_state_after"] = sandbox_metadata["state_after"]
        record["state_digests_before"] = sandbox_metadata["state_before"]
        record["state_digests_after"] = sandbox_metadata["state_after"]
        record["runtime_scratch_bytes"] = sandbox_metadata["runtime_bytes"]
        record["runtime_scratch_entries"] = sandbox_metadata["runtime_entries"]
        if sandbox_metadata["proof_result_b64"] is not None:
            result_bytes = base64.b64decode(sandbox_metadata["proof_result_b64"], validate=True)
            require(len(result_bytes) <= MAX_PROOF_RESULT_BYTES, "authenticated proof result exceeds the runner result limit")
            proof_result_path = scratch.parent / f"{scratch.name}.proof-result.json"
            result_fd = os.open(proof_result_path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | getattr(os, "O_NOFOLLOW", 0), 0o600)
            try:
                with os.fdopen(result_fd, "wb", closefd=False) as result_handle:
                    result_handle.write(result_bytes)
                    result_handle.flush()
                    os.fsync(result_handle.fileno())
            finally:
                os.close(result_fd)
        record["child_started"] = True
        record["sandbox_gate_passed"] = True
        record["child_pid_namespace_inode"] = child_pidns_inode
        record["containment_empty"] = True
        record["output_sha256"] = output_sha256
        record["output_bytes"] = output_size
        record["exit_code"] = exit_code
        finish_lifecycle_phase("execute", "passed" if exit_code == 0 else "failed", "sandbox gate passed and the contained command exited" if exit_code == 0 else f"contained command exited {exit_code}")
        start_lifecycle_phase("cleanup")
        for temporary_path in (runner_env_path, log_path):
            temporary_path.unlink(missing_ok=True)
            require(not temporary_path.exists() and not temporary_path.is_symlink(), "run-owned sandbox temporary file could not be removed")
        record["sandbox_cleanup_passed"] = True
        if entry["side_effects"]["postgres"]:
            record["fixture_counts_after"] = collect_fixture_counts(
                db_targets["admin"], fixture_tables, {"PATH": base_path, "HOME": str(USER_HOME)}
            )
        else:
            record["fixture_counts_after"] = {}
        record["fixture_count_delta"] = {
            name: record["fixture_counts_after"][name] - record["fixture_counts_before"][name]
            for name in fixture_tables
        }
        require(record["fixture_count_delta"] == expected_fixture_delta, "runner-observed fixture delta differs from the exact manifest declaration")
        if exit_code != 0:
            raise ChildCommandFailure(f"registered child exited with status {exit_code}; output is not emitted to protect secrets")
        output_text = output_bytes.decode("utf-8", errors="replace")
        if entry["kind"] == "cargo_test":
            counts = parse_cargo_result(output_text, [str(value) for value in entry["expected_test_names"]])
        else:
            require(proof_result_path is not None, "sandbox did not return the registered proof result")
            counts = parse_proof_json(proof_result_path, int(entry.get("expected_count", 0)), entry["expected_fixture_delta"])
        record.update(counts)
        if entry["kind"] == "proof_script":
            require(record["proof_report_fixture_counts_before"] == record["fixture_counts_before"], "proof-reported initial fixture counts differ from runner-observed counts")
            require(record["proof_report_fixture_counts_after"] == record["fixture_counts_after"], "proof-reported final fixture counts differ from runner-observed counts")
            require(record["proof_report_fixture_count_delta"] == record["fixture_count_delta"], "proof-reported fixture delta differs from runner-observed delta")
        record["runtime_seconds"] = runtime_s
        record["git_metadata_sha256_after"] = directory_digest(scratch / ".git")
        require(
            record["git_metadata_sha256_before"] == record["git_metadata_sha256_after"],
            "child modified the synthetic Git metadata",
        )
        require(record["runner_local_state_after"] == sandbox_metadata["state_after"], "authenticated sandbox state changed during result accounting")
        if entry["kind"] == "proof_script":
            require(
                record["proof_report_state_digests_before"] == record["runner_local_state_before"],
                "proof-reported initial local-state digests differ from runner-observed snapshots",
            )
            require(
                record["proof_report_state_digests_after"] == record["runner_local_state_after"],
                "proof-reported final local-state digests differ from runner-observed snapshots",
            )
        env_after_info = private_regular_file(scratch / ".env", "generated isolated .env after child")
        require(stat.S_IMODE(env_after_info.st_mode) == 0o400, "child changed the generated .env file permissions")
        record["test_env_sha256_after"] = file_sha256(scratch / ".env")
        require(record["test_env_sha256_before"] == record["test_env_sha256_after"], "child modified the immutable test environment file")
        record["state_digests_before"] = record["runner_local_state_before"]
        record["state_digests_after"] = record["runner_local_state_after"]
        require(record["runner_local_state_before"] == record["runner_local_state_after"], "child left unexpected local application state after cleanup")
        assert_scratch_root_contents(scratch, records)
        end_digest, _ = tree_digest(scratch, exclude_runtime_root_files=True)
        require(end_digest == source_hash, "isolated source files changed during child execution")
        require(file_sha256(manifest_copy, max_bytes=MAX_CONFIG_BYTES) == manifest_digest, "child modified the authorized proof manifest")
        if proof_result_path is not None:
            proof_result_path.unlink(missing_ok=True)
            require(not proof_result_path.exists() and not proof_result_path.is_symlink(), "authenticated proof result sidecar could not be removed")
        # Complete the cleanup phase before the postcheck: the child has exited, all
        # output/result/state evidence has been captured, and only then is scratch
        # removed. Postcheck runs against parent-retained evidence and verifies that
        # no run-owned workspace or sidecar remains.
        scratch_to_remove = scratch
        shutil.rmtree(scratch_to_remove)
        require(not scratch_to_remove.exists(), "temporary proof workspace survived cleanup")
        scratch = None
        record["scratch_removed"] = True
        record["runtime_scratch_removed"] = True
        record["cleanup_passed"] = True
        finish_lifecycle_phase("cleanup", "passed", "sandbox exited; HMAC-authenticated state/result evidence captured; sidecars and source scratch removed; private size-bounded tmpfs torn down with its mount namespace")
        start_lifecycle_phase("postcheck")
        require(record["containment_empty"] and record["sandbox_gate_passed"], "postcheck lacks proof of sandbox exit and complete containment")
        require(record["scratch_removed"] and record["runtime_scratch_removed"] and record["cleanup_passed"] and record["sandbox_cleanup_passed"], "postcheck observed incomplete cleanup")
        require(not (runner_env_path and runner_env_path.exists()) and not (log_path and log_path.exists()) and not (proof_result_path and proof_result_path.exists()), "postcheck found a run-owned sandbox sidecar")
        record["verified_authorizations"] = reverify_entry_authorizations(
            root, entry_name, entry, profile_targets_sha256
        )
        finish_lifecycle_phase("postcheck", "passed", "source/env/state hashes and exact result accounting match the approved contract")
        record["status"] = "PASS"
        record["reason"] = "registered child completed and exact result accounting matched the manifest"
    except RunnerBlocked as exc:
        record["status"] = "BLOCKED"
        record["reason"] = str(exc)
        if active_lifecycle_phase is not None:
            finish_lifecycle_phase(active_lifecycle_phase, "blocked", str(exc))
    except ChildCommandFailure as exc:
        record["status"] = "FAILED"
        record["reason"] = str(exc)
        if active_lifecycle_phase is not None:
            finish_lifecycle_phase(active_lifecycle_phase, "failed", record["reason"])
    except subprocess.TimeoutExpired:
        record["status"] = "FAILED"
        record["reason"] = "registered child exceeded its manifest timeout"
        record["containment_empty"] = True
        if active_lifecycle_phase is not None:
            finish_lifecycle_phase(active_lifecycle_phase, "failed", record["reason"])
    except ChildOutputLimitExceeded as exc:
        record["status"] = "FAILED"
        record["reason"] = str(exc)
        record["containment_empty"] = True
        if active_lifecycle_phase is not None:
            finish_lifecycle_phase(active_lifecycle_phase, "failed", record["reason"])
    except ChildProcessGroupLeak as exc:
        record["status"] = "FAILED"
        record["reason"] = str(exc)
        record["containment_empty"] = True
        if active_lifecycle_phase is not None:
            finish_lifecycle_phase(active_lifecycle_phase, "failed", record["reason"])
    except SandboxContainmentFailure as exc:
        record["status"] = "FAILED"
        record["reason"] = str(exc)
        record["containment_empty"] = False
        if active_lifecycle_phase is not None:
            finish_lifecycle_phase(active_lifecycle_phase, "failed", record["reason"])
    except Exception as exc:
        record["status"] = "FAILED"
        record["reason"] = f"unexpected runner failure: {exc.__class__.__name__}"
        if active_lifecycle_phase is not None:
            finish_lifecycle_phase(active_lifecycle_phase, "failed", record["reason"])
    finally:
        if active_lifecycle_phase is not None:
            unfinished_status = "blocked" if record["status"] == "BLOCKED" else "failed"
            finish_lifecycle_phase(active_lifecycle_phase, unfinished_status, record["reason"] or "lifecycle phase did not reach its completion condition")
        if record["lifecycle"]["cleanup"]["status"] == "not_started":
            if scratch is None and runner_env_path is None and log_path is None and not record["child_started"]:
                finish_lifecycle_phase("cleanup", "not_required", "no run-owned scratch or sandbox process was created")
            else:
                start_lifecycle_phase("cleanup")
        cgroup_cleanup_ok = cgroup_context is None and not cgroup_setup_attempted
        if cgroup_context is not None:
            try:
                cgroup_result = cleanup_run_cgroup_v2(cgroup_context)
                cgroup_cleanup_ok = bool(cgroup_result["empty"] and cgroup_result["removed"])
                record["cgroup_cleanup_passed"] = cgroup_cleanup_ok
                record["cgroup_memory_oom_delta"] = cgroup_result["memory_oom_delta"]
                if child_launch_state["started"]:
                    # The entire bubblewrap tree entered this cgroup before exec, and
                    # the sandbox cannot see cgroupfs or inherit its attach descriptor.
                    record["containment_empty"] = cgroup_cleanup_ok and child_launch_state["cgroup_attached_before_exec"]
                if any(value > 0 for value in cgroup_result["memory_oom_delta"].values()):
                    record["status"] = "FAILED"
                    record["reason"] = "per-run cgroup-v2 memory controller recorded OOM events"
            except Exception as cgroup_exc:
                cgroup_cleanup_ok = False
                record["cgroup_cleanup_passed"] = False
                record["containment_empty"] = False
                record["status"] = "FAILED"
                record["reason"] = f"per-run cgroup-v2 teardown could not be proven complete: {cgroup_exc.__class__.__name__}"
        elif cgroup_setup_attempted:
            try:
                require(not child_launch_state["started"], "child started without a returned cgroup-v2 context")
                require(expected_cgroup_name is not None and isinstance(profile, dict), "pending cgroup-v2 recovery identity is missing")
                incomplete_cgroup = Path(profile["sandbox"]["cgroup_v2_parent"]) / expected_cgroup_name
                if cgroup_creation_state["created_by_this_run"]:
                    if incomplete_cgroup.exists() or incomplete_cgroup.is_symlink():
                        require(not incomplete_cgroup.is_symlink() and incomplete_cgroup.is_dir(), "partially prepared cgroup-v2 path is unsafe")
                        require(read_cgroup_values(incomplete_cgroup / "cgroup.events").get("populated") == 0, "partially prepared cgroup-v2 unexpectedly contains a process")
                        require_cgroup_procs_empty(incomplete_cgroup / "cgroup.procs", "partially prepared cgroup-v2")
                        incomplete_cgroup.rmdir()
                        require(not incomplete_cgroup.exists(), "partially prepared cgroup-v2 could not be removed")
                    cgroup_cleanup_ok = True
                    record["cgroup_cleanup_passed"] = True
                else:
                    require(
                        not incomplete_cgroup.exists() and not incomplete_cgroup.is_symlink(),
                        "unowned/pre-existing cgroup-v2 path exists after this run's mkdir failed; will not remove it",
                    )
                    cgroup_cleanup_ok = True
                    record["cgroup_cleanup_passed"] = True
            except Exception as cgroup_exc:
                cgroup_cleanup_ok = False
                record["cgroup_cleanup_passed"] = False
                record["containment_empty"] = False
                record["status"] = "FAILED"
                record["reason"] = f"partially prepared cgroup-v2 teardown could not be proven complete: {cgroup_exc.__class__.__name__}"
        else:
            record["cgroup_cleanup_passed"] = not child_launch_state["started"]
        record["child_started"] = bool(record["child_started"] or child_launch_state["started"])
        if child_launch_state.get("pidns_inode") is not None and record["child_pid_namespace_inode"] is None:
            record["child_pid_namespace_inode"] = child_launch_state["pidns_inode"]
        if cgroup_context is not None:
            record["containment_empty"] = bool(cgroup_cleanup_ok and (not record["child_started"] or child_launch_state["cgroup_attached_before_exec"]))
        elif cgroup_setup_attempted:
            record["containment_empty"] = bool(cgroup_cleanup_ok and (not record["child_started"] or child_launch_state.get("namespace_empty", False)))
        else:
            record["containment_empty"] = bool(record["containment_empty"] or child_launch_state.get("namespace_empty", False) or not record["child_started"])
        preserve_for_recovery = bool((record["child_started"] and not record["containment_empty"]) or (cgroup_setup_attempted and not cgroup_cleanup_ok))
        cleanup_resources_ok = bool(not preserve_for_recovery and cgroup_cleanup_ok)
        if preserve_for_recovery:
            record["preserved_for_recovery"] = True
            try:
                write_sandbox_recovery_marker(run_id, scratch or SCRATCH_ROOT, record["reason"] or "process containment was not proven empty", cgroup_context["name"] if cgroup_context is not None else expected_cgroup_name)
                record["recovery_marker"] = str(RECOVERY_MARKER)
            except Exception as recovery_exc:
                record["status"] = "FAILED"
                record["reason"] = f"containment recovery barrier could not be persisted: {recovery_exc.__class__.__name__}"
        else:
            for temporary_path in (runner_env_path, log_path, proof_result_path):
                if temporary_path is not None:
                    try:
                        temporary_path.unlink(missing_ok=True)
                        require(not temporary_path.exists() and not temporary_path.is_symlink(), "run-owned sandbox temporary file could not be removed")
                    except Exception:
                        cleanup_resources_ok = False
        if scratch is not None and preserve_for_recovery:
            # Do not mutate or delete files that an uncontained child may still be using.
            record["scratch_removed"] = False
            record["runtime_scratch_removed"] = False
        elif scratch is not None:
            try:
                if record["child_started"] and record["fixture_counts_before"] and not record["fixture_counts_after"] and "db_targets" in locals():
                    base_path_for_cleanup = os.pathsep.join(["/usr/bin", "/bin"])
                    record["fixture_counts_after"] = collect_fixture_counts(
                        db_targets["admin"],
                        fixture_tables,
                        {"PATH": base_path_for_cleanup, "HOME": str(USER_HOME)},
                    )
                    record["fixture_count_delta"] = {
                        name: record["fixture_counts_after"][name] - record["fixture_counts_before"][name]
                        for name in fixture_tables
                    }
                    if record["fixture_count_delta"] != expected_fixture_delta:
                        record["status"] = "FAILED"
                        record["reason"] = "child failure/timeout left an unexpected fixture-count delta"
                # A failed/incomplete child stream has no trusted full-output digest.
                # Do not hash the child-mutable log pathname as a fallback.
                git_path = scratch / ".git"
                if record["git_metadata_sha256_before"] is not None and git_path.exists() and not git_path.is_symlink():
                    record["git_metadata_sha256_after"] = directory_digest(git_path)
                    if record["git_metadata_sha256_before"] != record["git_metadata_sha256_after"]:
                        record["status"] = "FAILED"
                        record["reason"] = "child modified the synthetic Git metadata"
                if sandbox_metadata is not None:
                    record["runner_local_state_before"] = sandbox_metadata["state_before"]
                    record["runner_local_state_after"] = sandbox_metadata["state_after"]
                    record["state_digests_before"] = record["runner_local_state_before"]
                    record["state_digests_after"] = record["runner_local_state_after"]
                    if record["runner_local_state_before"] != record["runner_local_state_after"]:
                        record["status"] = "FAILED"
                        record["reason"] = "isolated local application state differs after child completion"
                env_path = scratch / ".env"
                if record["test_env_sha256_before"] is not None:
                    env_after_info = private_regular_file(env_path, "generated isolated .env during cleanup")
                    require(stat.S_IMODE(env_after_info.st_mode) == 0o400, "child changed the generated .env file permissions")
                    record["test_env_sha256_after"] = file_sha256(env_path)
                    require(record["test_env_sha256_before"] == record["test_env_sha256_after"], "child modified the immutable test environment file")
                if "records" in locals() and "source_hash" in locals():
                    assert_scratch_root_contents(scratch, records)
                    final_source_hash, _ = tree_digest(scratch, exclude_runtime_root_files=True)
                    require(final_source_hash == source_hash, "isolated source snapshot changed before cleanup")
                manifest_check = scratch / MANIFEST_REL
                if manifest_check.exists() and "manifest_digest" in locals():
                    require(not manifest_check.is_symlink() and file_sha256(manifest_check, max_bytes=MAX_CONFIG_BYTES) == manifest_digest, "child modified the pinned proof manifest")
            except Exception as exc:
                record["status"] = "FAILED"
                record["reason"] = f"isolated workspace postcheck failed: {exc.__class__.__name__}"
            try:
                shutil.rmtree(scratch)
                record["scratch_removed"] = not scratch.exists()
            except OSError:
                record["scratch_removed"] = False
            record["runtime_scratch_removed"] = True
            if not record["scratch_removed"] or not record["runtime_scratch_removed"]:
                record["status"] = "FAILED"
                record["reason"] = "temporary proof workspace cleanup failed"
                cleanup_resources_ok = False
        else:
            record["scratch_removed"] = True
            record["runtime_scratch_removed"] = True
        record["cleanup_passed"] = bool(cleanup_resources_ok and record["scratch_removed"] and record["runtime_scratch_removed"] and record["containment_empty"])
        record["sandbox_cleanup_passed"] = bool(record["sandbox_cleanup_passed"] or (record["child_started"] and record["containment_empty"] and cleanup_resources_ok and record["cgroup_cleanup_passed"]))
        if not record["cleanup_passed"]:
            record["status"] = "FAILED"
            record["reason"] = "run-owned workspace cleanup or complete process containment could not be proven"
            # The normal path may have marked cleanup/postcheck as passed before
            # this finalizer verifies cgroup teardown, residual processes and
            # sidecar removal. A late failure must invalidate those phase results
            # too; otherwise the overall record says FAILED while its lifecycle
            # falsely reports cleanup and postcheck as passed.
            finish_lifecycle_phase(
                "cleanup",
                "failed",
                "final cleanup/containment verification did not prove complete teardown",
            )
            if record["lifecycle"]["postcheck"]["status"] == "passed":
                finish_lifecycle_phase(
                    "postcheck",
                    "failed",
                    "postcheck invalidated by final cleanup/containment failure",
                )
        cleanup_phase_status = "passed" if record["cleanup_passed"] else "failed"
        cleanup_phase_reason = "all run-owned sandbox temporaries and scratch were removed; containment is empty" if record["cleanup_passed"] else "cleanup or containment could not be proven complete"
        if record["lifecycle"]["cleanup"]["status"] in {"running", "not_started"}:
            finish_lifecycle_phase("cleanup", cleanup_phase_status, cleanup_phase_reason)
        for lifecycle_name, lifecycle_state in record["lifecycle"].items():
            if lifecycle_state["status"] == "not_started":
                lifecycle_state["status"] = "not_run"
                lifecycle_state["finished_at"] = utc_now()
                lifecycle_state["reason"] = "not reached because an earlier phase stopped the run"
        if build_lock_fd is not None:
            try:
                os.close(build_lock_fd)
            except OSError:
                record["status"] = "FAILED"
                record["reason"] = "project-wide build lock descriptor could not be closed"
        if lock_fd is not None:
            try:
                os.close(lock_fd)
            except OSError:
                record["status"] = "FAILED"
                record["reason"] = "proof lock descriptor could not be closed"
        # OOM deltas, descriptor-close failures and other finalizer checks can
        # reject the overall run after the in-band postcheck already passed.
        # The terminal lifecycle record must agree with the final run verdict.
        if record["status"] != "PASS" and record["lifecycle"]["postcheck"]["status"] == "passed":
            finish_lifecycle_phase(
                "postcheck",
                "failed",
                "postcheck invalidated by final run verdict: " + (record["reason"] or "final acceptance gate failed"),
            )
        record["finished_at"] = utc_now()
        try:
            report = write_result(record)
            report_persisted = True
            print(f"{record['status']}: {record['reason']}", file=sys.stderr)
            print(f"result={report}", file=sys.stderr)
        except Exception as exc:
            record["status"] = "FAILED"
            record["reason"] = f"result persistence failed: {exc.__class__.__name__}"
            print(f"FAILED: {record['reason']}", file=sys.stderr)
    return 0 if record["status"] == "PASS" and record["cleanup_passed"] and record["entry_cleanup_passed"] and record["cgroup_cleanup_passed"] and report_persisted else (78 if record["status"] == "BLOCKED" else 1)


def main() -> int:
    parser = argparse.ArgumentParser(description="Canonical, fail-closed Amai isolated proof runner")
    parser.add_argument("--entry", help="exact entrypoint name registered in config/proof_runner_manifest.toml")
    parser.add_argument("--kind", choices=("cargo_test", "proof_script"), help="restrict execution to one manifest entrypoint kind")
    parser.add_argument("--profile", default="local-disposable", help="name of a private profile under ~/.config/amai/proof-runner/profiles")
    parser.add_argument("--print-source-digest", action="store_true", help="print the source snapshot digest without running any child command")
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    if args.print_source_digest:
        try:
            digest, _ = tree_digest(root)
            print(digest)
            return 0
        except Exception as exc:
            print(f"BLOCKED: source fingerprint failed ({exc.__class__.__name__})", file=sys.stderr)
            return 78
    if not args.entry:
        parser.error("--entry is required unless --print-source-digest is used")
    nested_control_keys = (
        "AMAI_TEST_ISOLATED_LOCK_HELD",
        "AMAI_PROOF_RUNNER_LOCK_FD",
        "AMAI_PROOF_RUNNER_BUILD_LOCK_FD",
    )
    present_controls = [key for key in nested_control_keys if key in os.environ]
    if present_controls:
        print(
            "BLOCKED: nested canonical runner invocations are not supported in v1; "
            "register a leaf proof entrypoint instead (runner control variables are never authority)",
            file=sys.stderr,
        )
        return 78
    return run_entry(root, args.entry, args.profile, args.kind)


if __name__ == "__main__":
    raise SystemExit(main())
