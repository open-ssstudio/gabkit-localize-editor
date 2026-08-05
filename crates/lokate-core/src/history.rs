use crate::changes::ensure_content_baseline;
use crate::workspace::{atomic_write, Result, StringEntry, StringTable, Workspace, WorkspaceError};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const HISTORY_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryInitResult {
    pub existed: bool,
    pub state_path: String,
    pub events_path: String,
    pub entries: usize,
    pub cells: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryState {
    pub schema_version: u32,
    pub initialized_at: String,
    pub source_language: String,
    pub entries: Vec<TrackedEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackedEntry {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub source_revision: String,
    pub source_hash: String,
    pub language_revisions: BTreeMap<String, CellRevisionState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellRevisionState {
    pub translated_from_source_revision: String,
    pub value_hash: String,
    pub updated_at: String,
    pub origin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEvent {
    pub event_id: String,
    pub event_type: String,
    pub occurred_at: String,
    pub table: Option<String>,
    pub key: Option<String>,
    pub language: Option<String>,
    pub entry_uid: Option<String>,
    pub old_key: Option<String>,
    pub new_key: Option<String>,
    pub source_revision_before: Option<String>,
    pub source_revision_after: Option<String>,
    pub value_hash_before: Option<String>,
    pub value_hash_after: Option<String>,
    pub draft_id: Option<String>,
    pub release_version: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellEditRecord {
    pub table: String,
    pub old_key: String,
    pub new_key: String,
    pub old_id: String,
    pub new_id: String,
    pub language: String,
    pub old_value: String,
    pub new_value: String,
    pub origin: String,
    pub draft_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowSnapshot {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub source_revision: String,
    pub values: BTreeMap<String, String>,
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyHistory {
    pub table: String,
    pub key: String,
    pub entry_uid: Option<String>,
    pub events: Vec<HistoryEvent>,
}

pub fn init_history(workspace: &Workspace) -> Result<HistoryInitResult> {
    ensure_tracked_metadata_dirs(&workspace.root)?;
    ensure_ai_seed_files(&workspace.root)?;
    let state_path = history_state_path(&workspace.root);
    let events_path = history_events_path(&workspace.root);
    if state_path.exists() {
        let state = read_history_state(&workspace.root)?;
        let _ = ensure_content_baseline(workspace)?;
        return Ok(HistoryInitResult {
            existed: true,
            state_path: state_path.display().to_string(),
            events_path: events_path.display().to_string(),
            cells: state
                .entries
                .iter()
                .map(|entry| entry.language_revisions.len())
                .sum(),
            entries: state.entries.len(),
        });
    }

    let state = build_history_state(workspace, "baseline");
    write_history_state(&workspace.root, &state)?;
    let _ = ensure_content_baseline(workspace)?;
    append_history_event(
        &workspace.root,
        HistoryEvent::new("history_initialized").with_note(format!(
            "Baseline initialized with {} entries",
            state.entries.len()
        )),
    )?;
    Ok(HistoryInitResult {
        existed: false,
        state_path: state_path.display().to_string(),
        events_path: events_path.display().to_string(),
        cells: state
            .entries
            .iter()
            .map(|entry| entry.language_revisions.len())
            .sum(),
        entries: state.entries.len(),
    })
}

pub fn history_initialized(root: &Path) -> bool {
    history_state_path(root).exists()
}

pub fn read_history_state(root: &Path) -> Result<HistoryState> {
    let data = fs::read(history_state_path(root))?;
    Ok(serde_json::from_slice(&data)?)
}

pub fn write_history_state(root: &Path, state: &HistoryState) -> Result<()> {
    ensure_tracked_metadata_dirs(root)?;
    atomic_write(
        &history_state_path(root),
        serde_json::to_string_pretty(state)?.as_bytes(),
    )
}

pub fn read_history_events(root: &Path) -> Result<Vec<HistoryEvent>> {
    let path = history_events_path(root);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path)?;
    let mut events = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        events.push(serde_json::from_str(line)?);
    }
    Ok(events)
}

pub fn append_history_event(root: &Path, event: HistoryEvent) -> Result<()> {
    ensure_tracked_metadata_dirs(root)?;
    let path = history_events_path(root);
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    serde_json::to_writer(&mut file, &event)?;
    file.write_all(b"\n")?;
    Ok(())
}

pub fn key_history(workspace: &Workspace, table: &str, key: &str) -> Result<KeyHistory> {
    let table = table.to_lowercase();
    let entry_uid = workspace.table(&table).and_then(|table_ref| {
        table_ref
            .entries
            .get(key)
            .map(|entry| entry_uid_for_table(table_ref, entry))
    });
    let events = read_history_events(&workspace.root)?
        .into_iter()
        .filter(|event| {
            if let Some(uid) = &entry_uid {
                if event.entry_uid.as_deref() == Some(uid.as_str()) {
                    return true;
                }
            }
            event.table.as_deref() == Some(table.as_str())
                && (event.key.as_deref() == Some(key)
                    || event.old_key.as_deref() == Some(key)
                    || event.new_key.as_deref() == Some(key))
        })
        .collect();
    Ok(KeyHistory {
        table,
        key: key.to_string(),
        entry_uid,
        events,
    })
}

pub fn record_cell_edit(workspace: &Workspace, record: CellEditRecord) -> Result<()> {
    if !history_initialized(&workspace.root) {
        return Ok(());
    }
    let mut state = read_history_state(&workspace.root)?;
    let now = Utc::now().to_rfc3339();
    let table = workspace
        .table(&record.table)
        .ok_or_else(|| WorkspaceError::Message(format!("table {} not found", record.table)))?;
    let entry = table.entries.get(&record.new_key).ok_or_else(|| {
        WorkspaceError::Message(format!(
            "key {}#{} not found while recording the {} edit for {}",
            record.table, record.new_key, record.origin, record.language
        ))
    })?;
    let old_uid = entry_uid_from_parts_for_table(table, &record.old_key, &record.old_id);
    let new_uid = entry_uid_for_table(table, entry);
    let source_revision_after = source_revision_for_entry(workspace, table, entry);
    let value_hash_before = hash_text(&record.old_value);
    let value_hash_after = hash_text(&record.new_value);

    if record.old_key != record.new_key || record.old_id != record.new_id {
        append_history_event(
            &workspace.root,
            HistoryEvent::new("row_renamed")
                .with_table_key(&table.key, &record.new_key)
                .with_uid(&new_uid)
                .with_old_new_key(&record.old_key, &record.new_key)
                .with_note(if record.old_id != record.new_id {
                    format!("Id changed from {} to {}", record.old_id, record.new_id)
                } else {
                    "Key renamed".to_string()
                }),
        )?;
    }

    let tracked_index = state
        .entries
        .iter()
        .position(|item| item.entry_uid == old_uid || item.entry_uid == new_uid)
        .unwrap_or_else(|| {
            state
                .entries
                .push(tracked_entry_from(workspace, table, entry, "manual"));
            state.entries.len() - 1
        });
    let source_revision_before = state.entries[tracked_index].source_revision.clone();
    state.entries[tracked_index].table = table.key.clone();
    state.entries[tracked_index].key = record.new_key.clone();
    state.entries[tracked_index].id = record.new_id.clone();
    state.entries[tracked_index].entry_uid = new_uid.clone();
    state.entries[tracked_index].source_revision = source_revision_after.clone();
    state.entries[tracked_index].source_hash = hash_text(&source_text(workspace, entry));

    let event_type = if record.origin == "ai_accept" {
        "ai_accept"
    } else if record.language == workspace.source_language {
        "source_edit"
    } else {
        "target_edit"
    };

    if record.language == workspace.source_language {
        state.entries[tracked_index].language_revisions.insert(
            record.language.clone(),
            CellRevisionState {
                translated_from_source_revision: source_revision_after.clone(),
                value_hash: value_hash_after.clone(),
                updated_at: now.clone(),
                origin: record.origin.clone(),
            },
        );
    } else {
        state.entries[tracked_index].language_revisions.insert(
            record.language.clone(),
            CellRevisionState {
                translated_from_source_revision: source_revision_after.clone(),
                value_hash: value_hash_after.clone(),
                updated_at: now.clone(),
                origin: record.origin.clone(),
            },
        );
    }
    write_history_state(&workspace.root, &state)?;

    append_history_event(
        &workspace.root,
        HistoryEvent::new(event_type)
            .with_table_key(&table.key, &record.new_key)
            .with_language(&record.language)
            .with_uid(&new_uid)
            .with_value_hashes(&value_hash_before, &value_hash_after)
            .with_source_revisions(&source_revision_before, &source_revision_after)
            .with_draft(record.draft_id),
    )
}

pub fn record_row_created(
    workspace: &Workspace,
    table_key: &str,
    row_key: &str,
    origin: &str,
) -> Result<()> {
    if !history_initialized(&workspace.root) {
        return Ok(());
    }
    let mut state = read_history_state(&workspace.root)?;
    let table = workspace
        .table(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    let entry = table
        .entries
        .get(row_key)
        .ok_or_else(|| WorkspaceError::Message(format!("key {row_key} not found")))?;
    let tracked = tracked_entry_from(workspace, table, entry, origin);
    let uid = tracked.entry_uid.clone();
    if let Some(index) = state.entries.iter().position(|item| item.entry_uid == uid) {
        state.entries[index] = tracked;
    } else {
        state.entries.push(tracked);
    }
    write_history_state(&workspace.root, &state)?;
    append_history_event(
        &workspace.root,
        HistoryEvent::new("row_created")
            .with_table_key(&table.key, row_key)
            .with_uid(&uid)
            .with_note(origin.to_string()),
    )
}

pub fn record_row_deleted(root: &Path, row: RowSnapshot) -> Result<()> {
    if !history_initialized(root) {
        return Ok(());
    }
    let mut state = read_history_state(root)?;
    state.entries.retain(|item| {
        item.entry_uid != row.entry_uid && !(item.table == row.table && item.key == row.key)
    });
    write_history_state(root, &state)?;
    append_history_event(
        root,
        HistoryEvent::new("row_deleted")
            .with_table_key(&row.table, &row.key)
            .with_uid(&row.entry_uid),
    )
}

pub fn current_row_snapshot(
    workspace: &Workspace,
    table: &StringTable,
    entry: &StringEntry,
) -> RowSnapshot {
    RowSnapshot {
        table: table.key.clone(),
        key: entry.key.clone(),
        id: entry.id.clone(),
        entry_uid: entry_uid_for_table(table, entry),
        source_revision: source_revision_for_entry(workspace, table, entry),
        values: entry.values.clone(),
        format: entry.format.clone(),
    }
}

pub fn build_history_state(workspace: &Workspace, origin: &str) -> HistoryState {
    HistoryState {
        schema_version: HISTORY_SCHEMA_VERSION,
        initialized_at: Utc::now().to_rfc3339(),
        source_language: workspace.source_language.clone(),
        entries: workspace
            .tables
            .values()
            .filter(|table| !table.is_resource)
            .flat_map(|table| {
                table.order.iter().filter_map(|key| {
                    table
                        .entries
                        .get(key)
                        .map(|entry| tracked_entry_from(workspace, table, entry, origin))
                })
            })
            .collect(),
    }
}

pub fn tracked_entry_from(
    workspace: &Workspace,
    table: &StringTable,
    entry: &StringEntry,
    origin: &str,
) -> TrackedEntry {
    let source_revision = source_revision_for_entry(workspace, table, entry);
    let source_hash = hash_text(&source_text(workspace, entry));
    let now = Utc::now().to_rfc3339();
    let mut language_revisions = BTreeMap::new();
    if table.is_translator {
        for language in &workspace.languages {
            let value = entry.values.get(language).cloned().unwrap_or_default();
            let translated_from_source_revision = if value.trim().is_empty() {
                String::new()
            } else {
                source_revision.clone()
            };
            language_revisions.insert(
                language.clone(),
                CellRevisionState {
                    translated_from_source_revision,
                    value_hash: hash_text(&value),
                    updated_at: now.clone(),
                    origin: origin.to_string(),
                },
            );
        }
    } else if let Some(format) = &entry.format {
        language_revisions.insert(
            "format".to_string(),
            CellRevisionState {
                translated_from_source_revision: source_revision.clone(),
                value_hash: hash_text(format),
                updated_at: now,
                origin: origin.to_string(),
            },
        );
    }
    TrackedEntry {
        table: table.key.clone(),
        key: entry.key.clone(),
        id: entry.id.clone(),
        entry_uid: entry_uid_for_table(table, entry),
        source_revision,
        source_hash,
        language_revisions,
    }
}

pub fn source_revision_for_entry(
    workspace: &Workspace,
    table: &StringTable,
    entry: &StringEntry,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(entry_uid_for_table(table, entry).as_bytes());
    hasher.update(b"\0");
    hasher.update(normalize_text(&source_text(workspace, entry)).as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn source_text(workspace: &Workspace, entry: &StringEntry) -> String {
    entry
        .values
        .get(&workspace.source_language)
        .cloned()
        .or_else(|| entry.format.clone())
        .unwrap_or_default()
}

pub fn entry_uid(table: &str, entry: &StringEntry) -> String {
    entry_uid_from_parts(table, &entry.key, &entry.id)
}

pub fn entry_uid_for_table(table: &StringTable, entry: &StringEntry) -> String {
    entry_uid_from_parts_for_table(table, &entry.key, &entry.id)
}

pub fn entry_uid_from_parts(table: &str, key: &str, id: &str) -> String {
    if id.trim().is_empty() {
        format!("{}#key:{}", table.to_lowercase(), key)
    } else {
        format!("{}#id:{}", table.to_lowercase(), id.trim())
    }
}

pub fn entry_uid_from_parts_for_table(table: &StringTable, key: &str, id: &str) -> String {
    if id.trim().is_empty() {
        return entry_uid_from_parts(&table.key, key, id);
    }
    let duplicate = table
        .entries
        .values()
        .filter(|entry| entry.id.trim() == id.trim())
        .take(2)
        .count()
        > 1;
    if duplicate {
        format!("{}#key:{}", table.key.to_lowercase(), key)
    } else {
        entry_uid_from_parts(&table.key, key, id)
    }
}

pub fn hash_text(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(normalize_text(value).as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn normalize_text(value: &str) -> String {
    value.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn ensure_tracked_metadata_dirs(root: &Path) -> Result<()> {
    fs::create_dir_all(history_dir(root))?;
    fs::create_dir_all(releases_dir(root))?;
    fs::create_dir_all(ai_dir(root).join("context"))?;
    fs::create_dir_all(ai_dir(root).join("drafts"))?;
    Ok(())
}

pub fn ensure_ai_seed_files(root: &Path) -> Result<()> {
    ensure_tracked_metadata_dirs(root)?;
    let glossary = ai_dir(root).join("glossary.json");
    if !glossary.exists() {
        atomic_write(&glossary, b"{\n  \"terms\": []\n}\n")?;
    }
    let game_context = ai_dir(root).join("game_context.md");
    if !game_context.exists() {
        atomic_write(
            &game_context,
            b"# Game Context\n\nDescribe the game, tone, setting, UI voice, and translation rules here.\n",
        )?;
    }
    Ok(())
}

pub fn history_dir(root: &Path) -> PathBuf {
    root.join(".lokate").join("history")
}

pub fn history_state_path(root: &Path) -> PathBuf {
    history_dir(root).join("state.json")
}

pub fn history_events_path(root: &Path) -> PathBuf {
    history_dir(root).join("events.jsonl")
}

pub fn releases_dir(root: &Path) -> PathBuf {
    root.join(".lokate").join("releases")
}

pub fn ai_dir(root: &Path) -> PathBuf {
    root.join(".lokate").join("ai")
}

impl HistoryEvent {
    pub fn new(event_type: impl Into<String>) -> Self {
        Self {
            event_id: Uuid::new_v4().to_string(),
            event_type: event_type.into(),
            occurred_at: Utc::now().to_rfc3339(),
            table: None,
            key: None,
            language: None,
            entry_uid: None,
            old_key: None,
            new_key: None,
            source_revision_before: None,
            source_revision_after: None,
            value_hash_before: None,
            value_hash_after: None,
            draft_id: None,
            release_version: None,
            note: None,
        }
    }

    pub fn with_table_key(mut self, table: &str, key: &str) -> Self {
        self.table = Some(table.to_string());
        self.key = Some(key.to_string());
        self
    }

    pub fn with_language(mut self, language: &str) -> Self {
        self.language = Some(language.to_string());
        self
    }

    pub fn with_uid(mut self, uid: &str) -> Self {
        self.entry_uid = Some(uid.to_string());
        self
    }

    pub fn with_old_new_key(mut self, old_key: &str, new_key: &str) -> Self {
        self.old_key = Some(old_key.to_string());
        self.new_key = Some(new_key.to_string());
        self
    }

    pub fn with_source_revisions(mut self, before: &str, after: &str) -> Self {
        self.source_revision_before = Some(before.to_string());
        self.source_revision_after = Some(after.to_string());
        self
    }

    pub fn with_value_hashes(mut self, before: &str, after: &str) -> Self {
        self.value_hash_before = Some(before.to_string());
        self.value_hash_after = Some(after.to_string());
        self
    }

    pub fn with_draft(mut self, draft_id: Option<String>) -> Self {
        self.draft_id = draft_id;
        self
    }

    pub fn with_release(mut self, version: &str) -> Self {
        self.release_version = Some(version.to_string());
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn entry_uid_prefers_id() {
        assert_eq!(entry_uid_from_parts("ui", "play", "123"), "ui#id:123");
        assert_eq!(entry_uid_from_parts("ui", "play", ""), "ui#key:play");
    }

    #[test]
    fn jsonl_history_round_trips() {
        let dir = tempdir().unwrap();
        append_history_event(dir.path(), HistoryEvent::new("test").with_note("ok")).unwrap();
        let events = read_history_events(dir.path()).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "test");
    }
}
