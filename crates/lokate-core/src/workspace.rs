use crate::{Diagnostic, DiagnosticReport};
use csv::{ReaderBuilder, StringRecord, WriterBuilder};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("{0}")]
    Message(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Csv(#[from] csv::Error),
}

pub type Result<T> = std::result::Result<T, WorkspaceError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub key: String,
    pub path: String,
    #[serde(default)]
    pub output: String,
    #[serde(default)]
    pub keyword: String,
    #[serde(default)]
    pub stylize: bool,
    #[serde(default)]
    pub style: String,
    #[serde(default, rename = "istranslator")]
    pub is_translator: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleEntry {
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub style: String,
    #[serde(default)]
    pub size: String,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub root: PathBuf,
    pub languages: Vec<String>,
    pub source_language: String,
    pub locs: Vec<FileMetadata>,
    pub refs: Vec<FileMetadata>,
    pub styles: BTreeMap<String, BTreeMap<String, StyleEntry>>,
    pub json_sources: BTreeMap<String, Value>,
    pub tables: BTreeMap<String, StringTable>,
    pub load_report: DiagnosticReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringTable {
    pub key: String,
    pub path: Option<String>,
    pub output: Option<String>,
    pub keyword: Option<String>,
    pub is_translator: bool,
    pub is_resource: bool,
    pub stylize: bool,
    pub style: Option<String>,
    pub languages: Vec<String>,
    pub entries: BTreeMap<String, StringEntry>,
    pub order: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringEntry {
    pub key: String,
    pub id: String,
    pub values: BTreeMap<String, String>,
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSummary {
    pub key: String,
    pub path: Option<String>,
    pub output: Option<String>,
    pub is_translator: bool,
    pub is_format: bool,
    pub rows: usize,
    pub languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowSummary {
    pub key: String,
    pub id: String,
    pub source: String,
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowDetail {
    pub table: String,
    pub key: String,
    pub id: String,
    pub values: BTreeMap<String, String>,
    pub format: Option<String>,
    pub languages: Vec<String>,
}

impl Workspace {
    pub fn load(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        let mut load_report = DiagnosticReport {
            workspace: root.display().to_string(),
            diagnostics: Vec::new(),
        };
        let languages: Vec<String> = read_json(root.join("language.json"))?;
        if languages.is_empty() {
            return Err(WorkspaceError::Message(
                "language.json must include at least one language".to_string(),
            ));
        }
        let source_language = languages[0].clone();
        let locs: Vec<FileMetadata> = read_json(root.join("loc.json"))?;
        let refs: Vec<FileMetadata> = read_json(root.join("ref.json"))?;
        let styles: BTreeMap<String, BTreeMap<String, StyleEntry>> =
            read_json(root.join("style.json"))?;

        let mut tables = BTreeMap::new();
        load_resource_tables(&root, &languages, &mut tables, &mut load_report)?;
        for loc in &locs {
            let table = load_configured_table(&root, &languages, loc, &mut load_report)?;
            tables.insert(table.key.clone(), table);
        }

        let mut json_sources = BTreeMap::new();
        for reference in &refs {
            let path = root.join(&reference.path);
            match read_json::<Value>(&path) {
                Ok(value) => {
                    json_sources.insert(reference.key.clone(), value);
                }
                Err(err) => load_report.push(
                    Diagnostic::error(
                        "invalid_json_reference",
                        format!("Could not load JSON reference {}: {err}", reference.path),
                    )
                    .at_file(path.display().to_string()),
                ),
            }
        }

        Ok(Self {
            root,
            languages,
            source_language,
            locs,
            refs,
            styles,
            json_sources,
            tables,
            load_report,
        })
    }

    pub fn init_metadata_dirs(&self) -> std::io::Result<()> {
        for dir in ["cache", "snapshots", "imports", "exports"] {
            fs::create_dir_all(self.root.join(".lokate").join(dir))?;
        }
        Ok(())
    }

    pub fn table(&self, table: &str) -> Option<&StringTable> {
        self.tables.get(&table.to_lowercase())
    }

    pub fn table_mut(&mut self, table: &str) -> Option<&mut StringTable> {
        self.tables.get_mut(&table.to_lowercase())
    }

    pub fn entry(&self, table: &str, key: &str) -> Option<&StringEntry> {
        self.table(table).and_then(|table| table.entries.get(key))
    }

    pub fn list_tables(&self) -> Vec<TableSummary> {
        self.tables
            .values()
            .filter(|table| !table.is_resource)
            .map(|table| TableSummary {
                key: table.key.clone(),
                path: table.path.clone(),
                output: table.output.clone(),
                is_translator: table.is_translator,
                is_format: !table.is_translator,
                rows: table.entries.len(),
                languages: table.languages.clone(),
            })
            .collect()
    }

    pub fn list_rows(
        &self,
        table_key: &str,
        target_language: Option<&str>,
    ) -> Result<Vec<RowSummary>> {
        let table = self
            .table(table_key)
            .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
        let rows = table
            .order
            .iter()
            .filter_map(|key| table.entries.get(key))
            .map(|entry| RowSummary {
                key: entry.key.clone(),
                id: entry.id.clone(),
                source: entry
                    .values
                    .get(&self.source_language)
                    .cloned()
                    .or_else(|| entry.format.clone())
                    .unwrap_or_default(),
                target: target_language.and_then(|lang| entry.values.get(lang).cloned()),
            })
            .collect();
        Ok(rows)
    }

    pub fn get_row(&self, table_key: &str, row_key: &str) -> Result<RowDetail> {
        let table = self
            .table(table_key)
            .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
        let entry = table
            .entries
            .get(row_key)
            .ok_or_else(|| WorkspaceError::Message(format!("key {row_key} not found")))?;
        Ok(RowDetail {
            table: table.key.clone(),
            key: entry.key.clone(),
            id: entry.id.clone(),
            values: entry.values.clone(),
            format: entry.format.clone(),
            languages: table.languages.clone(),
        })
    }
}

impl StringTable {
    pub fn output_path(&self) -> Option<&str> {
        self.output.as_deref().filter(|v| !v.is_empty())
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: impl AsRef<Path>) -> Result<T> {
    let data = fs::read(path)?;
    let data = strip_bom(&data);
    Ok(serde_json::from_slice(data)?)
}

fn strip_bom(data: &[u8]) -> &[u8] {
    if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        &data[3..]
    } else {
        data
    }
}

fn load_resource_tables(
    root: &Path,
    languages: &[String],
    tables: &mut BTreeMap<String, StringTable>,
    report: &mut DiagnosticReport,
) -> Result<()> {
    let resource_dir = root.join("resource");
    if !resource_dir.exists() {
        report.push(
            Diagnostic::warning(
                "missing_resource_folder",
                "Resource folder is missing; no automatic resource CSV tables were loaded.",
            )
            .at_file(resource_dir.display().to_string()),
        );
        return Ok(());
    }

    for entry in fs::read_dir(resource_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|v| v.to_str()) != Some("csv") {
            continue;
        }
        let key = path
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or_default()
            .to_lowercase();
        let table = load_language_table(&key, &path, languages, None, true, report)?;
        tables.insert(key, table);
    }
    Ok(())
}

fn load_configured_table(
    root: &Path,
    languages: &[String],
    loc: &FileMetadata,
    report: &mut DiagnosticReport,
) -> Result<StringTable> {
    let key = loc.key.to_lowercase();
    let path = root.join(&loc.path);
    if loc.is_translator {
        load_language_table(&key, &path, languages, Some(loc), false, report)
    } else {
        load_format_table(&key, &path, loc)
    }
}

fn load_language_table(
    key: &str,
    path: &Path,
    languages: &[String],
    metadata: Option<&FileMetadata>,
    is_resource: bool,
    report: &mut DiagnosticReport,
) -> Result<StringTable> {
    let mut reader = ReaderBuilder::new().flexible(true).from_path(path)?;
    let headers = reader.headers()?.clone();
    let key_idx = header_index(&headers, "Key").unwrap_or(0);
    let id_idx = header_index(&headers, "Id").unwrap_or(1);
    let mut language_indices = BTreeMap::new();
    for language in languages {
        if let Some(index) = header_index(&headers, language) {
            language_indices.insert(language.clone(), index);
        } else {
            report.push(
                Diagnostic::warning(
                    "missing_language_column",
                    format!(
                        "Language column {language} is missing in {}",
                        path.display()
                    ),
                )
                .at_file(path.display().to_string()),
            );
        }
    }

    let mut entries = BTreeMap::new();
    let mut order = Vec::new();
    for record in reader.records() {
        let record = record?;
        let row_key = field(&record, key_idx).to_string();
        if row_key.is_empty() {
            continue;
        }
        let id = field(&record, id_idx).to_string();
        let mut values = BTreeMap::new();
        let fallback = first_available_language_value(&record, &headers, key_idx, id_idx);
        for language in languages {
            let value = language_indices
                .get(language)
                .map(|idx| field(&record, *idx).to_string())
                .unwrap_or_else(|| fallback.clone());
            let value = if metadata.is_some_and(|m| m.stylize) {
                format!("<style>{value}</style>")
            } else {
                value
            };
            values.insert(language.clone(), value);
        }
        order.push(row_key.clone());
        entries.insert(
            row_key.clone(),
            StringEntry {
                key: row_key,
                id,
                values,
                format: None,
            },
        );
    }

    Ok(StringTable {
        key: key.to_string(),
        path: metadata.map(|m| m.path.clone()).or_else(|| {
            path.file_name()
                .and_then(|v| v.to_str())
                .map(|v| format!("resource/{v}"))
        }),
        output: metadata.map(|m| m.output.clone()).filter(|v| !v.is_empty()),
        keyword: metadata
            .map(|m| m.keyword.clone())
            .filter(|v| !v.is_empty()),
        is_translator: metadata.is_some_and(|m| m.is_translator),
        is_resource,
        stylize: metadata.is_some_and(|m| m.stylize),
        style: metadata.and_then(|m| (!m.style.is_empty()).then(|| m.style.clone())),
        languages: languages.to_vec(),
        entries,
        order,
    })
}

fn load_format_table(key: &str, path: &Path, metadata: &FileMetadata) -> Result<StringTable> {
    let mut reader = ReaderBuilder::new().flexible(true).from_path(path)?;
    let headers = reader.headers()?.clone();
    let key_idx = header_index(&headers, "Key").unwrap_or(0);
    let format_idx = header_index(&headers, "Format").unwrap_or(1);
    let mut entries = BTreeMap::new();
    let mut order = Vec::new();

    for record in reader.records() {
        let record = record?;
        let row_key = field(&record, key_idx).to_string();
        if row_key.is_empty() {
            continue;
        }
        let format = field(&record, format_idx).to_string();
        order.push(row_key.clone());
        entries.insert(
            row_key.clone(),
            StringEntry {
                key: row_key,
                id: String::new(),
                values: BTreeMap::new(),
                format: Some(format),
            },
        );
    }

    Ok(StringTable {
        key: key.to_string(),
        path: Some(metadata.path.clone()),
        output: (!metadata.output.is_empty()).then(|| metadata.output.clone()),
        keyword: (!metadata.keyword.is_empty()).then(|| metadata.keyword.clone()),
        is_translator: false,
        is_resource: false,
        stylize: metadata.stylize,
        style: (!metadata.style.is_empty()).then(|| metadata.style.clone()),
        languages: Vec::new(),
        entries,
        order,
    })
}

pub fn write_language_table(path: &Path, table: &StringTable, languages: &[String]) -> Result<()> {
    let mut writer = WriterBuilder::new().from_path(path)?;
    let mut header = vec!["Key".to_string(), "Id".to_string()];
    header.extend(languages.iter().cloned());
    writer.write_record(header)?;
    for key in &table.order {
        if let Some(entry) = table.entries.get(key) {
            let mut record = vec![entry.key.clone(), entry.id.clone()];
            for language in languages {
                record.push(entry.values.get(language).cloned().unwrap_or_default());
            }
            writer.write_record(record)?;
        }
    }
    writer.flush()?;
    Ok(())
}

pub fn write_format_table(path: &Path, table: &StringTable) -> Result<()> {
    let mut writer = WriterBuilder::new().from_path(path)?;
    writer.write_record(["Key", "Format"])?;
    for key in &table.order {
        if let Some(entry) = table.entries.get(key) {
            writer.write_record([entry.key.as_str(), entry.format.as_deref().unwrap_or("")])?;
        }
    }
    writer.flush()?;
    Ok(())
}

pub fn update_translator_cell(
    workspace: &mut Workspace,
    table_key: &str,
    row_key: &str,
    language: &str,
    value: &str,
) -> Result<String> {
    let root = workspace.root.clone();
    let languages = workspace.languages.clone();
    let table = workspace
        .table_mut(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if !table.is_translator {
        return Err(WorkspaceError::Message(format!(
            "table {} is not a translator table",
            table.key
        )));
    }
    let entry = table
        .entries
        .get_mut(row_key)
        .ok_or_else(|| WorkspaceError::Message(format!("key {row_key} not found")))?;
    entry.values.insert(language.to_string(), value.to_string());
    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    write_language_table(&full_path, table, &languages)?;
    Ok(backup)
}

pub fn update_translator_row(
    workspace: &mut Workspace,
    table_key: &str,
    row_key: &str,
    new_key: &str,
    new_id: &str,
    language: &str,
    value: &str,
) -> Result<String> {
    let root = workspace.root.clone();
    let languages = workspace.languages.clone();
    let table = workspace
        .table_mut(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if !table.is_translator {
        return Err(WorkspaceError::Message(format!(
            "table {} is not a translator table",
            table.key
        )));
    }
    if new_key.trim().is_empty() {
        return Err(WorkspaceError::Message("key cannot be empty".to_string()));
    }
    if row_key != new_key && table.entries.contains_key(new_key) {
        return Err(WorkspaceError::Message(format!(
            "key {new_key} already exists"
        )));
    }

    let mut entry = table
        .entries
        .remove(row_key)
        .ok_or_else(|| WorkspaceError::Message(format!("key {row_key} not found")))?;
    entry.key = new_key.to_string();
    entry.id = new_id.to_string();
    entry.values.insert(language.to_string(), value.to_string());
    for key in &mut table.order {
        if key == row_key {
            *key = new_key.to_string();
        }
    }
    table.entries.insert(new_key.to_string(), entry);

    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    write_language_table(&full_path, table, &languages)?;
    Ok(backup)
}

pub fn update_format_row(
    workspace: &mut Workspace,
    table_key: &str,
    row_key: &str,
    new_key: &str,
    value: &str,
) -> Result<String> {
    let root = workspace.root.clone();
    let table = workspace
        .table_mut(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if table.is_translator {
        return Err(WorkspaceError::Message(format!(
            "table {} is not a format table",
            table.key
        )));
    }
    let mut entry = table
        .entries
        .remove(row_key)
        .ok_or_else(|| WorkspaceError::Message(format!("key {row_key} not found")))?;
    entry.key = new_key.to_string();
    entry.format = Some(value.to_string());
    for key in &mut table.order {
        if key == row_key {
            *key = new_key.to_string();
        }
    }
    table.entries.insert(new_key.to_string(), entry);
    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    write_format_table(&full_path, table)?;
    Ok(backup)
}

pub fn create_translator_row(
    workspace: &mut Workspace,
    table_key: &str,
    row_key: &str,
    id: &str,
    language: &str,
    value: &str,
) -> Result<String> {
    let root = workspace.root.clone();
    let languages = workspace.languages.clone();
    let table = workspace
        .table_mut(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if !table.is_translator {
        return Err(WorkspaceError::Message(format!(
            "table {} is not a translator table",
            table.key
        )));
    }
    if row_key.trim().is_empty() {
        return Err(WorkspaceError::Message("key cannot be empty".to_string()));
    }
    if table.entries.contains_key(row_key) {
        return Err(WorkspaceError::Message(format!(
            "key {row_key} already exists"
        )));
    }

    let mut values = BTreeMap::new();
    for lang in &languages {
        values.insert(lang.clone(), String::new());
    }
    values.insert(language.to_string(), value.to_string());
    table.order.push(row_key.to_string());
    table.entries.insert(
        row_key.to_string(),
        StringEntry {
            key: row_key.to_string(),
            id: id.to_string(),
            values,
            format: None,
        },
    );

    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    write_language_table(&full_path, table, &languages)?;
    Ok(backup)
}

pub fn create_format_row(
    workspace: &mut Workspace,
    table_key: &str,
    row_key: &str,
    value: &str,
) -> Result<String> {
    let root = workspace.root.clone();
    let table = workspace
        .table_mut(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if table.is_translator {
        return Err(WorkspaceError::Message(format!(
            "table {} is not a format table",
            table.key
        )));
    }
    if row_key.trim().is_empty() {
        return Err(WorkspaceError::Message("key cannot be empty".to_string()));
    }
    if table.entries.contains_key(row_key) {
        return Err(WorkspaceError::Message(format!(
            "key {row_key} already exists"
        )));
    }

    table.order.push(row_key.to_string());
    table.entries.insert(
        row_key.to_string(),
        StringEntry {
            key: row_key.to_string(),
            id: String::new(),
            values: BTreeMap::new(),
            format: Some(value.to_string()),
        },
    );

    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    write_format_table(&full_path, table)?;
    Ok(backup)
}

pub fn delete_row(workspace: &mut Workspace, table_key: &str, row_key: &str) -> Result<String> {
    let root = workspace.root.clone();
    let languages = workspace.languages.clone();
    let table = workspace
        .table_mut(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if row_key.trim().is_empty() {
        return Err(WorkspaceError::Message("key cannot be empty".to_string()));
    }
    if table.entries.remove(row_key).is_none() {
        return Err(WorkspaceError::Message(format!("key {row_key} not found")));
    }
    table.order.retain(|key| key != row_key);

    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let is_translator = table.is_translator;
    let table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if is_translator {
        write_language_table(&full_path, table, &languages)?;
    } else {
        write_format_table(&full_path, table)?;
    }
    Ok(backup)
}

pub fn duplicate_row(
    workspace: &mut Workspace,
    table_key: &str,
    row_key: &str,
    new_key: &str,
) -> Result<String> {
    let root = workspace.root.clone();
    let languages = workspace.languages.clone();
    let table = workspace
        .table_mut(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if new_key.trim().is_empty() {
        return Err(WorkspaceError::Message("key cannot be empty".to_string()));
    }
    if table.entries.contains_key(new_key) {
        return Err(WorkspaceError::Message(format!(
            "key {new_key} already exists"
        )));
    }
    let mut entry = table
        .entries
        .get(row_key)
        .cloned()
        .ok_or_else(|| WorkspaceError::Message(format!("key {row_key} not found")))?;
    entry.key = new_key.to_string();
    table.order.push(new_key.to_string());
    table.entries.insert(new_key.to_string(), entry);

    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let is_translator = table.is_translator;
    let table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if is_translator {
        write_language_table(&full_path, table, &languages)?;
    } else {
        write_format_table(&full_path, table)?;
    }
    Ok(backup)
}

fn header_index(headers: &StringRecord, name: &str) -> Option<usize> {
    headers.iter().position(|header| header == name)
}

fn field(record: &StringRecord, index: usize) -> &str {
    record.get(index).unwrap_or("")
}

fn first_available_language_value(
    record: &StringRecord,
    headers: &StringRecord,
    key_idx: usize,
    id_idx: usize,
) -> String {
    for idx in 0..headers.len() {
        if idx != key_idx && idx != id_idx {
            let value = field(record, idx);
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }
    String::new()
}

fn backup_file(root: &Path, path: &Path) -> Result<String> {
    let dir = root.join(".lokate").join("snapshots");
    fs::create_dir_all(&dir)?;
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or("table.csv");
    let stamp = chrono::Utc::now().format("%Y%m%d%H%M%S");
    let backup = dir.join(format!("{stamp}-{name}.bak"));
    if path.exists() {
        fs::copy(path, &backup)?;
    }
    Ok(backup.display().to_string())
}

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or_else(|| Path::new(".")))?;
    use std::io::Write;
    tmp.write_all(bytes)?;
    tmp.flush()?;
    tmp.persist(path)
        .map_err(|err| WorkspaceError::Io(err.error))?;
    Ok(())
}
