use crate::history::source_revision_for_entry;
use crate::workspace::{atomic_write, write_language_table, Workspace, WorkspaceError};
use chrono::{DateTime, Utc};
use csv::{ReaderBuilder, WriterBuilder};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageManifest {
    pub workspace_id: String,
    pub package_id: Uuid,
    pub source_language: String,
    pub target_language: String,
    pub tables: Vec<String>,
    pub tool_version: String,
    pub exported_at: DateTime<Utc>,
    pub rows: Vec<PackageRowManifest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageRowManifest {
    pub table: String,
    pub key: String,
    pub source_hash: String,
    pub original_target_hash: String,
    #[serde(default)]
    pub source_revision: String,
    #[serde(default)]
    pub translated_from_source_revision: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub rows: usize,
    pub package_dir: String,
    pub csv_path: String,
    pub manifest_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreview {
    pub package_dir: String,
    pub target_language: String,
    pub matched_rows: usize,
    pub changed_rows: usize,
    pub unchanged_rows: usize,
    pub unknown_keys: Vec<String>,
    pub stale_sources: Vec<String>,
    pub target_conflicts: Vec<String>,
    pub changes: Vec<ImportChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportChange {
    pub table: String,
    pub key: String,
    pub old_value: String,
    pub new_value: String,
    pub status: String,
    pub comment: String,
    pub context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub preview: ImportPreview,
    pub updated_rows: usize,
    pub backups: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct PackageCsvRow {
    #[serde(rename = "Table")]
    table: String,
    #[serde(rename = "Key")]
    key: String,
    #[serde(rename = "Id")]
    id: String,
    #[serde(rename = "English(en)")]
    source: String,
    #[serde(rename = "TargetLanguage")]
    target: String,
    #[serde(rename = "Status")]
    status: String,
    #[serde(rename = "Comment")]
    comment: String,
    #[serde(rename = "Context")]
    context: String,
}

pub fn export_package(
    workspace: &Workspace,
    table_key: &str,
    target_language: &str,
    out_dir: impl AsRef<Path>,
) -> crate::workspace::Result<ExportResult> {
    let table = workspace
        .table(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if !table.is_translator {
        return Err(WorkspaceError::Message(format!(
            "table {} is not a translator table",
            table.key
        )));
    }
    if !workspace
        .languages
        .iter()
        .any(|lang| lang == target_language)
    {
        return Err(WorkspaceError::Message(format!(
            "language {target_language} not found"
        )));
    }

    let out_dir = out_dir.as_ref();
    fs::create_dir_all(out_dir.join("assets"))?;
    let csv_path = out_dir.join("translate.csv");
    let manifest_path = out_dir.join("manifest.json");

    let mut manifest = PackageManifest {
        workspace_id: workspace_id(workspace),
        package_id: Uuid::new_v4(),
        source_language: workspace.source_language.clone(),
        target_language: target_language.to_string(),
        tables: vec![table.key.clone()],
        tool_version: env!("CARGO_PKG_VERSION").to_string(),
        exported_at: Utc::now(),
        rows: Vec::new(),
    };

    let mut writer = WriterBuilder::new().from_path(&csv_path)?;
    writer.write_record([
        "Table",
        "Key",
        "Id",
        "English(en)",
        "TargetLanguage",
        "Status",
        "Comment",
        "Context",
    ])?;
    for key in &table.order {
        let Some(entry) = table.entries.get(key) else {
            continue;
        };
        let source = entry
            .values
            .get(&workspace.source_language)
            .cloned()
            .unwrap_or_default();
        let target = entry
            .values
            .get(target_language)
            .cloned()
            .unwrap_or_default();
        writer.write_record([
            table.key.as_str(),
            entry.key.as_str(),
            entry.id.as_str(),
            source.as_str(),
            target.as_str(),
            "Todo",
            "",
            "",
        ])?;
        manifest.rows.push(PackageRowManifest {
            table: table.key.clone(),
            key: entry.key.clone(),
            source_hash: hash(&source),
            original_target_hash: hash(&target),
            source_revision: source_revision_for_entry(workspace, table, entry),
            translated_from_source_revision: source_revision_for_entry(workspace, table, entry),
        });
    }
    writer.flush()?;
    atomic_write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest)?.as_bytes(),
    )?;

    Ok(ExportResult {
        rows: manifest.rows.len(),
        package_dir: out_dir.display().to_string(),
        csv_path: csv_path.display().to_string(),
        manifest_path: manifest_path.display().to_string(),
    })
}

pub fn import_preview(
    workspace: &Workspace,
    package_dir: impl AsRef<Path>,
) -> crate::workspace::Result<ImportPreview> {
    let package_dir = package_dir.as_ref();
    let manifest = read_manifest(package_dir)?;
    if manifest.workspace_id != workspace_id(workspace) {
        return Err(WorkspaceError::Message(
            "package was exported from a different workspace".to_string(),
        ));
    }
    let manifest_rows = manifest
        .rows
        .iter()
        .map(|row| (format!("{}#{}", row.table, row.key), row))
        .collect::<BTreeMap<_, _>>();
    let mut preview = ImportPreview {
        package_dir: package_dir.display().to_string(),
        target_language: manifest.target_language.clone(),
        matched_rows: 0,
        changed_rows: 0,
        unchanged_rows: 0,
        unknown_keys: Vec::new(),
        stale_sources: Vec::new(),
        target_conflicts: Vec::new(),
        changes: Vec::new(),
    };

    for row in read_package_rows(package_dir)? {
        let id = format!("{}#{}", row.table.to_lowercase(), row.key);
        let Some(entry) = workspace.entry(&row.table, &row.key) else {
            preview.unknown_keys.push(id);
            continue;
        };
        preview.matched_rows += 1;
        let source = entry
            .values
            .get(&workspace.source_language)
            .cloned()
            .unwrap_or_default();
        let current_target = entry
            .values
            .get(&manifest.target_language)
            .cloned()
            .unwrap_or_default();
        if let Some(manifest_row) = manifest_rows.get(&id) {
            if manifest_row.source_hash != hash(&source) {
                preview.stale_sources.push(id.clone());
            }
            if manifest_row.original_target_hash != hash(&current_target) {
                preview.target_conflicts.push(id.clone());
            }
        }
        if current_target == row.target {
            preview.unchanged_rows += 1;
        } else {
            preview.changed_rows += 1;
            preview.changes.push(ImportChange {
                table: row.table.to_lowercase(),
                key: row.key,
                old_value: current_target,
                new_value: row.target,
                status: row.status,
                comment: row.comment,
                context: row.context,
            });
        }
    }

    Ok(preview)
}

pub fn import_package(
    workspace: &mut Workspace,
    package_dir: impl AsRef<Path>,
) -> crate::workspace::Result<ImportResult> {
    let preview = import_preview(workspace, package_dir)?;
    if !preview.stale_sources.is_empty() || !preview.target_conflicts.is_empty() {
        return Err(WorkspaceError::Message(
            "import has stale sources or target conflicts; resolve with import-preview first"
                .to_string(),
        ));
    }

    let mut touched_tables = BTreeMap::<String, PathBuf>::new();
    for change in &preview.changes {
        let root = workspace.root.clone();
        let Some(table) = workspace.table_mut(&change.table) else {
            continue;
        };
        let Some(entry) = table.entries.get_mut(&change.key) else {
            continue;
        };
        entry
            .values
            .insert(preview.target_language.clone(), change.new_value.clone());
        if let Some(path) = &table.path {
            touched_tables.insert(table.key.clone(), root.join(path));
        }
    }

    let mut backups = Vec::new();
    for (table_key, path) in touched_tables {
        if path.exists() {
            let backup = backup_path(workspace, &path)?;
            fs::copy(&path, &backup)?;
            backups.push(backup.display().to_string());
        }
        let table = workspace
            .table(&table_key)
            .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} disappeared")))?;
        write_language_table(&path, table, &workspace.languages)?;
    }

    Ok(ImportResult {
        updated_rows: preview.changes.len(),
        preview,
        backups,
    })
}

fn read_manifest(package_dir: &Path) -> crate::workspace::Result<PackageManifest> {
    let data = fs::read(package_dir.join("manifest.json"))?;
    Ok(serde_json::from_slice(&data)?)
}

fn read_package_rows(package_dir: &Path) -> crate::workspace::Result<Vec<PackageCsvRow>> {
    let mut reader = ReaderBuilder::new().from_path(package_dir.join("translate.csv"))?;
    let mut rows = Vec::new();
    for row in reader.deserialize() {
        let row: PackageCsvRow = row?;
        let _ = (&row.id, &row.source);
        rows.push(row);
    }
    Ok(rows)
}

fn workspace_id(workspace: &Workspace) -> String {
    hash(&workspace.root.to_string_lossy())
}

fn hash(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn backup_path(workspace: &Workspace, path: &Path) -> crate::workspace::Result<PathBuf> {
    let dir = workspace.root.join(".lokate").join("snapshots");
    fs::create_dir_all(&dir)?;
    let stamp = Utc::now().format("%Y%m%d%H%M%S");
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or("table.csv");
    Ok(dir.join(format!("{stamp}-{name}.bak")))
}
