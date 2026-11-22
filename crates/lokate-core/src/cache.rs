use crate::workspace::{Result, WorkspaceError};
use chrono::{DateTime, Duration, Utc};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const CACHE_SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheSchemaVersion(pub u32);

impl Default for CacheSchemaVersion {
    fn default() -> Self {
        Self(CACHE_SCHEMA_VERSION)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceFingerprint {
    pub schema_version: CacheSchemaVersion,
    pub hash: String,
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheDependency {
    pub relative_path: PathBuf,
    #[serde(default = "default_required")]
    pub required: bool,
}

fn default_required() -> bool {
    true
}

impl CacheDependency {
    pub fn required(path: impl Into<PathBuf>) -> Self {
        Self {
            relative_path: path.into(),
            required: true,
        }
    }

    pub fn optional(path: impl Into<PathBuf>) -> Self {
        Self {
            relative_path: path.into(),
            required: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheKey {
    pub schema_version: CacheSchemaVersion,
    pub kind: String,
    pub dependency_hash: String,
    #[serde(default)]
    pub options_hash: String,
    pub hash: String,
}

impl CacheKey {
    pub fn new(kind: impl Into<String>, fingerprint: &WorkspaceFingerprint) -> Self {
        Self::with_options(kind, fingerprint, &serde_json::Value::Null)
    }

    pub fn with_options<T: Serialize>(
        kind: impl Into<String>,
        fingerprint: &WorkspaceFingerprint,
        options: &T,
    ) -> Self {
        let kind = kind.into();
        let options_bytes = serde_json::to_vec(options).unwrap_or_default();
        let options_hash = hash_bytes(&options_bytes);
        let mut hasher = Sha256::new();
        hasher.update(fingerprint.schema_version.0.to_le_bytes());
        hasher.update(kind.as_bytes());
        hasher.update(b"\0");
        hasher.update(fingerprint.hash.as_bytes());
        hasher.update(b"\0");
        hasher.update(options_hash.as_bytes());
        let hash = format!("{:x}", hasher.finalize());
        Self {
            schema_version: fingerprint.schema_version,
            kind,
            dependency_hash: fingerprint.hash.clone(),
            options_hash,
            hash,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CacheReadStatus {
    Hit,
    Miss,
    StaleSchema,
    Corrupt,
}

#[derive(Debug, Clone)]
pub struct CacheStore {
    root: PathBuf,
}

impl CacheStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn read<T: DeserializeOwned>(&self, key: &CacheKey) -> Result<Option<T>> {
        read_cache(&self.root, key)
    }

    pub fn write<T: Serialize>(&self, key: &CacheKey, value: &T) -> Result<()> {
        write_cache(&self.root, key, value)
    }

    pub fn prune(&self, max_age_days: u64, max_bytes: u64) -> Result<CachePruneReport> {
        prune_cache(&self.root, max_age_days, max_bytes)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CachePruneReport {
    pub removed_files: usize,
    pub removed_bytes: u64,
    pub remaining_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheEnvelope<T> {
    schema_version: CacheSchemaVersion,
    key: CacheKey,
    value: T,
}

pub fn workspace_cache_dir(root: &Path) -> PathBuf {
    root.join(".lokate").join("cache").join("v1")
}

pub fn fingerprint_files(
    root: &Path,
    deps: impl IntoIterator<Item = CacheDependency>,
) -> Result<WorkspaceFingerprint> {
    let mut file_hashes = BTreeMap::new();
    let mut hasher = Sha256::new();
    hasher.update(CACHE_SCHEMA_VERSION.to_le_bytes());

    let mut deps = deps.into_iter().collect::<Vec<_>>();
    deps.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));

    for dep in deps {
        let rel = normalize_relative_path(&dep.relative_path);
        let full_path = root.join(&dep.relative_path);
        hasher.update(rel.as_bytes());
        hasher.update(b"\0");
        match fs::read(&full_path) {
            Ok(bytes) => {
                let file_hash = hash_bytes(&bytes);
                hasher.update(file_hash.as_bytes());
                file_hashes.insert(rel, file_hash);
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound && !dep.required => {
                hasher.update(b"<missing>");
                file_hashes.insert(rel, "<missing>".to_string());
            }
            Err(err) => return Err(WorkspaceError::Io(err)),
        }
        hasher.update(b"\0");
    }

    Ok(WorkspaceFingerprint {
        schema_version: CacheSchemaVersion::default(),
        hash: format!("{:x}", hasher.finalize()),
        files: file_hashes,
    })
}

pub fn read_cache<T: DeserializeOwned>(root: &Path, key: &CacheKey) -> Result<Option<T>> {
    let path = cache_file_path(root, key);
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(WorkspaceError::Io(err)),
    };
    let envelope = match serde_json::from_slice::<CacheEnvelope<T>>(&bytes) {
        Ok(envelope) => envelope,
        Err(_) => return Ok(None),
    };
    if envelope.schema_version != CacheSchemaVersion::default() || envelope.key.hash != key.hash {
        return Ok(None);
    }
    Ok(Some(envelope.value))
}

pub fn write_cache<T: Serialize>(root: &Path, key: &CacheKey, value: &T) -> Result<()> {
    let path = cache_file_path(root, key);
    let Some(parent) = path.parent() else {
        return Err(WorkspaceError::Message(
            "cache path has no parent".to_string(),
        ));
    };
    fs::create_dir_all(parent)?;
    let envelope = CacheEnvelope {
        schema_version: CacheSchemaVersion::default(),
        key: key.clone(),
        value,
    };
    let bytes = serde_json::to_vec(&envelope)?;
    let tmp_path = parent.join(format!(".{}.tmp", Uuid::new_v4()));
    fs::write(&tmp_path, bytes)?;
    fs::rename(tmp_path, path)?;
    Ok(())
}

pub fn prune_cache(root: &Path, max_age_days: u64, max_bytes: u64) -> Result<CachePruneReport> {
    let cache_dir = workspace_cache_dir(root);
    if !cache_dir.exists() {
        return Ok(CachePruneReport::default());
    }
    let mut files = Vec::new();
    collect_cache_files(&cache_dir, &mut files)?;
    let now = Utc::now();
    let max_age = Duration::days(max_age_days as i64);
    let mut report = CachePruneReport::default();

    for file in &files {
        if let Some(modified) = file.modified {
            if now.signed_duration_since(modified) > max_age {
                remove_cache_file(&file.path, file.len, &mut report)?;
            }
        }
    }

    let mut remaining = Vec::new();
    collect_cache_files(&cache_dir, &mut remaining)?;
    remaining.sort_by(|left, right| left.modified.cmp(&right.modified));
    let mut total = remaining.iter().map(|file| file.len).sum::<u64>();
    for file in remaining {
        if total <= max_bytes {
            break;
        }
        remove_cache_file(&file.path, file.len, &mut report)?;
        total = total.saturating_sub(file.len);
    }
    report.remaining_bytes = total;
    Ok(report)
}

fn cache_file_path(root: &Path, key: &CacheKey) -> PathBuf {
    workspace_cache_dir(root)
        .join(&key.kind)
        .join(format!("{}.json", key.hash))
}

fn normalize_relative_path(path: &Path) -> String {
    path.components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

#[derive(Debug)]
struct CacheFile {
    path: PathBuf,
    len: u64,
    modified: Option<DateTime<Utc>>,
}

fn collect_cache_files(dir: &Path, out: &mut Vec<CacheFile>) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            collect_cache_files(&path, out)?;
        } else if metadata.is_file() {
            out.push(CacheFile {
                path,
                len: metadata.len(),
                modified: metadata.modified().ok().map(DateTime::<Utc>::from),
            });
        }
    }
    Ok(())
}

fn remove_cache_file(path: &Path, len: u64, report: &mut CachePruneReport) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => {
            report.removed_files += 1;
            report.removed_bytes += len;
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(WorkspaceError::Io(err)),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_changes_when_file_content_changes() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "one").unwrap();
        let before = fingerprint_files(dir.path(), [CacheDependency::required("a.txt")]).unwrap();
        fs::write(dir.path().join("a.txt"), "two").unwrap();
        let after = fingerprint_files(dir.path(), [CacheDependency::required("a.txt")]).unwrap();
        assert_ne!(before.hash, after.hash);
    }

    #[test]
    fn cache_round_trips_and_uses_schema_key() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "one").unwrap();
        let fingerprint =
            fingerprint_files(dir.path(), [CacheDependency::required("a.txt")]).unwrap();
        let key = CacheKey::new("unit", &fingerprint);
        write_cache(dir.path(), &key, &vec!["ok".to_string()]).unwrap();
        let value: Option<Vec<String>> = read_cache(dir.path(), &key).unwrap();
        assert_eq!(value, Some(vec!["ok".to_string()]));

        let mut stale_key = key.clone();
        stale_key.hash = "different".to_string();
        let stale: Option<Vec<String>> = read_cache(dir.path(), &stale_key).unwrap();
        assert_eq!(stale, None);
    }

    #[test]
    fn corrupt_cache_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "one").unwrap();
        let fingerprint =
            fingerprint_files(dir.path(), [CacheDependency::required("a.txt")]).unwrap();
        let key = CacheKey::new("unit", &fingerprint);
        let path = cache_file_path(dir.path(), &key);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "{not json").unwrap();
        let value: Option<Vec<String>> = read_cache(dir.path(), &key).unwrap();
        assert_eq!(value, None);
    }

    #[test]
    fn prune_cache_removes_files_to_size() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "one").unwrap();
        let fingerprint =
            fingerprint_files(dir.path(), [CacheDependency::required("a.txt")]).unwrap();
        for index in 0..3 {
            let key = CacheKey::with_options("unit", &fingerprint, &index);
            write_cache(dir.path(), &key, &"0123456789".repeat(20)).unwrap();
        }
        let report = prune_cache(dir.path(), 365, 1).unwrap();
        assert!(report.removed_files > 0);
    }
}
