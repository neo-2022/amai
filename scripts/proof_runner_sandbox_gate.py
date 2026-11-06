#!/usr/bin/env python3
"""Fail-closed sandbox gate/supervisor for the canonical Amai proof runner.

The registered command runs only after namespace, mount, network and resource checks.
Writable runtime state exists exclusively on a size-bounded tmpfs mounted by bubblewrap.
A final HMAC-authenticated control frame is emitted only after the child and its
descendants are gone; the child never inherits the control key or its input stream.
"""
from __future__ import annotations

import argparse
import base64
import ctypes
import errno
import hashlib
import hmac
import json
import os
import re
import resource
import selectors
import signal
import socket
import stat
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

MAX_ENV_BYTES = 1_048_576
MAX_RESULT_BYTES = 4 * 1_048_576
CONTROL_MARKER = b"\0AMAI_CONTROL_V1:"
WRITABLE_ROOT = Path("/run/amai/writable")
WRITABLE_DIRS = {
    "home": WRITABLE_ROOT / "home",
    "tmp": WRITABLE_ROOT / "tmp",
    "target": WRITABLE_ROOT / "target",
    "cargo-home": WRITABLE_ROOT / "cargo-home",
    ".amai": WRITABLE_ROOT / ".amai",
    "output": WRITABLE_ROOT / "output",
}
READ_ONLY_MOUNTS = {"/usr", "/workspace", "/run/amai/runner-env.json"}
REQUIRED_MOUNTS = {
    "/", "/usr", "/workspace", "/run/amai/runner-env.json",
    "/run/amai/writable", "/proc", "/dev", "/tmp",
}
OPTIONAL_DEVICE_MOUNTS = {"/dev/pts", "/dev/shm", "/dev/mqueue"}
AUXILIARY_TMPFS_BYTES = 16_777_216
AUXILIARY_TMP_INODES = 4_096
DEV_TMPFS_INODES = 1_024
# Linux capability numbers: CAP_SETPCAP=8 and CAP_SYS_ADMIN=21. These are
# temporarily present only in the private user namespace, solely so this
# trusted gate can set tmpfs nr_inodes limits. They are removed before the
# registered command is started.
CAP_SETPCAP = 8
CAP_SYS_ADMIN = 21
CLONE_NEWUSER = 0x10000000
GATE_MOUNT_CAPABILITIES = (1 << CAP_SETPCAP) | (1 << CAP_SYS_ADMIN)
LINUX_CAPABILITY_VERSION_3 = 0x20080522
PR_SET_NO_NEW_PRIVS = 38
PR_CAPBSET_DROP = 24
PR_CAP_AMBIENT = 47
PR_CAP_AMBIENT_CLEAR_ALL = 4
MS_RDONLY = 1
MS_NOSUID = 2
MS_NODEV = 4
MS_NOEXEC = 8
MS_SYNCHRONOUS = 16
MS_REMOUNT = 32
MS_MANDLOCK = 64
MS_DIRSYNC = 128
MS_NOSYMFOLLOW = 256
MS_NOATIME = 1024
MS_NODIRATIME = 2048
MS_RELATIME = 1 << 21
MS_I_VERSION = 1 << 23
MS_STRICTATIME = 1 << 24
MS_LAZYTIME = 1 << 25
PROTECTED_ENV_KEYS = {
    "BASH_ENV", "ENV", "IFS", "LD_PRELOAD", "LD_LIBRARY_PATH", "PYTHONPATH",
    "PYTHONHOME", "RUBYOPT", "PERL5OPT", "NODE_OPTIONS", "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_SYSTEM", "GIT_CONFIG_NOSYSTEM",
}


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def unescape_mount_field(value: str) -> str:
    return re.sub(r"\\([0-7]{3})", lambda match: chr(int(match.group(1), 8)), value)


def read_mounts() -> dict[str, tuple[str, set[str]]]:
    mounts: dict[str, tuple[str, set[str]]] = {}
    with open("/proc/self/mountinfo", "r", encoding="ascii") as handle:
        for line in handle:
            halves = line.rstrip("\n").split(" - ", 1)
            require(len(halves) == 2, "mountinfo record is malformed")
            left = halves[0].split()
            right = halves[1].split()
            require(len(left) >= 6 and len(right) >= 3, "mountinfo fields are incomplete")
            mountpoint = unescape_mount_field(left[4])
            options = set(left[5].split(","))
            filesystem = right[0]
            require(mountpoint not in mounts, "mount namespace contains duplicate mountpoint records")
            mounts[mountpoint] = (filesystem, options)
    return mounts


def assert_namespaces(args: argparse.Namespace) -> int:
    expected = {
        "user": args.host_user_ns,
        "mnt": args.host_mount_ns,
        "net": args.host_net_ns,
        "pid": args.host_pid_ns,
    }
    for namespace, host_inode in expected.items():
        require(host_inode.isdigit() and int(host_inode) > 0, "host namespace identity is malformed")
        current_inode = os.stat(f"/proc/self/ns/{namespace}").st_ino
        require(current_inode != int(host_inode), f"private {namespace} namespace was not created")
    return os.stat("/proc/self/ns/pid").st_ino


def assert_mount_policy(toolchain_mounted: bool, scratch_bytes: int) -> None:
    mounts = read_mounts()
    expected = REQUIRED_MOUNTS | ({"/opt/amai-rust"} if toolchain_mounted else set())
    unexpected = sorted(set(mounts) - expected - OPTIONAL_DEVICE_MOUNTS)
    missing = sorted(expected - set(mounts))
    require(not unexpected, "sandbox contains unapproved mountpoints")
    require(not missing, "sandbox is missing a required mountpoint")
    require(mounts["/"][0] == "tmpfs" and "ro" in mounts["/"][1], "sandbox root is not a read-only private tmpfs")
    require(mounts["/proc"][0] == "proc", "sandbox procfs is not private procfs")
    require(mounts["/dev"][0] == "tmpfs", "sandbox /dev is not isolated")
    require(mounts["/tmp"][0] == "tmpfs" and "rw" in mounts["/tmp"][1], "sandbox /tmp is not private writable tmpfs")
    tmp_stats = os.statvfs("/tmp")
    tmp_capacity = tmp_stats.f_blocks * tmp_stats.f_frsize
    require(0 < tmp_capacity <= 16_777_216, "sandbox /tmp exceeds the fixed 16 MiB auxiliary scratch budget")
    writable_mount = mounts["/run/amai/writable"]
    require(writable_mount[0] == "tmpfs" and "rw" in writable_mount[1], "runtime scratch is not a writable private tmpfs")
    writable_stats = os.statvfs(WRITABLE_ROOT)
    writable_capacity = writable_stats.f_blocks * writable_stats.f_frsize
    require(0 < writable_capacity <= scratch_bytes, "runtime tmpfs capacity exceeds the signed per-run byte limit")
    alias_targets = {"/bin": {"/usr/bin"}, "/sbin": {"/usr/sbin", "/usr/bin"}, "/lib": {"/usr/lib"}}
    for alias, targets in alias_targets.items():
        require(Path(alias).is_symlink() and str(Path(alias).resolve(strict=True)) in targets, "sandbox runtime symlink layout is not approved")
    lib64 = Path("/lib64")
    lib64_target = lib64.resolve(strict=True)
    require(lib64.is_symlink() and (lib64_target == Path("/usr/lib64") or lib64_target == Path("/usr/lib") or lib64_target.is_relative_to(Path("/usr/lib"))), "sandbox /lib64 alias escapes the read-only system library tree")
    ro_mounts = READ_ONLY_MOUNTS | ({"/opt/amai-rust"} if toolchain_mounted else set())
    for mountpoint in ro_mounts:
        require(mountpoint in mounts and "ro" in mounts[mountpoint][1], f"{mountpoint} is not mounted read-only")
    for mountpoint in OPTIONAL_DEVICE_MOUNTS:
        if mountpoint in mounts:
            expected_fs = {"/dev/pts": "devpts", "/dev/shm": "tmpfs", "/dev/mqueue": "mqueue"}[mountpoint]
            require(mounts[mountpoint][0] == expected_fs and "rw" in mounts[mountpoint][1], "optional device mount is not an isolated filesystem")
    # No host /etc, /home, /run, /var, /sys, service socket or host-backed writable
    # mount is admitted. Every child-writable tmpfs is bounded by the kernel before
    # the registered command starts; /run/amai/writable has the signed entry ceiling.


def read_capability_status() -> dict[str, int]:
    required = {"CapEff", "CapPrm", "CapInh", "CapBnd", "CapAmb"}
    found: dict[str, int] = {}
    for line in Path("/proc/self/status").read_text(encoding="ascii").splitlines():
        key, separator, value = line.partition(":")
        if separator and key in required:
            try:
                found[key] = int(value.strip(), 16)
            except ValueError as exc:
                raise RuntimeError("sandbox capability state is malformed") from exc
    require(set(found) == required, "sandbox capability state is incomplete")
    return found


def mount_flags_for_remount(options: set[str]) -> int:
    # Preserve the existing per-mount VFS flags. Unknown flags fail closed
    # rather than accidentally turning a restrictive mount permissive.
    flag_values = {
        "ro": MS_RDONLY,
        "nosuid": MS_NOSUID,
        "nodev": MS_NODEV,
        "noexec": MS_NOEXEC,
        "sync": MS_SYNCHRONOUS,
        "mand": MS_MANDLOCK,
        "dirsync": MS_DIRSYNC,
        "nosymfollow": MS_NOSYMFOLLOW,
        "noatime": MS_NOATIME,
        "nodiratime": MS_NODIRATIME,
        "relatime": MS_RELATIME,
        "iversion": MS_I_VERSION,
        "strictatime": MS_STRICTATIME,
        "lazytime": MS_LAZYTIME,
    }
    implied_defaults = {"rw", "suid", "dev", "exec", "async", "atime", "diratime"}
    flags = MS_REMOUNT
    for option in options:
        if option in implied_defaults:
            continue
        value = flag_values.get(option)
        require(value is not None, "tmpfs has an unrecognized mount flag; inode hardening cannot preserve its policy")
        flags |= value
    require("ro" not in options and "rw" in options, "refusing to remount a read-only tmpfs as writable")
    return flags


def remount_tmpfs_inode_limit(path: Path, max_bytes: int, inode_limit: int, mounts: dict[str, tuple[str, set[str]]]) -> None:
    mount = mounts.get(str(path))
    require(mount is not None and mount[0] == "tmpfs", "inode quota target is not an approved tmpfs mountpoint")
    require(type(max_bytes) is int and max_bytes > 0 and type(inode_limit) is int and inode_limit >= 2, "tmpfs byte/inode ceiling is invalid")
    page_size = os.sysconf("SC_PAGE_SIZE")
    require(type(page_size) is int and page_size > 0 and max_bytes % page_size == 0, "tmpfs byte ceiling must be page-aligned for exact kernel read-back")
    flags = mount_flags_for_remount(mount[1])
    data = f"size={max_bytes},nr_inodes={inode_limit}".encode("ascii")
    libc = ctypes.CDLL(None, use_errno=True)
    mount_call = libc.mount
    mount_call.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_ulong, ctypes.c_char_p)
    mount_call.restype = ctypes.c_int
    encoded_path = os.fsencode(path)
    if mount_call(b"tmpfs", encoded_path, b"tmpfs", flags, data) != 0:
        error_number = ctypes.get_errno()
        raise OSError(error_number, "could not set the kernel tmpfs byte/inode ceiling")
    usage = os.statvfs(path)
    actual_bytes = usage.f_blocks * usage.f_frsize
    require(usage.f_files == inode_limit, "kernel tmpfs inode count differs from the requested hard ceiling")
    require(usage.f_ffree <= usage.f_files and 0 < usage.f_files, "kernel tmpfs inode accounting is invalid")
    require(0 < actual_bytes <= max_bytes, "kernel tmpfs byte ceiling differs from the requested bound")


class _LinuxCapHeader(ctypes.Structure):
    _fields_ = (("version", ctypes.c_uint32), ("pid", ctypes.c_int))


class _LinuxCapData(ctypes.Structure):
    _fields_ = (("effective", ctypes.c_uint32), ("permitted", ctypes.c_uint32), ("inheritable", ctypes.c_uint32))


def _write_proc_control(path: Path, value: str, description: str) -> None:
    flags = os.O_WRONLY | os.O_CLOEXEC
    try:
        fd = os.open(path, flags)
        try:
            with os.fdopen(fd, "w", encoding="ascii", closefd=False) as handle:
                handle.write(value)
        finally:
            os.close(fd)
    except OSError as exc:
        raise RuntimeError(f"could not update {description}: {exc.__class__.__name__}") from None


def enter_nested_userns_and_drop_capabilities() -> None:
    """Reproduce bubblewrap's disable-userns sequence after mount hardening.

    Bubblewrap's --disable-userns creates another user namespace only after
    building the mount tree. A gate running in that second namespace cannot
    remount tmpfs owned by the first user namespace. The parent therefore omits
    --disable-userns and this fixed, hash-bound gate performs the same final
    sequence only after setting all kernel tmpfs quotas.
    """
    parent_uid = os.getuid()
    parent_gid = os.getgid()
    require(parent_uid >= 0 and parent_gid >= 0, "sandbox parent UID/GID is invalid")
    _write_proc_control(Path("/proc/sys/user/max_user_namespaces"), "1", "user.max_user_namespaces")

    libc = ctypes.CDLL(None, use_errno=True)
    unshare = libc.unshare
    unshare.argtypes = (ctypes.c_int,)
    unshare.restype = ctypes.c_int
    parent_userns_inode = os.stat("/proc/self/ns/user").st_ino
    if unshare(CLONE_NEWUSER) != 0:
        raise OSError(ctypes.get_errno(), "could not enter the final nested user namespace")
    child_userns_inode = os.stat("/proc/self/ns/user").st_ino
    require(child_userns_inode != parent_userns_inode, "final nested user namespace was not created")

    # Preserve the existing sandbox UID/GID inside the nested namespace, matching
    # bubblewrap's own disable-userns mapping. Deny setgroups before gid_map.
    setgroups_path = Path("/proc/self/setgroups")
    require(setgroups_path.is_file(), "nested user namespace setgroups control is unavailable")
    if setgroups_path.read_text(encoding="ascii").strip() != "deny":
        _write_proc_control(setgroups_path, "deny", "nested user namespace setgroups policy")
    _write_proc_control(Path("/proc/self/uid_map"), f"{parent_uid} {parent_uid} 1\n", "nested user namespace UID map")
    _write_proc_control(Path("/proc/self/gid_map"), f"{parent_gid} {parent_gid} 1\n", "nested user namespace GID map")
    require(Path("/proc/self/uid_map").read_text(encoding="ascii").strip() == f"{parent_uid} {parent_uid} 1", "nested user namespace UID map read-back differs")
    require(Path("/proc/self/gid_map").read_text(encoding="ascii").strip() == f"{parent_gid} {parent_gid} 1", "nested user namespace GID map read-back differs")
    require(os.getuid() == parent_uid and os.getgid() == parent_gid, "nested user namespace changed the sandbox UID/GID")
    if unshare(CLONE_NEWUSER) == 0:
        raise RuntimeError("nested user namespace creation was not disabled")
    if ctypes.get_errno() not in {errno.EPERM, errno.EUSERS, errno.ENOSPC}:
        raise OSError(ctypes.get_errno(), "nested user namespace denial returned an unexpected error")

    prctl = libc.prctl
    prctl.argtypes = (ctypes.c_int, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong, ctypes.c_ulong)
    prctl.restype = ctypes.c_int
    if prctl(PR_CAP_AMBIENT, PR_CAP_AMBIENT_CLEAR_ALL, 0, 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "could not clear nested-userns ambient capabilities")
    status = read_capability_status()
    require(status["CapEff"] & (1 << CAP_SETPCAP), "nested user namespace lacks CAP_SETPCAP for bounding-set teardown")
    cap_last_path = Path("/proc/sys/kernel/cap_last_cap")
    try:
        cap_last = int(cap_last_path.read_text(encoding="ascii").strip())
    except (OSError, ValueError) as exc:
        raise RuntimeError(f"kernel capability range is unavailable: {exc.__class__.__name__}") from None
    require(0 <= cap_last <= 255, "kernel capability range is implausible")
    # Drop everything except SETPCAP first; it is required for PR_CAPBSET_DROP
    # itself and therefore must be the final bounding-set entry removed.
    for capability in [cap for cap in range(cap_last + 1) if cap != CAP_SETPCAP] + [CAP_SETPCAP]:
        if status["CapBnd"] & (1 << capability):
            if prctl(PR_CAPBSET_DROP, capability, 0, 0, 0) != 0:
                raise OSError(ctypes.get_errno(), "could not clear nested-userns capability bounding set")

    header = _LinuxCapHeader(LINUX_CAPABILITY_VERSION_3, 0)
    data = (_LinuxCapData * 2)()
    capset = libc.capset
    capset.argtypes = (ctypes.POINTER(_LinuxCapHeader), ctypes.POINTER(_LinuxCapData))
    capset.restype = ctypes.c_int
    if capset(ctypes.byref(header), ctypes.cast(data, ctypes.POINTER(_LinuxCapData))) != 0:
        raise OSError(ctypes.get_errno(), "could not clear nested-userns capability sets")
    if prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "could not set no_new_privs after userns lockdown")
    final_status = read_capability_status()
    require(all(final_status[field] == 0 for field in ("CapEff", "CapPrm", "CapInh", "CapBnd", "CapAmb")), "a capability survived nested-userns lockdown")
    no_new_privs_line = next((line for line in Path("/proc/self/status").read_text(encoding="ascii").splitlines() if line.startswith("NoNewPrivs:")), None)
    require(no_new_privs_line == "NoNewPrivs:\t1", "nested-userns lockdown did not enable no_new_privs")

def enforce_kernel_tmpfs_quotas(args: argparse.Namespace) -> None:
    """Set hard byte+inode limits on every writable tmpfs reachable by the child."""
    status = read_capability_status()
    require(status["CapEff"] == GATE_MOUNT_CAPABILITIES and status["CapPrm"] == GATE_MOUNT_CAPABILITIES, "sandbox gate lacks exactly the two temporary namespace-scoped mount capabilities in its effective/permitted sets")
    # bubblewrap may clear the capability bounding set while switching into
    # --unshare-user; an empty/subset bounding set is safer and still supports
    # the remount because CAP_SYS_ADMIN is effective in the owning userns.
    require((status["CapBnd"] & ~GATE_MOUNT_CAPABILITIES) == 0, "sandbox gate bounding set contains capabilities beyond the temporary mount set")
    require(status["CapInh"] == 0 and status["CapAmb"] == 0, "sandbox gate inherited or ambient capabilities before mount hardening")
    mounts = read_mounts()
    remount_tmpfs_inode_limit(WRITABLE_ROOT, args.scratch_bytes, args.scratch_entries + 1, mounts)
    remount_tmpfs_inode_limit(Path("/tmp"), AUXILIARY_TMPFS_BYTES, AUXILIARY_TMP_INODES + 1, mounts)
    remount_tmpfs_inode_limit(Path("/dev"), AUXILIARY_TMPFS_BYTES, DEV_TMPFS_INODES, mounts)
    if "/dev/shm" in mounts:
        remount_tmpfs_inode_limit(Path("/dev/shm"), AUXILIARY_TMPFS_BYTES, AUXILIARY_TMP_INODES + 1, mounts)
    enter_nested_userns_and_drop_capabilities()


def assert_network_policy() -> None:
    names = {name for _, name in socket.if_nameindex()}
    require(names.issubset({"lo"}), "sandbox has a non-loopback network interface")
    for route_file in ("/proc/net/route", "/proc/net/ipv6_route"):
        try:
            lines = Path(route_file).read_text(encoding="ascii").splitlines()
        except FileNotFoundError:
            continue
        except OSError as exc:
            raise RuntimeError("network routing state is not readable") from exc
        rows = lines[1:] if route_file == "/proc/net/route" else lines
        for row in rows:
            fields = row.split()
            if not fields:
                continue
            if route_file == "/proc/net/route":
                require(len(fields) >= 2 and fields[1] != "00000000", "sandbox has an IPv4 default route")
            elif len(fields) >= 2:
                require(not (fields[0] == "0" * 32 and fields[1].lower() == "00"), "sandbox has an IPv6 default route")


def load_environment(path: Path, expected_digest: str, toolchain_mounted: bool) -> dict[str, str]:
    descriptor = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0))
    try:
        info = os.fstat(descriptor)
        require(stat.S_ISREG(info.st_mode) and stat.S_IMODE(info.st_mode) == 0o400, "sandbox env source type/mode is invalid")
        require(0 < info.st_size <= MAX_ENV_BYTES, "sandbox env source exceeds its size limit")
        chunks: list[bytes] = []
        remaining = info.st_size
        while remaining:
            chunk = os.read(descriptor, min(65_536, remaining))
            require(bool(chunk), "sandbox env source was truncated while reading")
            chunks.append(chunk)
            remaining -= len(chunk)
        content = b"".join(chunks)
    finally:
        os.close(descriptor)
    require(hashlib.sha256(content).hexdigest() == expected_digest, "sandbox env source hash mismatch")
    try:
        decoded = json.loads(content.decode("utf-8"))
    except (UnicodeError, json.JSONDecodeError) as exc:
        raise RuntimeError("sandbox env source is invalid JSON") from exc
    require(isinstance(decoded, dict) and bool(decoded), "sandbox env source is not a non-empty object")
    environment: dict[str, str] = {}
    for key, value in decoded.items():
        require(isinstance(key, str) and re.fullmatch(r"[A-Z_][A-Z0-9_]*", key), "sandbox env source contains an invalid key")
        require(key not in PROTECTED_ENV_KEYS and not key.startswith("LD_"), "sandbox env source attempts to override a protected runtime variable")
        require(isinstance(value, str) and "\0" not in value, "sandbox env source contains a non-string or NUL value")
        environment[key] = value
    required = {
        "PATH": "/opt/amai-rust/bin:/usr/bin:/bin" if toolchain_mounted else "/usr/bin:/bin",
        "HOME": "/run/amai/writable/home",
        "TMPDIR": "/run/amai/writable/tmp",
        "XDG_CONFIG_HOME": "/run/amai/writable/home/.config",
        "XDG_CACHE_HOME": "/run/amai/writable/home/.cache",
        "CARGO_HOME": "/run/amai/writable/cargo-home",
        "CARGO_TARGET_DIR": "/run/amai/writable/target",
        "AMI_EDGE_CACHE_PATH": "/run/amai/writable/.amai/edge-cache.sqlite3",
        "AMAI_PROOF_RESULT_PATH": "/run/amai/writable/output/proof-result.json",
    }
    for key, value in required.items():
        require(environment.get(key) == value, f"sandbox environment has an invalid {key} value")
    return environment


def set_resource_limits(args: argparse.Namespace) -> None:
    limits = (
        ("cpu", resource.RLIMIT_CPU, args.cpu_seconds, args.cpu_seconds),
        ("address space", resource.RLIMIT_AS, args.address_space_bytes, args.address_space_bytes),
        ("process count", resource.RLIMIT_NPROC, args.process_count, args.process_count),
        ("file size", resource.RLIMIT_FSIZE, args.file_size_bytes, args.file_size_bytes),
        ("open files", resource.RLIMIT_NOFILE, args.open_files, args.open_files),
        ("core size", resource.RLIMIT_CORE, 0, 0),
    )
    for label, resource_id, soft, hard in limits:
        try:
            _, inherited_hard = resource.getrlimit(resource_id)
            if inherited_hard != resource.RLIM_INFINITY:
                require(hard <= inherited_hard, f"inherited hard {label} limit is lower than the signed policy")
            resource.setrlimit(resource_id, (soft, hard))
            require(resource.getrlimit(resource_id) == (soft, hard), f"effective {label} limit differs from the signed policy")
        except (OSError, ValueError) as exc:
            raise RuntimeError(f"could not enforce {label} limit") from exc


def _raise_directory_walk_error(error: OSError) -> None:
    raise RuntimeError("runtime state directory traversal failed") from error


def bounded_file_sha256(path: Path, max_bytes: int, aggregate_bytes: list[int]) -> str:
    """Hash one regular file incrementally without materializing it in memory."""
    flags = os.O_RDONLY | os.O_CLOEXEC | getattr(os, "O_NOFOLLOW", 0)
    descriptor = os.open(path, flags)
    digest = hashlib.sha256()
    file_bytes = 0
    try:
        before = os.fstat(descriptor)
        require(stat.S_ISREG(before.st_mode), "runtime state contains a non-regular file")
        require(0 <= before.st_size <= max_bytes, "runtime state file exceeds the signed byte budget")
        while True:
            read_limit = min(1_048_576, max(1, max_bytes - file_bytes + 1), max(1, max_bytes - aggregate_bytes[0] + 1))
            chunk = os.read(descriptor, read_limit)
            if not chunk:
                break
            file_bytes += len(chunk)
            aggregate_bytes[0] += len(chunk)
            require(file_bytes <= max_bytes, "runtime state file grew beyond the signed byte budget")
            require(aggregate_bytes[0] <= max_bytes, "runtime state tree grew beyond the signed aggregate byte budget")
            digest.update(chunk)
        after = os.fstat(descriptor)
        require(
            (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns)
            == (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns, after.st_ctime_ns)
            and file_bytes == before.st_size,
            "runtime state file changed while being hashed",
        )
    finally:
        os.close(descriptor)
    return digest.hexdigest()


def read_bounded_regular_file(path: Path, max_bytes: int, description: str) -> bytes:
    """Read a small result file with an enforced pre-read and streaming size cap."""
    descriptor = os.open(path, os.O_RDONLY | os.O_CLOEXEC | getattr(os, "O_NOFOLLOW", 0))
    chunks: list[bytes] = []
    total = 0
    try:
        before = os.fstat(descriptor)
        require(stat.S_ISREG(before.st_mode), f"{description} is not a regular file")
        require(0 <= before.st_size <= max_bytes, f"{description} exceeds its fixed byte limit")
        while True:
            chunk = os.read(descriptor, min(65_536, max(1, max_bytes - total + 1)))
            if not chunk:
                break
            total += len(chunk)
            require(total <= max_bytes, f"{description} grew beyond its fixed byte limit")
            chunks.append(chunk)
        after = os.fstat(descriptor)
        require(
            (before.st_dev, before.st_ino, before.st_size, before.st_mtime_ns, before.st_ctime_ns)
            == (after.st_dev, after.st_ino, after.st_size, after.st_mtime_ns, after.st_ctime_ns)
            and total == before.st_size,
            f"{description} changed while being read",
        )
    finally:
        os.close(descriptor)
    return b"".join(chunks)


def directory_digest(path: Path, max_bytes: int, max_entries: int) -> str:
    require(path.exists() and not path.is_symlink() and path.is_dir(), "runtime state path is missing or unsafe")
    root_info = path.stat(follow_symlinks=False)
    require(stat.S_ISDIR(root_info.st_mode), "runtime state root is not a directory")
    digest = hashlib.sha256()
    digest.update(b"./\0" + oct(stat.S_IMODE(root_info.st_mode) & 0o777).encode("ascii") + b"\n")
    pending = [path]
    visited_entries = 0
    total_bytes = [0]
    while pending:
        current = pending.pop()
        try:
            with os.scandir(current) as iterator:
                entries = []
                for entry in iterator:
                    visited_entries += 1
                    require(visited_entries <= max_entries, "runtime state exceeded its signed entry budget during digest")
                    entries.append(entry)
        except OSError as exc:
            _raise_directory_walk_error(exc)
        entries.sort(key=lambda entry: entry.name)
        directories = []
        files = []
        for entry in entries:
            child = Path(entry.path)
            require(not entry.is_symlink(), "runtime state contains a symlink")
            info = entry.stat(follow_symlinks=False)
            if stat.S_ISDIR(info.st_mode):
                directories.append((entry.name, child, info))
            elif stat.S_ISREG(info.st_mode):
                files.append((entry.name, child, info))
            else:
                raise RuntimeError("runtime state contains a symlink or special filesystem object")
        for name, child, info in directories:
            digest.update(child.relative_to(path).as_posix().encode("utf-8") + b"/\0")
            digest.update(oct(stat.S_IMODE(info.st_mode) & 0o777).encode("ascii") + b"\n")
        pending.extend(reversed([child for _, child, _ in directories]))
        for _, child, info in files:
            digest.update(child.relative_to(path).as_posix().encode("utf-8") + b"\0")
            digest.update(bounded_file_sha256(child, max_bytes, total_bytes).encode("ascii") + b"\0")
            digest.update(oct(stat.S_IMODE(info.st_mode) & 0o777).encode("ascii") + b"\n")
    return digest.hexdigest()


def measure_runtime(root: Path, max_bytes: int, max_entries: int) -> tuple[int, int]:
    pending = [root]
    total_bytes = 0
    entries = 0
    while pending:
        current = pending.pop()
        with os.scandir(current) as iterator:
            for entry in iterator:
                entries += 1
                require(entries <= max_entries, "runtime tmpfs exceeded its signed entry budget")
                info = entry.stat(follow_symlinks=False)
                if stat.S_ISDIR(info.st_mode):
                    pending.append(Path(entry.path))
                elif stat.S_ISREG(info.st_mode):
                    total_bytes += info.st_size
                    require(total_bytes <= max_bytes, "runtime tmpfs exceeded its signed byte budget")
                else:
                    raise RuntimeError("runtime tmpfs contains a symlink or special filesystem object")
    return total_bytes, entries


def disable_dumpability() -> None:
    # Stop a same-UID child from opening /proc/<supervisor>/fd or reading the
    # in-memory control key while the authenticated completion frame is prepared.
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.prctl(4, 0, 0, 0, 0) != 0:  # PR_SET_DUMPABLE = 4
        error_number = ctypes.get_errno()
        raise OSError(error_number, "prctl(PR_SET_DUMPABLE, 0) failed")


def read_control_key() -> bytes:
    key = sys.stdin.buffer.read(33)
    require(len(key) == 32, "parent control-key channel did not provide exactly 32 bytes")
    return key


def proc_pids() -> set[int]:
    pids: set[int] = set()
    with os.scandir("/proc") as iterator:
        for entry in iterator:
            if entry.name.isdigit():
                pids.add(int(entry.name))
    return pids


def kill_other_sandbox_processes() -> bool:
    self_pid = os.getpid()
    deadline = time.monotonic() + 5.0
    empty_scans = 0
    while time.monotonic() < deadline:
        # As PID-namespace init, reap orphaned descendants adopted after their
        # original parents exited. Zombies must not make an otherwise-empty tree
        # look live forever or escape the completion check.
        while True:
            try:
                reaped_pid, _ = os.waitpid(-1, os.WNOHANG)
            except ChildProcessError:
                break
            if reaped_pid == 0:
                break
        pids = proc_pids()
        extras = pids - {1, self_pid}
        for pid in extras:
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            except PermissionError:
                return False
        current = proc_pids()
        if current.issubset({1, self_pid}):
            empty_scans += 1
            if empty_scans >= 3:
                return True
        else:
            empty_scans = 0
        time.sleep(0.05)
    return False


def send_authenticated_metadata(key: bytes, metadata: dict[str, Any]) -> None:
    payload = json.dumps(metadata, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    require(len(payload) <= 6 * 1_048_576, "sandbox metadata exceeds its fixed limit")
    tag = hmac.new(key, payload, hashlib.sha256).hexdigest().encode("ascii")
    frame = CONTROL_MARKER + base64.b64encode(payload) + b":" + tag + b"\n"
    sys.stdout.buffer.write(frame)
    sys.stdout.buffer.flush()


def main() -> int:
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--token", required=True)
    parser.add_argument("--host-user-ns", required=True)
    parser.add_argument("--host-mount-ns", required=True)
    parser.add_argument("--host-net-ns", required=True)
    parser.add_argument("--host-pid-ns", required=True)
    parser.add_argument("--env-sha256", required=True)
    parser.add_argument("--cpu-seconds", type=int, required=True)
    parser.add_argument("--address-space-bytes", type=int, required=True)
    parser.add_argument("--process-count", type=int, required=True)
    parser.add_argument("--file-size-bytes", type=int, required=True)
    parser.add_argument("--open-files", type=int, required=True)
    parser.add_argument("--scratch-bytes", type=int, required=True)
    parser.add_argument("--scratch-entries", type=int, required=True)
    parser.add_argument("--max-output-bytes", type=int, required=True)
    parser.add_argument("--timeout-seconds", type=int, required=True)
    parser.add_argument("--env-file", default="/run/amai/runner-env.json")
    parser.add_argument("--toolchain-mounted", choices=("yes", "no"), required=True)
    cli = sys.argv[1:]
    require("--" in cli, "sandbox gate has no child-command separator")
    split_at = cli.index("--")
    args = parser.parse_args(cli[:split_at])
    child_argv = cli[split_at + 1:]
    require(re.fullmatch(r"[a-f0-9]{32}", args.token) is not None, "sandbox gate token is malformed")
    require(re.fullmatch(r"[a-f0-9]{64}", args.env_sha256) is not None, "sandbox environment digest is malformed")
    require(bool(child_argv) and all("\0" not in arg for arg in child_argv), "sandbox child command is malformed")
    require(args.scratch_bytes >= 16_777_216 and args.scratch_entries >= 100, "sandbox scratch limits are below the supported minimum")
    try:
        pidns_inode = assert_namespaces(args)
        assert_mount_policy(args.toolchain_mounted == "yes", args.scratch_bytes)
        assert_network_policy()
        enforce_kernel_tmpfs_quotas(args)
        # The private tmpfs quotas are now kernel-enforced and the gate has
        # dropped every capability before accepting control material or
        # executing the registered leaf command.
        key = read_control_key()
        require((Path("/opt/amai-rust/bin/cargo").is_file() and args.toolchain_mounted == "yes") or args.toolchain_mounted == "no", "pinned toolchain is not mounted at its sandbox path")
        environment = load_environment(Path(args.env_file), args.env_sha256, args.toolchain_mounted == "yes")
        require(WRITABLE_ROOT.is_dir() and not WRITABLE_ROOT.is_symlink(), "private writable tmpfs root is missing or unsafe")
        require(stat.S_IMODE(WRITABLE_ROOT.stat(follow_symlinks=False).st_mode) == 0o700, "private writable tmpfs root mode is not 0700")
        for path in WRITABLE_DIRS.values():
            path.mkdir(mode=0o700)
        if args.toolchain_mounted == "yes":
            require(environment["PATH"].startswith("/opt/amai-rust/bin:"), "Cargo entry PATH is not bound to the pinned toolchain")
        else:
            require("/opt/amai-rust/bin" not in environment["PATH"], "non-Cargo entry was given a toolchain mount path")
        usage_before = measure_runtime(WRITABLE_ROOT, args.scratch_bytes, args.scratch_entries)
        state_before = {
            "home": directory_digest(WRITABLE_DIRS["home"], args.scratch_bytes, args.scratch_entries),
            "tmp": directory_digest(WRITABLE_DIRS["tmp"], args.scratch_bytes, args.scratch_entries),
            ".amai": directory_digest(WRITABLE_DIRS[".amai"], args.scratch_bytes, args.scratch_entries),
        }
        set_resource_limits(args)
        os.environ.clear()
        os.environ.update(environment)
        disable_dumpability()
        sys.stdout.write(f"AMAI_SANDBOX_GATE_PASS:{args.token}:{pidns_inode}\n")
        sys.stdout.flush()
        started = time.monotonic()
        supervisor_status = "completed"
        exit_code: int | None = None
        bytes_forwarded = 0
        with subprocess.Popen(
            child_argv,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            env=environment,
            cwd="/workspace",
            close_fds=True,
            start_new_session=True,
            bufsize=0,
        ) as child:
            require(child.stdout is not None, "registered child output pipe was not created")
            selector = selectors.DefaultSelector()
            selector.register(child.stdout, selectors.EVENT_READ)
            try:
                while True:
                    elapsed = time.monotonic() - started
                    if elapsed >= args.timeout_seconds:
                        supervisor_status = "timeout"
                        try:
                            os.killpg(child.pid, signal.SIGKILL)
                        except ProcessLookupError:
                            pass
                        break
                    events = selector.select(0.1)
                    for key_event, _ in events:
                        chunk = os.read(key_event.fileobj.fileno(), 65_536)
                        if not chunk:
                            selector.unregister(key_event.fileobj)
                            continue
                        bytes_forwarded += len(chunk)
                        if bytes_forwarded > args.max_output_bytes:
                            supervisor_status = "output_limit"
                            try:
                                os.killpg(child.pid, signal.SIGKILL)
                            except ProcessLookupError:
                                pass
                            break
                        sys.stdout.buffer.write(chunk)
                        sys.stdout.buffer.flush()
                    if supervisor_status != "completed":
                        break
                    if elapsed % 0.25 < 0.12:
                        try:
                            measure_runtime(WRITABLE_ROOT, args.scratch_bytes, args.scratch_entries)
                        except (OSError, RuntimeError):
                            supervisor_status = "scratch_limit"
                            try:
                                os.killpg(child.pid, signal.SIGKILL)
                            except ProcessLookupError:
                                pass
                            break
                    if child.poll() is not None and not selector.get_map():
                        break
                try:
                    exit_code = child.wait(timeout=2.0)
                except subprocess.TimeoutExpired:
                    try:
                        os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                    try:
                        exit_code = child.wait(timeout=2.0)
                    except subprocess.TimeoutExpired:
                        supervisor_status = "containment_failure"
                # Drain any bytes the registered child wrote before exiting.
                while selector.get_map():
                    events = selector.select(0.05)
                    if not events:
                        if child.poll() is not None:
                            break
                        continue
                    for key_event, _ in events:
                        chunk = os.read(key_event.fileobj.fileno(), 65_536)
                        if not chunk:
                            selector.unregister(key_event.fileobj)
                            continue
                        bytes_forwarded += len(chunk)
                        if bytes_forwarded <= args.max_output_bytes:
                            sys.stdout.buffer.write(chunk)
                            sys.stdout.buffer.flush()
                        else:
                            supervisor_status = "output_limit"
                if child.poll() is not None:
                    exit_code = child.returncode
            finally:
                selector.close()
        contained_tree_empty = kill_other_sandbox_processes()
        if not contained_tree_empty:
            supervisor_status = "containment_failure"
        if supervisor_status == "containment_failure":
            return 79
        usage_after = measure_runtime(WRITABLE_ROOT, args.scratch_bytes, args.scratch_entries)
        state_after = {
            "home": directory_digest(WRITABLE_DIRS["home"], args.scratch_bytes, args.scratch_entries),
            "tmp": directory_digest(WRITABLE_DIRS["tmp"], args.scratch_bytes, args.scratch_entries),
            ".amai": directory_digest(WRITABLE_DIRS[".amai"], args.scratch_bytes, args.scratch_entries),
        }
        result_path = WRITABLE_DIRS["output"] / "proof-result.json"
        result_b64: str | None = None
        if result_path.exists() or result_path.is_symlink():
            require(not result_path.is_symlink() and result_path.is_file(), "proof result must be a regular file")
            result_bytes = read_bounded_regular_file(result_path, MAX_RESULT_BYTES, "proof result")
            require(len(result_bytes) <= MAX_RESULT_BYTES, "proof result exceeds its fixed size limit")
            result_b64 = base64.b64encode(result_bytes).decode("ascii")
        if isinstance(exit_code, int) and exit_code < 0:
            exit_code = 128 + (-exit_code)
        metadata = {
            "schema_version": 1,
            "token": args.token,
            "pidns_inode": pidns_inode,
            "supervisor_status": supervisor_status,
            "exit_code": exit_code,
            "runtime_seconds": round(time.monotonic() - started, 3),
            "state_before": state_before,
            "state_after": state_after,
            "runtime_bytes": usage_after[0],
            "runtime_entries": usage_after[1],
            "proof_result_b64": result_b64,
        }
        send_authenticated_metadata(key, metadata)
        return exit_code if isinstance(exit_code, int) and supervisor_status == "completed" else 1
    except BaseException as exc:
        # Never print any environment values, key material, or command arguments.
        sys.stderr.write(f"BLOCKED: sandbox gate failed ({exc.__class__.__name__})\n")
        sys.stderr.flush()
        return 78


if __name__ == "__main__":
    raise SystemExit(main())
