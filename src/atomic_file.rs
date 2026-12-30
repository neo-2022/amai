use anyhow::{Context, Result, anyhow, bail};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(test)]
use uuid::Uuid;

#[cfg(unix)]
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};

pub(crate) fn lifecycle_state_root() -> Result<PathBuf> {
    #[cfg(test)]
    {
        if let Some(explicit) = std::env::var_os("AMAI_CLIENT_LIFECYCLE_HOME") {
            let path = PathBuf::from(explicit);
            if !path.is_absolute() {
                bail!(
                    "AMAI_CLIENT_LIFECYCLE_HOME must be absolute: {}",
                    path.display()
                );
            }
            return Ok(path);
        }
        return Ok(
            std::env::temp_dir().join(format!("amai-test-client-lifecycle-{}", std::process::id()))
        );
    }
    #[cfg(not(test))]
    {
        if let Some(explicit) = std::env::var_os("AMAI_CLIENT_LIFECYCLE_HOME") {
            let path = PathBuf::from(explicit);
            if !path.is_absolute() {
                bail!(
                    "AMAI_CLIENT_LIFECYCLE_HOME must be absolute: {}",
                    path.display()
                );
            }
            return Ok(path);
        }
        let home =
            dirs::home_dir().ok_or_else(|| anyhow!("failed to resolve user home directory"))?;
        let state_home = if let Some(value) = std::env::var_os("XDG_STATE_HOME") {
            let path = PathBuf::from(value);
            if !path.is_absolute() {
                bail!("XDG_STATE_HOME must be absolute: {}", path.display());
            }
            path
        } else {
            home.join(".local/state")
        };
        Ok(state_home.join("amai/client-lifecycle"))
    }
}

pub(crate) fn lock_path_for_target(target: &Path) -> Result<PathBuf> {
    let target = absolute(target)?;
    let identity_path = if target.is_symlink() {
        fs::canonicalize(&target)
            .with_context(|| format!("refusing dangling target symlink {}", target.display()))?
    } else if target.exists() {
        fs::canonicalize(&target)
            .with_context(|| format!("failed to resolve lock target {}", target.display()))?
    } else {
        let parent = target
            .parent()
            .ok_or_else(|| anyhow!("target has no parent: {}", target.display()))?;
        if parent.exists() {
            fs::canonicalize(parent)
                .with_context(|| format!("failed to resolve target parent {}", parent.display()))?
                .join(
                    target
                        .file_name()
                        .ok_or_else(|| anyhow!("target has no file name: {}", target.display()))?,
                )
        } else {
            target
        }
    };
    let digest = hex::encode(Sha256::digest(identity_path.to_string_lossy().as_bytes()));
    let state_root = lifecycle_state_root()?;
    ensure_private_directory(&state_root)?;
    let lock_root = state_root.join("config-locks");
    ensure_private_directory(&lock_root)?;
    Ok(lock_root.join(format!("{digest}.lock")))
}

fn absolute(path: &Path) -> Result<PathBuf> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        Ok(std::env::current_dir()
            .context("failed to resolve current directory for atomic file operation")?
            .join(path))
    }
}

#[cfg(target_os = "linux")]
fn effective_uid_gid() -> Result<(u32, u32)> {
    let status = fs::read_to_string("/proc/self/status")
        .context("cannot verify effective file ownership: /proc/self/status is unavailable")?;
    let parse_effective = |label: &str| -> Result<u32> {
        let line = status
            .lines()
            .find(|line| line.starts_with(label))
            .ok_or_else(|| anyhow!("cannot verify effective file ownership: missing {label}"))?;
        line.split_whitespace()
            .nth(2)
            .ok_or_else(|| anyhow!("cannot verify effective file ownership: malformed {label}"))?
            .parse::<u32>()
            .with_context(|| format!("cannot parse effective {label}"))
    };
    Ok((parse_effective("Uid:")?, parse_effective("Gid:")?))
}

#[cfg(all(unix, not(target_os = "linux")))]
fn effective_uid_gid() -> Result<(u32, u32)> {
    let uid = Command::new("id")
        .arg("-u")
        .output()
        .context("cannot verify effective UID: id -u failed to start")?;
    let gid = Command::new("id")
        .arg("-g")
        .output()
        .context("cannot verify effective GID: id -g failed to start")?;
    if !uid.status.success() || !gid.status.success() {
        bail!("cannot verify effective UID/GID before atomic replacement");
    }
    let uid = String::from_utf8_lossy(&uid.stdout)
        .trim()
        .parse::<u32>()
        .context("cannot parse effective UID")?;
    let gid = String::from_utf8_lossy(&gid.stdout)
        .trim()
        .parse::<u32>()
        .context("cannot parse effective GID")?;
    Ok((uid, gid))
}

#[cfg(not(unix))]
fn effective_uid_gid() -> Result<(u32, u32)> {
    Ok((0, 0))
}

#[cfg(unix)]
fn verify_owner(metadata: &fs::Metadata, path: &Path) -> Result<()> {
    let (uid, gid) = effective_uid_gid()?;
    if metadata.uid() != uid || metadata.gid() != gid {
        bail!(
            "refusing to replace {}: owner/group {}:{} does not match effective {}:{}",
            path.display(),
            metadata.uid(),
            metadata.gid(),
            uid,
            gid
        );
    }
    Ok(())
}

#[cfg(not(unix))]
fn verify_owner(_metadata: &fs::Metadata, _path: &Path) -> Result<()> {
    Ok(())
}

pub(crate) fn ensure_private_directory(path: &Path) -> Result<()> {
    if path.is_symlink() {
        bail!("refusing symlink state directory {}", path.display());
    }
    fs::create_dir_all(path)
        .with_context(|| format!("failed to create state directory {}", path.display()))?;
    let metadata = fs::metadata(path)
        .with_context(|| format!("failed to inspect state directory {}", path.display()))?;
    verify_owner(&metadata, path)?;
    #[cfg(unix)]
    {
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
            .with_context(|| format!("failed to secure state directory {}", path.display()))?;
    }
    Ok(())
}

fn canonical_allowed_root(root: Option<&Path>) -> Result<Option<PathBuf>> {
    root.map(|root| {
        fs::canonicalize(root)
            .with_context(|| format!("failed to resolve allowed root {}", root.display()))
    })
    .transpose()
}

fn ensure_under_root(path: &Path, root: Option<&Path>, label: &str) -> Result<()> {
    if let Some(root) = root {
        if !path.starts_with(root) {
            bail!(
                "refusing {label} outside allowed root {}: {}",
                root.display(),
                path.display()
            );
        }
    }
    Ok(())
}

pub(crate) fn replace(
    path: &Path,
    bytes: &[u8],
    default_mode: u32,
    allowed_root: Option<&Path>,
) -> Result<()> {
    replace_with_writer(path, default_mode, allowed_root, |file| {
        file.write_all(bytes)
            .context("failed to write replacement bytes")
    })
}

/// Atomically replace a file while writing its contents incrementally.
///
/// The writer callback receives the private temporary file. If it fails, the partial file is
/// removed and the existing target is left untouched. On success, contents and parent directory
/// are synced before the function returns, just like [`replace`].
pub(crate) fn replace_with_writer<F>(
    path: &Path,
    default_mode: u32,
    allowed_root: Option<&Path>,
    write_contents: F,
) -> Result<()>
where
    F: FnOnce(&mut File) -> Result<()>,
{
    let requested = absolute(path)?;
    let allowed_root = canonical_allowed_root(allowed_root)?;
    let requested_parent = requested
        .parent()
        .ok_or_else(|| anyhow!("target has no parent: {}", requested.display()))?;

    if let Some(root) = allowed_root.as_deref() {
        let mut existing_ancestor = requested_parent.to_path_buf();
        while !existing_ancestor.exists() {
            existing_ancestor = existing_ancestor
                .parent()
                .ok_or_else(|| {
                    anyhow!(
                        "cannot find an existing ancestor for {}",
                        requested.display()
                    )
                })?
                .to_path_buf();
        }
        let canonical_ancestor = fs::canonicalize(&existing_ancestor).with_context(|| {
            format!("failed to resolve ancestor {}", existing_ancestor.display())
        })?;
        ensure_under_root(&canonical_ancestor, Some(root), "write path")?;
    }

    fs::create_dir_all(requested_parent)
        .with_context(|| format!("failed to create {}", requested_parent.display()))?;
    let canonical_parent = fs::canonicalize(requested_parent)
        .with_context(|| format!("failed to resolve {}", requested_parent.display()))?;
    ensure_under_root(&canonical_parent, allowed_root.as_deref(), "write path")?;

    let target = if requested.is_symlink() {
        fs::canonicalize(&requested)
            .with_context(|| format!("refusing dangling symlink {}", requested.display()))?
    } else if requested.exists() {
        fs::canonicalize(&requested)
            .with_context(|| format!("failed to resolve target {}", requested.display()))?
    } else {
        canonical_parent.join(
            requested
                .file_name()
                .ok_or_else(|| anyhow!("target has no file name: {}", requested.display()))?,
        )
    };
    ensure_under_root(&target, allowed_root.as_deref(), "canonical target")?;

    let existing_metadata = if target.exists() {
        let metadata = fs::symlink_metadata(&target)
            .with_context(|| format!("failed to inspect {}", target.display()))?;
        if !metadata.file_type().is_file() {
            bail!("refusing to replace non-regular file {}", target.display());
        }
        verify_owner(&metadata, &target)?;
        Some(metadata)
    } else {
        None
    };
    let mode = existing_metadata
        .as_ref()
        .map(|metadata| {
            #[cfg(unix)]
            {
                metadata.permissions().mode() & 0o777
            }
            #[cfg(not(unix))]
            {
                default_mode
            }
        })
        .unwrap_or(default_mode);

    let temporary = canonical_parent.join(format!(
        ".amai-tmp-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(mode);
    let mut file = options
        .open(&temporary)
        .with_context(|| format!("failed to create temporary file {}", temporary.display()))?;
    #[cfg(unix)]
    if let Err(error) = file.set_permissions(fs::Permissions::from_mode(mode)) {
        drop(file);
        let _ = fs::remove_file(&temporary);
        return Err(error)
            .with_context(|| format!("failed to set permissions on {}", temporary.display()));
    }

    let write_result = write_contents(&mut file)
        .and_then(|_| file.sync_all().context("failed to sync temporary file"));
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(error)
            .with_context(|| format!("failed to write temporary file for {}", target.display()));
    }
    drop(file);
    if let Err(error) = fs::rename(&temporary, &target) {
        let _ = fs::remove_file(&temporary);
        return Err(error)
            .with_context(|| format!("failed to atomically replace {}", target.display()));
    }
    #[cfg(unix)]
    File::open(&canonical_parent)
        .and_then(|directory| directory.sync_all())
        .with_context(|| {
            format!(
                "failed to sync parent directory {}",
                canonical_parent.display()
            )
        })?;
    Ok(())
}

pub(crate) fn remove(path: &Path, allowed_root: Option<&Path>) -> Result<bool> {
    let requested = absolute(path)?;
    if !requested.exists() && !requested.is_symlink() {
        return Ok(false);
    }
    if requested.is_symlink() {
        bail!("refusing to remove symlink marker {}", requested.display());
    }
    let allowed_root = canonical_allowed_root(allowed_root)?;
    let target = fs::canonicalize(&requested)
        .with_context(|| format!("failed to resolve removal target {}", requested.display()))?;
    ensure_under_root(&target, allowed_root.as_deref(), "removal target")?;
    let metadata = fs::symlink_metadata(&target)
        .with_context(|| format!("failed to inspect {}", target.display()))?;
    if !metadata.file_type().is_file() {
        bail!("refusing to remove non-regular file {}", target.display());
    }
    verify_owner(&metadata, &target)?;
    let parent = target
        .parent()
        .ok_or_else(|| anyhow!("removal target has no parent: {}", target.display()))?;
    fs::remove_file(&target).with_context(|| format!("failed to remove {}", target.display()))?;
    #[cfg(unix)]
    File::open(parent)
        .and_then(|directory| directory.sync_all())
        .with_context(|| format!("failed to sync parent directory {}", parent.display()))?;
    Ok(true)
}

pub(crate) struct AdvisoryLock {
    child: Child,
    stdin: Option<ChildStdin>,
}

impl Drop for AdvisoryLock {
    fn drop(&mut self) {
        self.stdin.take();
        let _ = self.child.wait();
    }
}

pub(crate) fn lock_nonblocking(path: &Path) -> Result<AdvisoryLock> {
    try_lock_nonblocking(path)?
        .ok_or_else(|| anyhow!("advisory lock is already held: {}", path.display()))
}

pub(crate) fn try_lock_nonblocking(path: &Path) -> Result<Option<AdvisoryLock>> {
    #[cfg(not(unix))]
    {
        let _ = path;
        bail!("OS advisory file locking is unsupported on this platform");
    }
    #[cfg(unix)]
    {
        let requested = absolute(path)?;
        let parent = requested
            .parent()
            .ok_or_else(|| anyhow!("lock path has no parent: {}", requested.display()))?;
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create lock directory {}", parent.display()))?;
        let canonical_parent = fs::canonicalize(parent)
            .with_context(|| format!("failed to resolve lock directory {}", parent.display()))?;
        #[cfg(unix)]
        fs::set_permissions(&canonical_parent, fs::Permissions::from_mode(0o700)).with_context(
            || {
                format!(
                    "failed to secure lock directory {}",
                    canonical_parent.display()
                )
            },
        )?;
        let name = requested
            .file_name()
            .ok_or_else(|| anyhow!("lock path has no file name: {}", requested.display()))?;
        let lock_path = canonical_parent.join(name);
        if lock_path.is_symlink() {
            bail!("refusing symlink lock file {}", lock_path.display());
        }
        let mut options = OpenOptions::new();
        options.write(true).create(true);
        options.mode(0o600);
        let lock_file = options
            .open(&lock_path)
            .with_context(|| format!("failed to open lock file {}", lock_path.display()))?;
        let metadata = lock_file
            .metadata()
            .with_context(|| format!("failed to inspect lock file {}", lock_path.display()))?;
        if !metadata.is_file() {
            bail!("lock path is not a regular file: {}", lock_path.display());
        }
        verify_owner(&metadata, &lock_path)?;
        lock_file
            .set_permissions(fs::Permissions::from_mode(0o600))
            .with_context(|| format!("failed to secure lock file {}", lock_path.display()))?;
        drop(lock_file);

        let mut child = Command::new("flock")
            .arg("-n")
            .arg(&lock_path)
            .arg("sh")
            .arg("-c")
            .arg("printf 'LOCKED\\n'; cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("OS advisory locking requires the flock utility")?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| anyhow!("flock lock confirmation pipe is unavailable"))?;
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let read_result = reader.read_line(&mut line);
        drop(reader);
        if read_result.is_err() || line != format!("LOCKED{}", char::from(10)) {
            child.stdin.take();
            let status = child.wait().ok();
            if status
                .as_ref()
                .is_some_and(|status| status.code() == Some(1))
            {
                return Ok(None);
            }
            bail!(
                "failed to acquire advisory lock {} (flock status: {:?})",
                lock_path.display(),
                status
            );
        }
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| anyhow!("flock lock lifetime pipe is unavailable"))?;
        Ok(Some(AdvisoryLock {
            child,
            stdin: Some(stdin),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn replace_preserves_symlink_mode_and_rejects_outside_root() {
        let temp = std::env::temp_dir().join(format!("amai-atomic-file-{}", Uuid::new_v4()));
        let root = temp.join("workspace");
        fs::create_dir_all(&root).expect("create workspace");
        let target = root.join("real.txt");
        let link = root.join("link.txt");
        fs::write(&target, "before").expect("seed target");
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).expect("set mode");
        symlink(&target, &link).expect("create symlink");
        replace(&link, b"after", 0o600, Some(&root)).expect("replace symlink target");
        assert!(link.is_symlink());
        assert_eq!(fs::read_to_string(&target).unwrap(), "after");
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o640
        );

        let outside = temp.join("outside.txt");
        fs::write(&outside, "do not touch").expect("seed outside target");
        let escaped = root.join("escaped.txt");
        symlink(&outside, &escaped).expect("create escaped symlink");
        assert!(replace(&escaped, b"bad", 0o600, Some(&root)).is_err());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "do not touch");
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn replace_with_writer_streams_content_and_preserves_existing_mode() {
        let temp = std::env::temp_dir().join(format!("amai-atomic-writer-{}", Uuid::new_v4()));
        let root = temp.join("workspace");
        fs::create_dir_all(&root).expect("create workspace");
        let target = root.join("cache.json");
        fs::write(&target, b"old content").expect("seed existing target");
        #[cfg(unix)]
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640))
            .expect("set existing target mode");

        replace_with_writer(&target, 0o600, Some(&root), |file| {
            let mut writer = std::io::BufWriter::new(file);
            serde_json::to_writer(&mut writer, &serde_json::json!({"cache": "streamed"}))?;
            writer.flush()?;
            Ok(())
        })
        .expect("stream and atomically replace target");

        assert_eq!(
            fs::read(&target).expect("read target"),
            b"{\"cache\":\"streamed\"}"
        );
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(&target)
                .expect("stat target")
                .permissions()
                .mode()
                & 0o777,
            0o640,
            "streaming replacement must preserve the existing private mode"
        );
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn replace_with_writer_failure_preserves_target_and_removes_partial_file() {
        let temp = std::env::temp_dir().join(format!("amai-atomic-writer-fail-{}", Uuid::new_v4()));
        let root = temp.join("workspace");
        fs::create_dir_all(&root).expect("create workspace");
        let target = root.join("cache.json");
        fs::write(&target, b"original content").expect("seed existing target");

        let error = replace_with_writer(&target, 0o600, Some(&root), |file| {
            file.write_all(b"partial replacement")?;
            Err(anyhow!("injected serialization failure"))
        })
        .expect_err("writer failure must abort replacement");

        assert!(error.to_string().contains("failed to write temporary file"));
        assert_eq!(
            fs::read(&target).expect("read original target"),
            b"original content",
            "a failed stream must leave the previous cache intact"
        );
        let remaining = fs::read_dir(&root)
            .expect("list workspace")
            .map(|entry| entry.expect("workspace entry").file_name())
            .collect::<Vec<_>>();
        assert_eq!(remaining, vec![std::ffi::OsString::from("cache.json")]);
        fs::remove_dir_all(&temp).ok();
    }

    #[cfg(unix)]
    #[test]
    fn scoped_replace_rejects_symlink_parent_escape_before_creating_directories() {
        use std::os::unix::fs::symlink;
        let temp =
            std::env::temp_dir().join(format!("amai-scope-write-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp);
        let workspace = temp.join("workspace");
        let outside = temp.join("outside");
        fs::create_dir_all(&workspace).expect("create workspace");
        fs::create_dir_all(&outside).expect("create outside target");
        symlink(&outside, workspace.join("escape")).expect("create escaping parent symlink");
        let target = workspace.join("escape/new-dir/managed.json");
        assert!(super::replace(&target, b"must not be written", 0o600, Some(&workspace)).is_err());
        assert!(
            !outside.join("new-dir").exists(),
            "scoped write must reject escape before creating any outside directory"
        );
        fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn advisory_lock_is_exclusive_and_released_on_drop() {
        let temp = std::env::temp_dir().join(format!("amai-lock-{}", Uuid::new_v4()));
        fs::create_dir_all(&temp).expect("create lock directory");
        let path = temp.join("test.lock");
        let first = lock_nonblocking(&path).expect("first lock acquired");
        assert!(
            lock_nonblocking(&path).is_err(),
            "second lock must fail closed"
        );
        assert!(
            try_lock_nonblocking(&path)
                .expect("contention is not a lock-system error")
                .is_none(),
            "nonblocking try-lock must distinguish ordinary contention from lock failure"
        );
        drop(first);
        assert!(try_lock_nonblocking(&path).unwrap().is_some());
        let second = lock_nonblocking(&path).expect("lock released on drop");
        drop(second);
        fs::remove_dir_all(&temp).ok();
    }
}
