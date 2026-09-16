use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const DEFAULT_LOCK_STALE_AFTER: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Holder {
    pid: u32,
    frontend: String,
    timestamp: String,
    #[serde(default)]
    owner: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceLockStatus {
    pub pid: u32,
    pub frontend: String,
    pub timestamp: String,
    pub stale: bool,
}

#[derive(Debug)]
pub struct WorkspaceLock {
    path: PathBuf,
    contents: Vec<u8>,
}

impl WorkspaceLock {
    pub fn acquire(root: &Path, frontend: &str) -> Result<Self, String> {
        if !root.is_dir() {
            return Err(format!("Workspace root does not exist: {}", root.display()));
        }
        let path = root.join(".lokate/cache/lock");
        fs::create_dir_all(path.parent().unwrap()).map_err(|err| err.to_string())?;
        let holder = Holder {
            pid: std::process::id(),
            frontend: frontend.to_string(),
            timestamp: Utc::now().to_rfc3339(),
            owner: crate::new_undo_id(),
        };
        let contents = serde_json::to_vec(&holder).map_err(|err| err.to_string())?;
        let mut file = OpenOptions::new().write(true).create_new(true).open(&path).map_err(|err| {
            if err.kind() == std::io::ErrorKind::AlreadyExists {
                match workspace_lock_status(root) {
                    Ok(Some(status)) => format!("Workspace locked by {} (pid {}, since {}{}). Wait for the operation to finish, or run lokate unlock{}.", status.frontend, status.pid, status.timestamp, if status.stale { ", stale" } else { "" }, if status.stale { "" } else { " --force only if the holder has stopped" }),
                    _ => "Workspace lock exists but its owner cannot be read. Wait for the writer, or run lokate unlock --force if it has stopped.".into(),
                }
            } else { format!("Cannot acquire workspace lock: {err}") }
        })?;
        let guard = Self { path, contents };
        if let Err(err) = file
            .write_all(&guard.contents)
            .and_then(|_| file.sync_all())
        {
            drop(file);
            // This process exclusively created the file; clean up even an incomplete write.
            let _ = fs::remove_file(&guard.path);
            return Err(format!("Cannot write workspace lock: {err}"));
        }
        Ok(guard)
    }
}

impl Drop for WorkspaceLock {
    fn drop(&mut self) {
        if fs::read(&self.path).ok().as_ref() == Some(&self.contents) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

pub fn workspace_lock_status(root: &Path) -> Result<Option<WorkspaceLockStatus>, String> {
    workspace_lock_status_with_threshold(root, DEFAULT_LOCK_STALE_AFTER)
}

pub fn workspace_lock_status_with_threshold(
    root: &Path,
    threshold: Duration,
) -> Result<Option<WorkspaceLockStatus>, String> {
    let bytes = match fs::read(root.join(".lokate/cache/lock")) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    let holder: Holder = serde_json::from_slice(&bytes).map_err(|err| {
        format!(
            "Malformed workspace lock ({err}); run lokate unlock --force if no writer is active."
        )
    })?;
    let timestamp = DateTime::parse_from_rfc3339(&holder.timestamp).map_err(|err| format!("Invalid workspace lock timestamp: {err}; run lokate unlock --force if no writer is active."))?;
    let stale = Utc::now()
        .signed_duration_since(timestamp)
        .to_std()
        .map(|age| age > threshold)
        .unwrap_or(false);
    Ok(Some(WorkspaceLockStatus {
        pid: holder.pid,
        frontend: holder.frontend,
        timestamp: holder.timestamp,
        stale,
    }))
}

pub fn unlock_workspace(root: &Path, force: bool) -> Result<Option<WorkspaceLockStatus>, String> {
    unlock_workspace_with_threshold(root, force, DEFAULT_LOCK_STALE_AFTER)
}

pub fn unlock_workspace_with_threshold(
    root: &Path,
    force: bool,
    threshold: Duration,
) -> Result<Option<WorkspaceLockStatus>, String> {
    let path = root.join(".lokate/cache/lock");
    let contents = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    let status = match workspace_lock_status_with_threshold(root, threshold) {
        Ok(status) => status,
        Err(_) if force => Some(WorkspaceLockStatus {
            pid: 0,
            frontend: "unknown (malformed lock)".into(),
            timestamp: String::new(),
            stale: false,
        }),
        Err(err) => return Err(err),
    };
    if let Some(holder) = &status {
        if !holder.stale && !force {
            return Err(format!("Workspace lock held by {} (pid {}) is fresh. Wait for the holder, or use lokate unlock --force if it has stopped.", holder.frontend, holder.pid));
        }
    }
    if fs::read(&path).ok().as_ref() != Some(&contents) {
        return Err("Workspace lock changed while unlocking; inspect it again.".into());
    }
    fs::remove_file(path).map_err(|err| err.to_string())?;
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn does_not_create_missing_workspace_root() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        assert!(WorkspaceLock::acquire(&missing, "cli").is_err());
        assert!(!missing.exists());
    }
    #[test]
    fn refuses_existing_lock_and_releases_on_drop() {
        let dir = tempfile::tempdir().unwrap();
        let guard = WorkspaceLock::acquire(dir.path(), "cli").unwrap();
        assert!(WorkspaceLock::acquire(dir.path(), "desktop")
            .unwrap_err()
            .contains("cli"));
        assert!(!workspace_lock_status(dir.path()).unwrap().unwrap().stale);
        assert!(unlock_workspace(dir.path(), false).is_err());
        drop(guard);
        assert!(workspace_lock_status(dir.path()).unwrap().is_none());
    }
    #[test]
    fn force_unlock_does_not_let_old_guard_remove_new_owner() {
        let dir = tempfile::tempdir().unwrap();
        let first = WorkspaceLock::acquire(dir.path(), "cli").unwrap();
        assert!(unlock_workspace(dir.path(), true).unwrap().is_some());
        let second = WorkspaceLock::acquire(dir.path(), "desktop").unwrap();
        drop(first);
        assert_eq!(
            workspace_lock_status(dir.path()).unwrap().unwrap().frontend,
            "desktop"
        );
        drop(second);
    }
    #[test]
    fn stale_lock_can_be_cleared_without_force() {
        let dir = tempfile::tempdir().unwrap();
        let guard = WorkspaceLock::acquire(dir.path(), "cli").unwrap();
        let mut holder: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&guard.path).unwrap()).unwrap();
        holder["timestamp"] = "2000-01-01T00:00:00Z".into();
        std::fs::write(&guard.path, serde_json::to_vec(&holder).unwrap()).unwrap();
        assert!(workspace_lock_status(dir.path()).unwrap().unwrap().stale);
        assert!(unlock_workspace(dir.path(), false).unwrap().unwrap().stale);
    }
}
