use crate::history::{
    append_history_event, current_row_snapshot, ensure_tracked_metadata_dirs, hash_text,
    releases_dir, HistoryEvent,
};
use crate::workspace::{atomic_write, Result, Workspace, WorkspaceError};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseCreateResult {
    pub version: String,
    pub path: String,
    pub rows: usize,
    pub suggested_next_patch: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseSnapshot {
    pub schema_version: u32,
    pub version: String,
    pub created_at: String,
    pub note: String,
    pub source_language: String,
    pub languages: Vec<String>,
    pub rows: Vec<ReleaseRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseRow {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub source_revision: String,
    pub values: BTreeMap<String, String>,
    pub value_hashes: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseListItem {
    pub version: String,
    pub created_at: String,
    pub note: String,
    pub rows: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseDiff {
    pub version: String,
    pub rows_changed: usize,
    pub cells_changed: usize,
    pub rows: Vec<ReleaseRowDiff>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseRowDiff {
    pub table: String,
    pub key: String,
    pub entry_uid: String,
    pub status: String,
    pub cells: Vec<CellDiff>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellDiff {
    pub language: String,
    pub old_value: String,
    pub new_value: String,
    pub old_hash: String,
    pub new_hash: String,
    #[serde(default)]
    pub changed: bool,
    pub diff: Vec<TextDiffOp>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextDiffOp {
    pub kind: String,
    pub text: String,
}

pub fn create_release(
    workspace: &Workspace,
    version: &str,
    note: Option<&str>,
) -> Result<ReleaseCreateResult> {
    validate_semver(version)?;
    ensure_tracked_metadata_dirs(&workspace.root)?;
    let path = release_path(&workspace.root, version);
    if path.exists() {
        return Err(WorkspaceError::Message(format!(
            "release {version} already exists"
        )));
    }
    let snapshot = build_release_snapshot(workspace, version, note.unwrap_or_default());
    atomic_write(&path, serde_json::to_string_pretty(&snapshot)?.as_bytes())?;
    append_history_event(
        &workspace.root,
        HistoryEvent::new("release_created")
            .with_release(version)
            .with_note(note.unwrap_or_default()),
    )?;
    Ok(ReleaseCreateResult {
        version: version.to_string(),
        path: path.display().to_string(),
        rows: snapshot.rows.len(),
        suggested_next_patch: suggest_next_patch(version),
    })
}

pub fn list_releases(root: &Path) -> Result<Vec<ReleaseListItem>> {
    let dir = releases_dir(root);
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut releases = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let snapshot = read_release_path(&path)?;
        releases.push(ReleaseListItem {
            version: snapshot.version,
            created_at: snapshot.created_at,
            note: snapshot.note,
            rows: snapshot.rows.len(),
        });
    }
    releases.sort_by(|a, b| compare_semver(&a.version, &b.version).then(a.version.cmp(&b.version)));
    Ok(releases)
}

pub fn read_release(root: &Path, version: &str) -> Result<ReleaseSnapshot> {
    read_release_path(&release_path(root, version))
}

pub fn release_diff(workspace: &Workspace, version: &str) -> Result<ReleaseDiff> {
    let snapshot = read_release(&workspace.root, version)?;
    let old_rows = snapshot
        .rows
        .iter()
        .map(|row| (row.entry_uid.clone(), row))
        .collect::<BTreeMap<_, _>>();
    let current_rows = build_release_snapshot(workspace, version, "").rows;
    let current_map = current_rows
        .iter()
        .map(|row| (row.entry_uid.clone(), row))
        .collect::<BTreeMap<_, _>>();
    let mut all = BTreeSet::new();
    all.extend(old_rows.keys().cloned());
    all.extend(current_map.keys().cloned());

    let mut rows = Vec::new();
    let mut cells_changed = 0usize;
    for uid in all {
        match (old_rows.get(&uid), current_map.get(&uid)) {
            (Some(old), Some(new)) => {
                let mut cells = Vec::new();
                let mut languages = BTreeSet::new();
                languages.extend(old.values.keys().cloned());
                languages.extend(new.values.keys().cloned());
                for language in languages {
                    let old_value = old.values.get(&language).cloned().unwrap_or_default();
                    let new_value = new.values.get(&language).cloned().unwrap_or_default();
                    let old_hash = hash_text(&old_value);
                    let new_hash = hash_text(&new_value);
                    let changed = old_hash != new_hash;
                    if changed {
                        cells_changed += 1;
                    }
                    cells.push(CellDiff {
                        language,
                        old_value: old_value.clone(),
                        new_value: new_value.clone(),
                        old_hash,
                        new_hash,
                        changed,
                        diff: text_diff(&old_value, &new_value),
                    });
                }
                if cells.iter().any(|cell| cell.changed) {
                    rows.push(ReleaseRowDiff {
                        table: new.table.clone(),
                        key: new.key.clone(),
                        entry_uid: uid,
                        status: "changed".to_string(),
                        cells,
                    });
                }
            }
            (None, Some(new)) => {
                cells_changed += new.values.len();
                rows.push(ReleaseRowDiff {
                    table: new.table.clone(),
                    key: new.key.clone(),
                    entry_uid: uid,
                    status: "added".to_string(),
                    cells: new
                        .values
                        .iter()
                        .map(|(language, value)| CellDiff {
                            language: language.clone(),
                            old_value: String::new(),
                            new_value: value.clone(),
                            old_hash: hash_text(""),
                            new_hash: hash_text(value),
                            changed: true,
                            diff: text_diff("", value),
                        })
                        .collect(),
                });
            }
            (Some(old), None) => {
                cells_changed += old.values.len();
                rows.push(ReleaseRowDiff {
                    table: old.table.clone(),
                    key: old.key.clone(),
                    entry_uid: uid,
                    status: "deleted".to_string(),
                    cells: old
                        .values
                        .iter()
                        .map(|(language, value)| CellDiff {
                            language: language.clone(),
                            old_value: value.clone(),
                            new_value: String::new(),
                            old_hash: hash_text(value),
                            new_hash: hash_text(""),
                            changed: true,
                            diff: text_diff(value, ""),
                        })
                        .collect(),
                });
            }
            (None, None) => {}
        }
    }

    Ok(ReleaseDiff {
        version: version.to_string(),
        rows_changed: rows.len(),
        cells_changed,
        rows,
    })
}

pub fn build_release_snapshot(workspace: &Workspace, version: &str, note: &str) -> ReleaseSnapshot {
    let rows = workspace
        .tables
        .values()
        .filter(|table| !table.is_resource)
        .flat_map(|table| {
            table.order.iter().filter_map(|key| {
                let entry = table.entries.get(key)?;
                let snapshot = current_row_snapshot(workspace, table, entry);
                let mut values = snapshot.values;
                if let Some(format) = snapshot.format {
                    values.insert("format".to_string(), format);
                }
                let value_hashes = values
                    .iter()
                    .map(|(language, value)| (language.clone(), hash_text(value)))
                    .collect();
                Some(ReleaseRow {
                    table: snapshot.table,
                    key: snapshot.key,
                    id: snapshot.id,
                    entry_uid: snapshot.entry_uid,
                    source_revision: snapshot.source_revision,
                    values,
                    value_hashes,
                })
            })
        })
        .collect();

    ReleaseSnapshot {
        schema_version: 1,
        version: version.to_string(),
        created_at: Utc::now().to_rfc3339(),
        note: note.to_string(),
        source_language: workspace.source_language.clone(),
        languages: workspace.languages.clone(),
        rows,
    }
}

pub fn text_diff(old: &str, new: &str) -> Vec<TextDiffOp> {
    let old_tokens = split_diff_tokens(old);
    let new_tokens = split_diff_tokens(new);
    let mut dp = vec![vec![0usize; new_tokens.len() + 1]; old_tokens.len() + 1];
    for i in (0..old_tokens.len()).rev() {
        for j in (0..new_tokens.len()).rev() {
            dp[i][j] = if old_tokens[i] == new_tokens[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut ops = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < old_tokens.len() || j < new_tokens.len() {
        if i < old_tokens.len() && j < new_tokens.len() && old_tokens[i] == new_tokens[j] {
            push_diff_op(&mut ops, "equal", &old_tokens[i]);
            i += 1;
            j += 1;
        } else if j < new_tokens.len() && (i == old_tokens.len() || dp[i][j + 1] >= dp[i + 1][j]) {
            push_diff_op(&mut ops, "insert", &new_tokens[j]);
            j += 1;
        } else if i < old_tokens.len() {
            push_diff_op(&mut ops, "delete", &old_tokens[i]);
            i += 1;
        }
    }
    ops
}

fn push_diff_op(ops: &mut Vec<TextDiffOp>, kind: &str, text: &str) {
    if let Some(last) = ops.last_mut() {
        if last.kind == kind {
            last.text.push_str(text);
            return;
        }
    }
    ops.push(TextDiffOp {
        kind: kind.to_string(),
        text: text.to_string(),
    });
}

fn split_diff_tokens(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut current_ws = None::<bool>;
    for ch in value.chars() {
        let is_ws = ch.is_whitespace();
        if current_ws == Some(is_ws) {
            current.push(ch);
        } else {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            current.push(ch);
            current_ws = Some(is_ws);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn read_release_path(path: &Path) -> Result<ReleaseSnapshot> {
    let data = fs::read(path)?;
    Ok(serde_json::from_slice(&data)?)
}

fn release_path(root: &Path, version: &str) -> PathBuf {
    releases_dir(root).join(format!("{version}.json"))
}

fn validate_semver(version: &str) -> Result<()> {
    let parts = version.split('.').collect::<Vec<_>>();
    if parts.len() != 3
        || parts
            .iter()
            .any(|part| part.is_empty() || part.parse::<u64>().is_err())
    {
        return Err(WorkspaceError::Message(
            "release version must use semver format MAJOR.MINOR.PATCH".to_string(),
        ));
    }
    Ok(())
}

fn suggest_next_patch(version: &str) -> String {
    let mut parts = version
        .split('.')
        .map(|part| part.parse::<u64>().unwrap_or(0))
        .collect::<Vec<_>>();
    while parts.len() < 3 {
        parts.push(0);
    }
    parts[2] += 1;
    format!("{}.{}.{}", parts[0], parts[1], parts[2])
}

fn compare_semver(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |value: &str| {
        value
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    parse(a).cmp(&parse(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diffs_insert_and_delete_tokens() {
        let diff = text_diff("Gain {x} gold", "Gain {x} coins");
        assert!(diff
            .iter()
            .any(|op| op.kind == "delete" && op.text.contains("gold")));
        assert!(diff
            .iter()
            .any(|op| op.kind == "insert" && op.text.contains("coins")));
    }
}
