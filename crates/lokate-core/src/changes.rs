use crate::history::{
    append_history_event, entry_uid_for_table, hash_text, normalize_text, read_history_state,
    source_revision_for_entry, source_text, tracked_entry_from, write_history_state,
    CellRevisionState, HistoryEvent, HistoryState,
};
use crate::release::ReleaseSnapshot;
use crate::workspace::{atomic_write, Result, StringEntry, StringTable, Workspace, WorkspaceError};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const CONTENT_INDEX_SCHEMA_VERSION: u32 = 1;
const PREVIEW_LIMIT: usize = 160;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBaselineInitResult {
    pub existed: bool,
    pub index_path: String,
    pub value_shards: usize,
    pub rows: usize,
    pub cells: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceContentIndex {
    pub schema_version: u32,
    pub baseline_id: String,
    pub created_at: String,
    pub source_language: String,
    pub workspace_hash: String,
    pub tables: BTreeMap<String, TableContentIndex>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableContentIndex {
    pub table: String,
    pub path: Option<String>,
    pub table_hash: String,
    pub rows: BTreeMap<String, RowContentIndex>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowContentIndex {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub source_revision: String,
    pub source_hash: String,
    pub row_hash: String,
    pub cells: BTreeMap<String, CellContentIndex>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellContentIndex {
    pub language: String,
    pub value_hash: String,
    pub value_preview: String,
    pub empty: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentValueShard {
    pub schema_version: u32,
    pub baseline_id: String,
    pub table: String,
    pub table_hash: String,
    pub rows: BTreeMap<String, ContentValueRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentValueRow {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub cells: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangesSummary {
    pub history_initialized: bool,
    pub baseline_initialized: bool,
    pub baseline_created: bool,
    pub baseline_kind: String,
    pub selected_release: Option<String>,
    pub rows_changed: usize,
    pub cells_changed: usize,
    pub stale: usize,
    pub missing: usize,
    pub external_edits: usize,
    pub ambiguous: usize,
    pub languages: Vec<String>,
    pub rows: Vec<ChangeRowSummary>,
    pub stale_cells: Vec<ChangesAttentionCell>,
    pub missing_cells: Vec<ChangesAttentionCell>,
    pub ai_candidate_cells: Vec<ChangesAttentionCell>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeRowSummary {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub status: String,
    pub cells: Vec<ChangeCellSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeCellSummary {
    pub language: String,
    pub old_hash: String,
    pub new_hash: String,
    pub old_preview: String,
    pub new_preview: String,
    pub changed: bool,
    pub stale: bool,
    pub missing: bool,
    pub external: bool,
    pub ambiguous: bool,
    pub ai_candidate: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangesAttentionCell {
    pub table: String,
    pub key: String,
    pub language: String,
    pub entry_uid: String,
    pub current_source_revision: String,
    pub translated_from_source_revision: String,
    pub current_value: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangesRowValueRequest {
    pub table: String,
    pub key: String,
    #[serde(default)]
    pub entry_uid: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangesRowValues {
    pub rows: Vec<ChangeRowValues>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeRowValues {
    pub table: String,
    pub key: String,
    pub entry_uid: String,
    pub cells: Vec<ChangeCellValues>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangeCellValues {
    pub language: String,
    pub old_value: String,
    pub new_value: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChangesReconcileCell {
    pub table: String,
    pub key: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangesReconcileResult {
    pub updated_entries: usize,
    pub updated_cells: usize,
    pub skipped_ambiguous: usize,
    pub baseline_path: String,
}

pub fn ensure_content_baseline(workspace: &Workspace) -> Result<ContentBaselineInitResult> {
    let path = content_index_path(&workspace.root);
    if path.exists() {
        let existing = read_content_index(&workspace.root)?;
        if let Some(index) = existing {
            return Ok(ContentBaselineInitResult {
                existed: true,
                index_path: path.display().to_string(),
                value_shards: index.tables.len(),
                rows: index.tables.values().map(|table| table.rows.len()).sum(),
                cells: index
                    .tables
                    .values()
                    .flat_map(|table| table.rows.values())
                    .map(|row| row.cells.len())
                    .sum(),
            });
        }
    }
    let index = write_content_baseline(workspace)?;
    Ok(ContentBaselineInitResult {
        existed: false,
        index_path: path.display().to_string(),
        value_shards: index.tables.len(),
        rows: index.tables.values().map(|table| table.rows.len()).sum(),
        cells: index
            .tables
            .values()
            .flat_map(|table| table.rows.values())
            .map(|row| row.cells.len())
            .sum(),
    })
}

pub fn write_content_baseline(workspace: &Workspace) -> Result<WorkspaceContentIndex> {
    let baseline_id = Uuid::new_v4().to_string();
    let index = build_content_index_with_baseline(workspace, baseline_id);
    write_content_baseline_index(workspace, &index)?;
    Ok(index)
}

pub fn read_content_index(root: &Path) -> Result<Option<WorkspaceContentIndex>> {
    let path = content_index_path(root);
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(WorkspaceError::Io(err)),
    };
    match serde_json::from_slice::<WorkspaceContentIndex>(&bytes) {
        Ok(index) if index.schema_version == CONTENT_INDEX_SCHEMA_VERSION => Ok(Some(index)),
        Ok(_) | Err(_) => Ok(None),
    }
}

pub fn read_content_value_shard(
    root: &Path,
    table_hash: &str,
) -> Result<Option<ContentValueShard>> {
    let path = content_value_shard_path(root, table_hash);
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(WorkspaceError::Io(err)),
    };
    match serde_json::from_slice::<ContentValueShard>(&bytes) {
        Ok(shard) if shard.schema_version == CONTENT_INDEX_SCHEMA_VERSION => Ok(Some(shard)),
        Ok(_) | Err(_) => Ok(None),
    }
}

pub fn build_content_index(workspace: &Workspace) -> WorkspaceContentIndex {
    build_content_index_with_baseline(workspace, Uuid::new_v4().to_string())
}

pub fn build_changes_summary(
    workspace: &Workspace,
    current: &WorkspaceContentIndex,
    baseline: Option<&WorkspaceContentIndex>,
    history_state: Option<&HistoryState>,
    release: Option<&ReleaseSnapshot>,
) -> ChangesSummary {
    let baseline_kind = release
        .map(|snapshot| format!("release:{}", snapshot.version))
        .unwrap_or_else(|| "working".to_string());
    let selected_release = release.map(|snapshot| snapshot.version.clone());
    let mut summary = ChangesSummary {
        history_initialized: history_state.is_some(),
        baseline_initialized: baseline.is_some(),
        baseline_created: false,
        baseline_kind,
        selected_release,
        languages: workspace.languages.clone(),
        ..ChangesSummary::default()
    };

    if current
        .tables
        .values()
        .flat_map(|table| table.rows.values())
        .any(|row| row.cells.contains_key("format"))
        || baseline
            .into_iter()
            .flat_map(|index| index.tables.values())
            .flat_map(|table| table.rows.values())
            .any(|row| row.cells.contains_key("format"))
    {
        if !summary
            .languages
            .iter()
            .any(|language| language == "format")
        {
            summary.languages.push("format".to_string());
        }
    }

    let rows = if let Some(release) = release {
        diff_against_release(workspace, current, history_state, release, &mut summary)
    } else if let Some(baseline) = baseline {
        diff_against_content_index(workspace, current, baseline, history_state, &mut summary)
    } else {
        Vec::new()
    };
    summary.rows_changed = rows.len();
    summary.rows = rows;
    summary
}

pub fn hydrate_change_row_values(
    workspace: &Workspace,
    baseline: Option<&WorkspaceContentIndex>,
    release: Option<&ReleaseSnapshot>,
    rows: &[ChangesRowValueRequest],
) -> Result<ChangesRowValues> {
    let mut hydrated = ChangesRowValues::default();
    let current = build_content_index(workspace);
    let current_values = current_value_rows(workspace);
    let release_rows = release.map(release_value_rows);
    let mut shard_cache = BTreeMap::<String, Option<ContentValueShard>>::new();

    for requested in rows {
        let uid = resolve_requested_uid(&current, baseline, release, requested);
        let Some(uid) = uid else {
            continue;
        };
        let current_row = current_values.get(&uid);
        let old_cells = if let Some(release_rows) = release_rows.as_ref() {
            release_rows.get(&uid).cloned().unwrap_or_default()
        } else {
            baseline_old_cells(workspace, baseline, &uid, &mut shard_cache)?
        };
        let new_cells = current_row
            .map(|row| row.cells.clone())
            .unwrap_or_else(BTreeMap::new);
        let mut languages = BTreeSet::new();
        languages.extend(old_cells.keys().cloned());
        languages.extend(new_cells.keys().cloned());
        let (table, key) = current_row
            .map(|row| (row.table.clone(), row.key.clone()))
            .or_else(|| {
                baseline
                    .and_then(|index| find_index_row(index, &uid))
                    .map(|row| (row.table.clone(), row.key.clone()))
            })
            .or_else(|| {
                release
                    .and_then(|snapshot| snapshot.rows.iter().find(|row| row.entry_uid == uid))
                    .map(|row| (row.table.clone(), row.key.clone()))
            })
            .unwrap_or_else(|| (requested.table.clone(), requested.key.clone()));
        hydrated.rows.push(ChangeRowValues {
            table,
            key,
            entry_uid: uid.clone(),
            cells: languages
                .into_iter()
                .map(|language| ChangeCellValues {
                    old_value: old_cells.get(&language).cloned().unwrap_or_default(),
                    new_value: new_cells.get(&language).cloned().unwrap_or_default(),
                    language,
                })
                .collect(),
        });
    }
    Ok(hydrated)
}

pub fn reconcile_changes(
    workspace: &Workspace,
    mode: &str,
    cells: &[ChangesReconcileCell],
) -> Result<ChangesReconcileResult> {
    let current = build_content_index(workspace);
    let baseline = read_content_index(&workspace.root)?;
    let Some(baseline) = baseline else {
        let index = write_content_baseline(workspace)?;
        return Ok(ChangesReconcileResult {
            updated_entries: index.tables.values().map(|table| table.rows.len()).sum(),
            updated_cells: index
                .tables
                .values()
                .flat_map(|table| table.rows.values())
                .map(|row| row.cells.len())
                .sum(),
            skipped_ambiguous: 0,
            baseline_path: content_index_path(&workspace.root).display().to_string(),
        });
    };
    let mut state = read_history_state(&workspace.root)?;
    let selected = cells
        .iter()
        .map(|cell| (cell.table.clone(), cell.key.clone(), cell.language.clone()))
        .collect::<BTreeSet<_>>();
    let mut updated_entries = 0usize;
    let mut updated_cells = 0usize;
    let mut skipped_ambiguous = 0usize;
    let mut baseline_updates = BTreeSet::<(String, String, String)>::new();

    for table in workspace.tables.values().filter(|table| !table.is_resource) {
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let uid = entry_uid_for_table(table, entry);
            let current_row = find_index_row(&current, &uid);
            let baseline_row = find_index_row(&baseline, &uid);
            let Some(current_row) = current_row else {
                continue;
            };
            let source_changed = baseline_row
                .map(|row| row.source_revision != current_row.source_revision)
                .unwrap_or(true);
            let mut row_updated = false;
            let languages = row_languages(table, workspace);
            for language in languages {
                let current_cell = current_row.cells.get(&language);
                let baseline_cell = baseline_row.and_then(|row| row.cells.get(&language));
                let target_changed = match (baseline_cell, current_cell) {
                    (Some(old), Some(new)) => old.value_hash != new.value_hash,
                    (None, Some(new)) => !new.empty,
                    (Some(old), None) => !old.empty,
                    (None, None) => false,
                };
                let ambiguous = source_changed && target_changed;
                let translated_from_source_revision = tracked_entry(Some(&state), current_row)
                    .and_then(|entry| entry.language_revisions.get(&language))
                    .map(|revision| revision.translated_from_source_revision.clone())
                    .unwrap_or_default();
                let metadata_stale = language != workspace.source_language
                    && language != "format"
                    && current_cell.map(|cell| !cell.empty).unwrap_or(false)
                    && translated_from_source_revision != current_row.source_revision;
                let should_update = if mode == "all_current" {
                    source_changed || target_changed || metadata_stale
                } else if mode == "mark_current" {
                    selected.contains(&(table.key.clone(), entry.key.clone(), language.clone()))
                } else {
                    !ambiguous && (source_changed || target_changed)
                };
                if ambiguous && !should_update {
                    skipped_ambiguous += 1;
                    continue;
                }
                if !should_update {
                    continue;
                }
                upsert_history_entry(
                    workspace,
                    table,
                    entry,
                    &language,
                    &current_row.source_revision,
                    current_cell
                        .map(|cell| cell.value_hash.clone())
                        .unwrap_or_default(),
                    if mode == "all_current" {
                        "external_mark_current"
                    } else if ambiguous {
                        "external_mark_current"
                    } else if source_changed {
                        "external_source_edit"
                    } else {
                        "external_target_edit"
                    },
                    &mut state,
                );
                append_history_event(
                    &workspace.root,
                    HistoryEvent::new(if mode == "all_current" {
                        "external_mark_current"
                    } else if ambiguous {
                        "external_mark_current"
                    } else if source_changed {
                        "external_source_edit"
                    } else {
                        "external_target_edit"
                    })
                    .with_table_key(&table.key, &entry.key)
                    .with_language(&language)
                    .with_uid(&uid),
                )?;
                updated_cells += 1;
                baseline_updates.insert((table.key.clone(), entry.key.clone(), language.clone()));
                row_updated = true;
            }
            if row_updated {
                updated_entries += 1;
            }
        }
    }
    write_history_state(&workspace.root, &state)?;
    if mode == "all_current" {
        write_content_baseline(workspace)?;
    } else if !baseline_updates.is_empty() {
        write_partial_content_baseline(workspace, &baseline, &current, &baseline_updates)?;
    }
    Ok(ChangesReconcileResult {
        updated_entries,
        updated_cells,
        skipped_ambiguous,
        baseline_path: content_index_path(&workspace.root).display().to_string(),
    })
}

pub fn content_index_path(root: &Path) -> PathBuf {
    root.join(".lokate")
        .join("history")
        .join("content_index.json")
}

pub fn content_values_dir(root: &Path) -> PathBuf {
    root.join(".lokate").join("history").join("content_values")
}

pub fn content_value_shard_path(root: &Path, table_hash: &str) -> PathBuf {
    content_values_dir(root).join(format!("{table_hash}.json"))
}

fn build_content_index_with_baseline(
    workspace: &Workspace,
    baseline_id: String,
) -> WorkspaceContentIndex {
    let mut tables = BTreeMap::new();
    for table in workspace.tables.values().filter(|table| !table.is_resource) {
        let mut rows = BTreeMap::new();
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let uid = entry_uid_for_table(table, entry);
            rows.insert(uid.clone(), build_row_index(workspace, table, entry, &uid));
        }
        let table_hash = hash_table(&table.key, &rows);
        tables.insert(
            table.key.clone(),
            TableContentIndex {
                table: table.key.clone(),
                path: table.path.clone(),
                table_hash,
                rows,
            },
        );
    }
    let workspace_hash = hash_workspace(&tables);
    WorkspaceContentIndex {
        schema_version: CONTENT_INDEX_SCHEMA_VERSION,
        baseline_id,
        created_at: Utc::now().to_rfc3339(),
        source_language: workspace.source_language.clone(),
        workspace_hash,
        tables,
    }
}

fn build_row_index(
    workspace: &Workspace,
    table: &StringTable,
    entry: &StringEntry,
    uid: &str,
) -> RowContentIndex {
    let source_revision = source_revision_for_entry(workspace, table, entry);
    let source_hash = hash_text(&source_text(workspace, entry));
    let mut cells = BTreeMap::new();
    for (language, value) in row_values(table, entry, workspace) {
        cells.insert(
            language.clone(),
            CellContentIndex {
                language: language.clone(),
                value_hash: hash_cell(&language, &value),
                value_preview: preview_text(&value),
                empty: value.trim().is_empty(),
            },
        );
    }
    let row_hash = hash_row(&table.key, uid, &source_revision, &cells);
    RowContentIndex {
        table: table.key.clone(),
        key: entry.key.clone(),
        id: entry.id.clone(),
        entry_uid: uid.to_string(),
        source_revision,
        source_hash,
        row_hash,
        cells,
    }
}

fn write_content_baseline_index(
    workspace: &Workspace,
    index: &WorkspaceContentIndex,
) -> Result<()> {
    fs::create_dir_all(content_values_dir(&workspace.root))?;
    let shards = build_value_shards(workspace, index);
    for shard in &shards {
        let path = content_value_shard_path(&workspace.root, &shard.table_hash);
        atomic_write(&path, serde_json::to_string_pretty(shard)?.as_bytes())?;
    }
    prune_value_shards(&workspace.root, index)?;
    atomic_write(
        &content_index_path(&workspace.root),
        serde_json::to_string_pretty(index)?.as_bytes(),
    )
}

fn build_value_shards(
    workspace: &Workspace,
    index: &WorkspaceContentIndex,
) -> Vec<ContentValueShard> {
    let mut shards = Vec::new();
    for table_index in index.tables.values() {
        let Some(table) = workspace.table(&table_index.table) else {
            continue;
        };
        let mut rows = BTreeMap::new();
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let uid = entry_uid_for_table(table, entry);
            rows.insert(
                uid.clone(),
                ContentValueRow {
                    table: table.key.clone(),
                    key: entry.key.clone(),
                    id: entry.id.clone(),
                    entry_uid: uid,
                    cells: row_values(table, entry, workspace),
                },
            );
        }
        shards.push(ContentValueShard {
            schema_version: CONTENT_INDEX_SCHEMA_VERSION,
            baseline_id: index.baseline_id.clone(),
            table: table.key.clone(),
            table_hash: table_index.table_hash.clone(),
            rows,
        });
    }
    shards
}

fn prune_value_shards(root: &Path, index: &WorkspaceContentIndex) -> Result<()> {
    let dir = content_values_dir(root);
    let keep = index
        .tables
        .values()
        .map(|table| format!("{}.json", table.table_hash))
        .collect::<BTreeSet<_>>();
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.extension().and_then(|ext| ext.to_str()) == Some("json") && !keep.contains(name) {
            let _ = fs::remove_file(path);
        }
    }
    Ok(())
}

fn write_partial_content_baseline(
    workspace: &Workspace,
    baseline: &WorkspaceContentIndex,
    current: &WorkspaceContentIndex,
    selected: &BTreeSet<(String, String, String)>,
) -> Result<()> {
    if selected.is_empty() {
        return Ok(());
    }

    let mut next = baseline.clone();
    let mut selected_by_uid = BTreeMap::<String, BTreeSet<String>>::new();
    for (table, key, language) in selected {
        if let Some(uid) = find_uid_by_table_key(current, table, key)
            .or_else(|| find_uid_by_table_key(baseline, table, key))
        {
            selected_by_uid
                .entry(uid)
                .or_default()
                .insert(language.clone());
        }
    }

    let current_values = current_value_rows(workspace);
    let mut shard_cache = BTreeMap::<String, Option<ContentValueShard>>::new();
    let mut updated_tables = BTreeSet::<String>::new();

    for (uid, languages) in selected_by_uid {
        let Some(current_row) = find_index_row(current, &uid).cloned() else {
            continue;
        };
        let table_key = current_row.table.clone();
        let current_table_hash = current
            .tables
            .get(&table_key)
            .map(|table| table.table_hash.clone())
            .unwrap_or_default();
        let old_table_hash = next
            .tables
            .get(&table_key)
            .map(|table| table.table_hash.clone())
            .unwrap_or_else(|| current_table_hash.clone());
        let baseline_table =
            next.tables
                .entry(table_key.clone())
                .or_insert_with(|| TableContentIndex {
                    table: table_key.clone(),
                    path: current
                        .tables
                        .get(&table_key)
                        .and_then(|table| table.path.clone()),
                    table_hash: String::new(),
                    rows: BTreeMap::new(),
                });
        baseline_table.table = table_key.clone();
        baseline_table.path = current
            .tables
            .get(&table_key)
            .and_then(|table| table.path.clone());
        let baseline_row =
            baseline_table
                .rows
                .entry(uid.clone())
                .or_insert_with(|| RowContentIndex {
                    table: current_row.table.clone(),
                    key: current_row.key.clone(),
                    id: current_row.id.clone(),
                    entry_uid: current_row.entry_uid.clone(),
                    source_revision: current_row.source_revision.clone(),
                    source_hash: current_row.source_hash.clone(),
                    row_hash: String::new(),
                    cells: BTreeMap::new(),
                });

        baseline_row.table = current_row.table.clone();
        baseline_row.key = current_row.key.clone();
        baseline_row.id = current_row.id.clone();
        baseline_row.entry_uid = current_row.entry_uid.clone();

        let mut languages_to_update = languages;
        if languages_to_update
            .iter()
            .any(|language| language != "format")
        {
            baseline_row.source_revision = current_row.source_revision.clone();
            baseline_row.source_hash = current_row.source_hash.clone();
            if let Some(source_cell) = current_row.cells.get(&workspace.source_language) {
                languages_to_update.insert(workspace.source_language.clone());
                baseline_row
                    .cells
                    .insert(workspace.source_language.clone(), source_cell.clone());
            }
        }

        for language in &languages_to_update {
            if let Some(cell) = current_row.cells.get(language) {
                baseline_row.cells.insert(language.clone(), cell.clone());
            }
        }
        baseline_row.row_hash = hash_row(
            &baseline_row.table,
            &baseline_row.entry_uid,
            &baseline_row.source_revision,
            &baseline_row.cells,
        );

        let current_value_row = current_values.get(&uid);
        let shard = shard_cache
            .entry(old_table_hash.clone())
            .or_insert_with(|| {
                read_content_value_shard(&workspace.root, &old_table_hash)
                    .ok()
                    .flatten()
            });
        let shard = shard.get_or_insert_with(|| ContentValueShard {
            schema_version: CONTENT_INDEX_SCHEMA_VERSION,
            baseline_id: next.baseline_id.clone(),
            table: table_key.clone(),
            table_hash: old_table_hash.clone(),
            rows: BTreeMap::new(),
        });
        let shard_row = shard
            .rows
            .entry(uid.clone())
            .or_insert_with(|| ContentValueRow {
                table: current_row.table.clone(),
                key: current_row.key.clone(),
                id: current_row.id.clone(),
                entry_uid: current_row.entry_uid.clone(),
                cells: BTreeMap::new(),
            });
        shard_row.table = current_row.table.clone();
        shard_row.key = current_row.key.clone();
        shard_row.id = current_row.id.clone();
        shard_row.entry_uid = current_row.entry_uid.clone();
        if let Some(values) = current_value_row {
            for language in &languages_to_update {
                if let Some(value) = values.cells.get(language) {
                    shard_row.cells.insert(language.clone(), value.clone());
                }
            }
        }
        updated_tables.insert(table_key);
    }

    for table_key in updated_tables {
        let Some(table) = next.tables.get_mut(&table_key) else {
            continue;
        };
        table.table_hash = hash_table(&table.table, &table.rows);
    }
    next.workspace_hash = hash_workspace(&next.tables);

    fs::create_dir_all(content_values_dir(&workspace.root))?;
    for (_, shard) in shard_cache {
        let Some(mut shard) = shard else {
            continue;
        };
        let Some(table) = next.tables.get(&shard.table) else {
            continue;
        };
        shard.baseline_id = next.baseline_id.clone();
        shard.table = table.table.clone();
        shard.table_hash = table.table_hash.clone();
        let path = content_value_shard_path(&workspace.root, &shard.table_hash);
        atomic_write(&path, serde_json::to_string_pretty(&shard)?.as_bytes())?;
    }
    prune_value_shards(&workspace.root, &next)?;
    atomic_write(
        &content_index_path(&workspace.root),
        serde_json::to_string_pretty(&next)?.as_bytes(),
    )
}

fn diff_against_content_index(
    workspace: &Workspace,
    current: &WorkspaceContentIndex,
    baseline: &WorkspaceContentIndex,
    history_state: Option<&HistoryState>,
    summary: &mut ChangesSummary,
) -> Vec<ChangeRowSummary> {
    let mut rows = Vec::new();
    let mut all_uids = BTreeSet::new();
    all_uids.extend(index_uids(current));
    all_uids.extend(index_uids(baseline));
    for uid in all_uids {
        let current_row = find_index_row(current, &uid);
        let old_row = find_index_row(baseline, &uid);
        let Some(template) = current_row.or(old_row) else {
            continue;
        };
        let cells = diff_row_cells(
            workspace,
            current_row,
            old_row,
            history_state,
            summary,
            false,
        );
        if cells.iter().any(interesting_cell) || current_row.is_none() || old_row.is_none() {
            rows.push(ChangeRowSummary {
                table: template.table.clone(),
                key: template.key.clone(),
                id: template.id.clone(),
                entry_uid: uid,
                status: row_status(current_row, old_row, &cells),
                cells,
            });
        }
    }
    rows
}

fn diff_against_release(
    workspace: &Workspace,
    current: &WorkspaceContentIndex,
    history_state: Option<&HistoryState>,
    release: &ReleaseSnapshot,
    summary: &mut ChangesSummary,
) -> Vec<ChangeRowSummary> {
    let release_index = release_content_index(release);
    let mut rows = Vec::new();
    let mut all_uids = BTreeSet::new();
    all_uids.extend(index_uids(current));
    all_uids.extend(index_uids(&release_index));
    for uid in all_uids {
        let current_row = find_index_row(current, &uid);
        let old_row = find_index_row(&release_index, &uid);
        let Some(template) = current_row.or(old_row) else {
            continue;
        };
        let cells = diff_row_cells(
            workspace,
            current_row,
            old_row,
            history_state,
            summary,
            true,
        );
        if cells.iter().any(interesting_cell) || current_row.is_none() || old_row.is_none() {
            rows.push(ChangeRowSummary {
                table: template.table.clone(),
                key: template.key.clone(),
                id: template.id.clone(),
                entry_uid: uid,
                status: row_status(current_row, old_row, &cells),
                cells,
            });
        }
    }
    rows
}

fn diff_row_cells(
    workspace: &Workspace,
    current_row: Option<&RowContentIndex>,
    old_row: Option<&RowContentIndex>,
    history_state: Option<&HistoryState>,
    summary: &mut ChangesSummary,
    release_mode: bool,
) -> Vec<ChangeCellSummary> {
    let mut languages = BTreeSet::new();
    if let Some(row) = current_row {
        languages.extend(row.cells.keys().cloned());
    }
    if let Some(row) = old_row {
        languages.extend(row.cells.keys().cloned());
    }
    let source_language = &workspace.source_language;
    let source_changed = match (old_row, current_row) {
        (Some(old), Some(new)) => old.source_revision != new.source_revision,
        (None, Some(_)) | (Some(_), None) => true,
        (None, None) => false,
    };
    let tracked = current_row
        .and_then(|row| tracked_entry(history_state, row))
        .or_else(|| old_row.and_then(|row| tracked_entry(history_state, row)));
    let current_source_revision = current_row
        .map(|row| row.source_revision.clone())
        .or_else(|| old_row.map(|row| row.source_revision.clone()))
        .unwrap_or_default();

    let mut cells = Vec::new();
    for language in languages {
        let old_cell = old_row.and_then(|row| row.cells.get(&language));
        let new_cell = current_row.and_then(|row| row.cells.get(&language));
        let old_hash = old_cell
            .map(|cell| cell.value_hash.clone())
            .unwrap_or_default();
        let new_hash = new_cell
            .map(|cell| cell.value_hash.clone())
            .unwrap_or_default();
        let changed = old_hash != new_hash;
        if changed {
            summary.cells_changed += 1;
        }
        let missing = language != *source_language
            && language != "format"
            && new_cell.map(|cell| cell.empty).unwrap_or(true);
        let target_changed = changed && language != *source_language && language != "format";
        let external = !release_mode && changed;
        let ambiguous = !release_mode && source_changed && target_changed;
        let translated_from_source_revision = tracked
            .and_then(|entry| {
                entry
                    .language_revisions
                    .get(&language)
                    .map(|state| state.translated_from_source_revision.clone())
            })
            .unwrap_or_default();
        let metadata_stale = !translated_from_source_revision.is_empty()
            && translated_from_source_revision != current_source_revision;
        let target_only_external_current =
            !release_mode && target_changed && !source_changed && language != *source_language;
        let stale = language != *source_language
            && language != "format"
            && !missing
            && (ambiguous
                || (!target_only_external_current
                    && (source_changed || metadata_stale)
                    && current_row.is_some()));
        let reason = if missing {
            "missing_translation"
        } else if ambiguous {
            "source_and_target_changed_external"
        } else if stale {
            "source_changed"
        } else if external {
            "external_target_edit"
        } else {
            ""
        }
        .to_string();
        let ai_candidate = language != *source_language
            && language != "format"
            && (missing || stale || ambiguous)
            && current_row.is_some();
        if missing {
            summary.missing += 1;
        }
        if stale {
            summary.stale += 1;
        }
        if external {
            summary.external_edits += 1;
        }
        if ambiguous {
            summary.ambiguous += 1;
        }
        let attention = ChangesAttentionCell {
            table: current_row
                .or(old_row)
                .map(|row| row.table.clone())
                .unwrap_or_default(),
            key: current_row
                .or(old_row)
                .map(|row| row.key.clone())
                .unwrap_or_default(),
            language: language.clone(),
            entry_uid: current_row
                .or(old_row)
                .map(|row| row.entry_uid.clone())
                .unwrap_or_default(),
            current_source_revision: current_source_revision.clone(),
            translated_from_source_revision: translated_from_source_revision.clone(),
            current_value: new_cell
                .map(|cell| cell.value_preview.clone())
                .unwrap_or_default(),
            reason: reason.clone(),
        };
        if stale {
            summary.stale_cells.push(attention.clone());
        }
        if missing {
            summary.missing_cells.push(attention.clone());
        }
        if ai_candidate {
            summary.ai_candidate_cells.push(attention);
        }
        cells.push(ChangeCellSummary {
            language,
            old_hash,
            new_hash,
            old_preview: old_cell
                .map(|cell| cell.value_preview.clone())
                .unwrap_or_default(),
            new_preview: new_cell
                .map(|cell| cell.value_preview.clone())
                .unwrap_or_default(),
            changed,
            stale,
            missing,
            external,
            ambiguous,
            ai_candidate,
            reason,
        });
    }
    cells
}

fn interesting_cell(cell: &ChangeCellSummary) -> bool {
    cell.changed || cell.stale || cell.missing || cell.ambiguous || cell.ai_candidate
}

fn row_status(
    current: Option<&RowContentIndex>,
    old: Option<&RowContentIndex>,
    cells: &[ChangeCellSummary],
) -> String {
    match (old, current) {
        (None, Some(_)) => "added".to_string(),
        (Some(_), None) => "deleted".to_string(),
        (Some(_), Some(_)) if cells.iter().any(|cell| cell.ambiguous) => "needs review".to_string(),
        (Some(_), Some(_)) if cells.iter().any(|cell| cell.stale || cell.missing) => {
            "needs attention".to_string()
        }
        (Some(_), Some(_)) if cells.iter().any(|cell| cell.changed) => "changed".to_string(),
        _ => "unchanged".to_string(),
    }
}

fn release_content_index(release: &ReleaseSnapshot) -> WorkspaceContentIndex {
    let mut tables = BTreeMap::<String, TableContentIndex>::new();
    for row in &release.rows {
        let cells = row
            .values
            .iter()
            .map(|(language, value)| {
                (
                    language.clone(),
                    CellContentIndex {
                        language: language.clone(),
                        value_hash: hash_cell(language, value),
                        value_preview: preview_text(value),
                        empty: value.trim().is_empty(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>();
        let row_index = RowContentIndex {
            table: row.table.clone(),
            key: row.key.clone(),
            id: row.id.clone(),
            entry_uid: row.entry_uid.clone(),
            source_revision: row.source_revision.clone(),
            source_hash: row
                .values
                .get(&release.source_language)
                .map(|value| hash_text(value))
                .unwrap_or_default(),
            row_hash: hash_row(&row.table, &row.entry_uid, &row.source_revision, &cells),
            cells,
        };
        tables
            .entry(row.table.clone())
            .or_insert_with(|| TableContentIndex {
                table: row.table.clone(),
                path: None,
                table_hash: String::new(),
                rows: BTreeMap::new(),
            })
            .rows
            .insert(row.entry_uid.clone(), row_index);
    }
    for table in tables.values_mut() {
        table.table_hash = hash_table(&table.table, &table.rows);
    }
    let workspace_hash = hash_workspace(&tables);
    WorkspaceContentIndex {
        schema_version: CONTENT_INDEX_SCHEMA_VERSION,
        baseline_id: format!("release:{}", release.version),
        created_at: release.created_at.clone(),
        source_language: release.source_language.clone(),
        workspace_hash,
        tables,
    }
}

fn current_value_rows(workspace: &Workspace) -> BTreeMap<String, ContentValueRow> {
    let mut out = BTreeMap::new();
    for table in workspace.tables.values().filter(|table| !table.is_resource) {
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let uid = entry_uid_for_table(table, entry);
            out.insert(
                uid.clone(),
                ContentValueRow {
                    table: table.key.clone(),
                    key: entry.key.clone(),
                    id: entry.id.clone(),
                    entry_uid: uid,
                    cells: row_values(table, entry, workspace),
                },
            );
        }
    }
    out
}

fn release_value_rows(release: &ReleaseSnapshot) -> BTreeMap<String, BTreeMap<String, String>> {
    release
        .rows
        .iter()
        .map(|row| (row.entry_uid.clone(), row.values.clone()))
        .collect()
}

fn baseline_old_cells(
    workspace: &Workspace,
    baseline: Option<&WorkspaceContentIndex>,
    uid: &str,
    shard_cache: &mut BTreeMap<String, Option<ContentValueShard>>,
) -> Result<BTreeMap<String, String>> {
    let Some(baseline) = baseline else {
        return Ok(BTreeMap::new());
    };
    let Some((table_hash, _row)) = find_index_table_row(baseline, uid) else {
        return Ok(BTreeMap::new());
    };
    if !shard_cache.contains_key(&table_hash) {
        let shard = read_content_value_shard(&workspace.root, &table_hash)?;
        shard_cache.insert(table_hash.clone(), shard);
    }
    Ok(shard_cache
        .get(&table_hash)
        .and_then(|shard| shard.as_ref())
        .and_then(|shard| shard.rows.get(uid))
        .map(|row| row.cells.clone())
        .unwrap_or_default())
}

fn resolve_requested_uid(
    current: &WorkspaceContentIndex,
    baseline: Option<&WorkspaceContentIndex>,
    release: Option<&ReleaseSnapshot>,
    requested: &ChangesRowValueRequest,
) -> Option<String> {
    if !requested.entry_uid.trim().is_empty() {
        return Some(requested.entry_uid.clone());
    }
    find_uid_by_table_key(current, &requested.table, &requested.key)
        .or_else(|| {
            baseline
                .and_then(|index| find_uid_by_table_key(index, &requested.table, &requested.key))
        })
        .or_else(|| {
            release.and_then(|snapshot| {
                snapshot
                    .rows
                    .iter()
                    .find(|row| row.table == requested.table && row.key == requested.key)
                    .map(|row| row.entry_uid.clone())
            })
        })
}

fn row_values(
    table: &StringTable,
    entry: &StringEntry,
    workspace: &Workspace,
) -> BTreeMap<String, String> {
    if table.is_translator {
        workspace
            .languages
            .iter()
            .map(|language| {
                (
                    language.clone(),
                    entry.values.get(language).cloned().unwrap_or_default(),
                )
            })
            .collect()
    } else {
        BTreeMap::from([(
            "format".to_string(),
            entry.format.clone().unwrap_or_default(),
        )])
    }
}

fn row_languages(table: &StringTable, workspace: &Workspace) -> Vec<String> {
    if table.is_translator {
        workspace.languages.clone()
    } else {
        vec!["format".to_string()]
    }
}

fn tracked_entry<'a>(
    state: Option<&'a HistoryState>,
    row: &RowContentIndex,
) -> Option<&'a crate::history::TrackedEntry> {
    state.and_then(|state| {
        state.entries.iter().find(|entry| {
            entry.entry_uid == row.entry_uid || (entry.table == row.table && entry.key == row.key)
        })
    })
}

fn upsert_history_entry(
    workspace: &Workspace,
    table: &StringTable,
    entry: &StringEntry,
    language: &str,
    source_revision: &str,
    value_hash: String,
    origin: &str,
    state: &mut HistoryState,
) {
    let uid = entry_uid_for_table(table, entry);
    let index = state
        .entries
        .iter()
        .position(|tracked| {
            tracked.entry_uid == uid || (tracked.table == table.key && tracked.key == entry.key)
        })
        .unwrap_or_else(|| {
            state
                .entries
                .push(tracked_entry_from(workspace, table, entry, origin));
            state.entries.len() - 1
        });
    state.entries[index].table = table.key.clone();
    state.entries[index].key = entry.key.clone();
    state.entries[index].id = entry.id.clone();
    state.entries[index].entry_uid = uid;
    state.entries[index].source_revision = source_revision.to_string();
    state.entries[index].source_hash = hash_text(&source_text(workspace, entry));
    state.entries[index].language_revisions.insert(
        language.to_string(),
        CellRevisionState {
            translated_from_source_revision: source_revision.to_string(),
            value_hash,
            updated_at: Utc::now().to_rfc3339(),
            origin: origin.to_string(),
        },
    );
}

fn index_uids(index: &WorkspaceContentIndex) -> Vec<String> {
    index
        .tables
        .values()
        .flat_map(|table| table.rows.keys().cloned())
        .collect()
}

fn find_index_row<'a>(index: &'a WorkspaceContentIndex, uid: &str) -> Option<&'a RowContentIndex> {
    index.tables.values().find_map(|table| table.rows.get(uid))
}

fn find_index_table_row<'a>(
    index: &'a WorkspaceContentIndex,
    uid: &str,
) -> Option<(String, &'a RowContentIndex)> {
    index.tables.values().find_map(|table| {
        table
            .rows
            .get(uid)
            .map(|row| (table.table_hash.clone(), row))
    })
}

fn find_uid_by_table_key(index: &WorkspaceContentIndex, table: &str, key: &str) -> Option<String> {
    index.tables.values().find_map(|table_index| {
        table_index
            .rows
            .values()
            .find(|row| row.table == table && row.key == key)
            .map(|row| row.entry_uid.clone())
    })
}

fn hash_cell(language: &str, value: &str) -> String {
    let normalized = normalize_text(value);
    let mut hasher = Sha256::new();
    hasher.update(b"cell\0");
    hasher.update(language.as_bytes());
    hasher.update(b"\0");
    hasher.update(normalized.len().to_string().as_bytes());
    hasher.update(b"\0");
    hasher.update(normalized.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn hash_row(
    table: &str,
    uid: &str,
    source_revision: &str,
    cells: &BTreeMap<String, CellContentIndex>,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"row\0");
    hasher.update(table.as_bytes());
    hasher.update(b"\0");
    hasher.update(uid.as_bytes());
    hasher.update(b"\0");
    hasher.update(source_revision.as_bytes());
    hasher.update(b"\0");
    for (language, cell) in cells {
        hasher.update(b"cell\0");
        hasher.update(language.as_bytes());
        hasher.update(b"\0");
        hasher.update(cell.value_hash.as_bytes());
        hasher.update(b"\0");
    }
    format!("{:x}", hasher.finalize())
}

fn hash_table(table: &str, rows: &BTreeMap<String, RowContentIndex>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"table\0");
    hasher.update(table.as_bytes());
    hasher.update(b"\0");
    for (uid, row) in rows {
        hasher.update(uid.as_bytes());
        hasher.update(b"\0");
        hasher.update(row.row_hash.as_bytes());
        hasher.update(b"\0");
    }
    format!("{:x}", hasher.finalize())
}

fn hash_workspace(tables: &BTreeMap<String, TableContentIndex>) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"workspace\0");
    for (table, index) in tables {
        hasher.update(table.as_bytes());
        hasher.update(b"\0");
        hasher.update(index.table_hash.as_bytes());
        hasher.update(b"\0");
    }
    format!("{:x}", hasher.finalize())
}

fn preview_text(value: &str) -> String {
    let normalized = normalize_text(value);
    if normalized.chars().count() <= PREVIEW_LIMIT {
        return normalized;
    }
    let mut out = normalized.chars().take(PREVIEW_LIMIT).collect::<String>();
    out.push_str("...");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{build_history_state, write_history_state};
    use std::collections::BTreeMap;
    use tempfile::tempdir;

    fn workspace_with_rows(rows: Vec<(&str, &str, &str)>) -> Workspace {
        let dir = tempdir().unwrap().keep();
        let mut entries = BTreeMap::new();
        let mut order = Vec::new();
        for (key, source, target) in rows {
            order.push(key.to_string());
            entries.insert(
                key.to_string(),
                StringEntry {
                    key: key.to_string(),
                    id: key.to_string(),
                    is_dynamic: false,
                    is_link: None,
                    values: BTreeMap::from([
                        ("English(en)".to_string(), source.to_string()),
                        ("French(fr)".to_string(), target.to_string()),
                    ]),
                    format: None,
                },
            );
        }
        Workspace {
            root: dir,
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            gabkit: None,
            locs: vec![],
            refs: vec![],
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::from([(
                "ui".to_string(),
                StringTable {
                    key: "ui".to_string(),
                    path: Some("ui.csv".to_string()),
                    output: None,
                    keyword: None,
                    is_translator: true,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
                    entries,
                    order,
                },
            )]),
            aliases: BTreeMap::new(),
            load_report: Default::default(),
        }
    }

    fn format_workspace(value: &str) -> Workspace {
        let dir = tempdir().unwrap().keep();
        Workspace {
            root: dir,
            languages: vec!["English(en)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            gabkit: None,
            locs: vec![],
            refs: vec![],
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::from([(
                "fmt".to_string(),
                StringTable {
                    key: "fmt".to_string(),
                    path: Some("fmt.csv".to_string()),
                    output: None,
                    keyword: None,
                    is_translator: false,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: vec![],
                    entries: BTreeMap::from([(
                        "coins".to_string(),
                        StringEntry {
                            key: "coins".to_string(),
                            id: String::new(),
                            is_dynamic: false,
                            is_link: None,
                            values: BTreeMap::new(),
                            format: Some(value.to_string()),
                        },
                    )]),
                    order: vec!["coins".to_string()],
                },
            )]),
            aliases: BTreeMap::new(),
            load_report: Default::default(),
        }
    }

    #[test]
    fn content_hash_ignores_row_order() {
        let first = build_content_index(&workspace_with_rows(vec![
            ("a", "One", "Un"),
            ("b", "Two", "Deux"),
        ]));
        let second = build_content_index(&workspace_with_rows(vec![
            ("b", "Two", "Deux"),
            ("a", "One", "Un"),
        ]));
        assert_eq!(first.workspace_hash, second.workspace_hash);
    }

    #[test]
    fn direct_source_edit_marks_target_stale() {
        let before = workspace_with_rows(vec![("a", "Old", "Ancien")]);
        let baseline = build_content_index(&before);
        let after = workspace_with_rows(vec![("a", "New", "Ancien")]);
        let history = build_history_state(&before, "baseline");
        let current = build_content_index(&after);
        let summary =
            build_changes_summary(&after, &current, Some(&baseline), Some(&history), None);
        assert_eq!(summary.stale, 1);
        assert_eq!(summary.ai_candidate_cells.len(), 1);
    }

    #[test]
    fn direct_target_edit_is_current_when_source_unchanged() {
        let before = workspace_with_rows(vec![("a", "Play", "Jouer")]);
        let baseline = build_content_index(&before);
        let after = workspace_with_rows(vec![("a", "Play", "Lancer")]);
        let history = build_history_state(&before, "baseline");
        let current = build_content_index(&after);
        let summary =
            build_changes_summary(&after, &current, Some(&baseline), Some(&history), None);
        assert_eq!(summary.stale, 0);
        assert_eq!(summary.ai_candidate_cells.len(), 0);
        assert_eq!(summary.external_edits, 1);
    }

    #[test]
    fn source_and_target_edit_is_ambiguous() {
        let before = workspace_with_rows(vec![("a", "Old", "Ancien")]);
        let baseline = build_content_index(&before);
        let after = workspace_with_rows(vec![("a", "New", "Nouveau")]);
        let history = build_history_state(&before, "baseline");
        let current = build_content_index(&after);
        let summary =
            build_changes_summary(&after, &current, Some(&baseline), Some(&history), None);
        assert_eq!(summary.ambiguous, 1);
        assert_eq!(summary.ai_candidate_cells.len(), 1);
    }

    #[test]
    fn reconcile_all_current_moves_scan_past_ambiguous_edit() {
        let before = workspace_with_rows(vec![("a", "Old", "Ancien")]);
        write_history_state(&before.root, &build_history_state(&before, "baseline")).unwrap();
        write_content_baseline(&before).unwrap();
        let mut after = workspace_with_rows(vec![("a", "New", "Nouveau")]);
        after.root = before.root.clone();
        let result = reconcile_changes(&after, "all_current", &[]).unwrap();
        assert_eq!(result.skipped_ambiguous, 0);
        let baseline = read_content_index(&after.root).unwrap().unwrap();
        let current = build_content_index(&after);
        let state = read_history_state(&after.root).unwrap();
        let summary = build_changes_summary(&after, &current, Some(&baseline), Some(&state), None);
        assert_eq!(summary.rows_changed, 0);
        assert_eq!(summary.ambiguous, 0);
    }

    #[test]
    fn reconcile_all_current_clears_metadata_only_stale_target() {
        let old = workspace_with_rows(vec![("a", "Old", "Ancien")]);
        let mut current = workspace_with_rows(vec![("a", "New", "Ancien")]);
        current.root = old.root.clone();
        write_history_state(&current.root, &build_history_state(&old, "baseline")).unwrap();
        write_content_baseline(&current).unwrap();

        let baseline = read_content_index(&current.root).unwrap().unwrap();
        let index = build_content_index(&current);
        let state = read_history_state(&current.root).unwrap();
        let before = build_changes_summary(&current, &index, Some(&baseline), Some(&state), None);
        assert_eq!(baseline.workspace_hash, index.workspace_hash);
        assert_eq!(before.stale, 1);

        let result = reconcile_changes(&current, "all_current", &[]).unwrap();
        assert_eq!(result.updated_cells, 1);

        let baseline = read_content_index(&current.root).unwrap().unwrap();
        let state = read_history_state(&current.root).unwrap();
        let after = build_changes_summary(&current, &index, Some(&baseline), Some(&state), None);
        assert_eq!(after.stale, 0);
        assert!(after.stale_cells.is_empty());
    }

    #[test]
    fn reconcile_mark_current_updates_only_selected_cells() {
        let before = workspace_with_rows(vec![("a", "Play", "Jouer"), ("b", "Quit", "Quitter")]);
        write_history_state(&before.root, &build_history_state(&before, "baseline")).unwrap();
        write_content_baseline(&before).unwrap();
        let mut after = workspace_with_rows(vec![("a", "Play", "Lancer"), ("b", "Quit", "Sortir")]);
        after.root = before.root.clone();

        let result = reconcile_changes(
            &after,
            "mark_current",
            &[ChangesReconcileCell {
                table: "ui".to_string(),
                key: "a".to_string(),
                language: "French(fr)".to_string(),
            }],
        )
        .unwrap();

        assert_eq!(result.updated_cells, 1);
        let baseline = read_content_index(&after.root).unwrap().unwrap();
        let current = build_content_index(&after);
        let state = read_history_state(&after.root).unwrap();
        let summary = build_changes_summary(&after, &current, Some(&baseline), Some(&state), None);
        assert_eq!(summary.rows_changed, 1);
        assert_eq!(summary.rows[0].key, "b");
        assert_eq!(summary.external_edits, 1);
    }

    #[test]
    fn reconcile_mark_current_resolves_selected_ambiguous_cell() {
        let before = workspace_with_rows(vec![("a", "Old", "Ancien")]);
        write_history_state(&before.root, &build_history_state(&before, "baseline")).unwrap();
        write_content_baseline(&before).unwrap();
        let mut after = workspace_with_rows(vec![("a", "New", "Nouveau")]);
        after.root = before.root.clone();

        reconcile_changes(
            &after,
            "mark_current",
            &[ChangesReconcileCell {
                table: "ui".to_string(),
                key: "a".to_string(),
                language: "French(fr)".to_string(),
            }],
        )
        .unwrap();

        let baseline = read_content_index(&after.root).unwrap().unwrap();
        let current = build_content_index(&after);
        let state = read_history_state(&after.root).unwrap();
        let summary = build_changes_summary(&after, &current, Some(&baseline), Some(&state), None);
        assert_eq!(summary.rows_changed, 0);
        assert_eq!(summary.ambiguous, 0);
    }

    #[test]
    fn added_and_deleted_rows_hydrate_values() {
        let before = workspace_with_rows(vec![("a", "Old", "Ancien")]);
        write_content_baseline(&before).unwrap();
        let baseline = read_content_index(&before.root).unwrap().unwrap();
        let mut after = workspace_with_rows(vec![("b", "New", "Nouveau")]);
        after.root = before.root.clone();
        let values = hydrate_change_row_values(
            &after,
            Some(&baseline),
            None,
            &[ChangesRowValueRequest {
                table: "ui".to_string(),
                key: "a".to_string(),
                entry_uid: "ui#id:a".to_string(),
            }],
        )
        .unwrap();
        assert_eq!(values.rows[0].cells[0].old_value, "Old");
    }

    #[test]
    fn format_rows_use_synthetic_format_cell() {
        let before = format_workspace("Gain {0}");
        let baseline = build_content_index(&before);
        let after = format_workspace("Gain {0} coins");
        let current = build_content_index(&after);
        let summary = build_changes_summary(&after, &current, Some(&baseline), None, None);
        assert_eq!(summary.cells_changed, 1);
        assert_eq!(summary.rows[0].cells[0].language, "format");
    }

    #[test]
    fn corrupt_value_shard_falls_back_to_empty_old_values() {
        let before = workspace_with_rows(vec![("a", "Old", "Ancien")]);
        let index = write_content_baseline(&before).unwrap();
        let table_hash = &index.tables["ui"].table_hash;
        fs::write(content_value_shard_path(&before.root, table_hash), "{bad").unwrap();
        let values = hydrate_change_row_values(
            &before,
            Some(&index),
            None,
            &[ChangesRowValueRequest {
                table: "ui".to_string(),
                key: "a".to_string(),
                entry_uid: "ui#id:a".to_string(),
            }],
        )
        .unwrap();
        assert!(values.rows[0]
            .cells
            .iter()
            .any(|cell| cell.old_value.is_empty()));
    }

    #[test]
    fn reconcile_unambiguous_target_edit_updates_history() {
        let before = workspace_with_rows(vec![("a", "Play", "Jouer")]);
        write_history_state(&before.root, &build_history_state(&before, "baseline")).unwrap();
        write_content_baseline(&before).unwrap();
        let mut after = workspace_with_rows(vec![("a", "Play", "Lancer")]);
        after.root = before.root.clone();
        let result = reconcile_changes(&after, "unambiguous", &[]).unwrap();
        assert_eq!(result.updated_cells, 1);
        let state = read_history_state(&after.root).unwrap();
        let revision = state.entries[0]
            .language_revisions
            .get("French(fr)")
            .unwrap();
        assert_eq!(
            revision.translated_from_source_revision,
            state.entries[0].source_revision
        );
    }
}
