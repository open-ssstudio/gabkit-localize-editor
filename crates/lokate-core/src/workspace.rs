use crate::history::{
    current_row_snapshot, record_cell_edit, record_row_created, record_row_deleted, CellEditRecord,
};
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
    /// The GabKit table name this table is exported as, for example `"UI"`. A table without one
    /// is authoring-only: it is read by references but has no `<Table>.csv` of its own.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub export: String,
    /// Legacy Unity output path (`final/UILocalize.csv`). Only its file stem, minus `Localize`,
    /// still means something: it names the exported table when `export` is not set.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub output: String,
    #[serde(default)]
    pub keyword: String,
    #[serde(default)]
    pub stylize: bool,
    #[serde(default)]
    pub style: String,
    #[serde(default, rename = "istranslator")]
    pub is_translator: bool,
    #[serde(default)]
    pub linkable: Option<LinkableMetadata>,
    #[serde(default, rename = "linkSource")]
    pub link_source: Option<LinkSourceMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocDocument {
    /// Where Generate writes, for example `"gabkit": { "output": "gabkit" }`; absent means the default.
    #[serde(default, deserialize_with = "gabkit_or_default")]
    pub gabkit: GabkitConfig,
    pub tables: Vec<FileMetadata>,
}

/// `"gabkit": null` is the same as no `gabkit` setting.
fn gabkit_or_default<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<GabkitConfig, D::Error> {
    Ok(Option::<GabkitConfig>::deserialize(deserializer)?.unwrap_or_default())
}

pub const DEFAULT_GABKIT_OUTPUT: &str = "gabkit";

/// The output directory setting of `loc.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GabkitConfig {
    /// Output directory relative to the workspace root.
    #[serde(default = "default_gabkit_output")]
    pub output: String,
}

impl Default for GabkitConfig {
    fn default() -> Self {
        Self {
            output: default_gabkit_output(),
        }
    }
}

fn default_gabkit_output() -> String {
    DEFAULT_GABKIT_OUTPUT.to_string()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum LocDocumentFormat {
    Canonical(LocDocument),
    Legacy(Vec<FileMetadata>),
}

/// Rejects a malformed `gabkit` value with a message that names it, instead of the
/// "did not match any variant" error of the untagged document format.
fn check_gabkit_value(document: &Value) -> Result<()> {
    let Some(gabkit) = document.get("gabkit") else {
        return Ok(());
    };
    let message = match gabkit {
        Value::Null => return Ok(()),
        Value::Object(object) => match object.get("output") {
            None | Some(Value::String(_)) => return Ok(()),
            Some(other) => format!(
                "loc.json gabkit.output must be a directory name string, not {}",
                json_kind(other)
            ),
        },
        other => format!(
            "loc.json gabkit must be an object such as {{\"output\": \"{DEFAULT_GABKIT_OUTPUT}\"}}, not {}",
            json_kind(other)
        ),
    };
    Err(WorkspaceError::Message(message))
}

fn json_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

pub fn parse_loc_document(data: &[u8]) -> Result<LocDocument> {
    let data = strip_bom(data);
    // The typed parse decides what loads, so Unity-only fields are simply not read; the untyped
    // read only rejects a malformed `gabkit` value, by name, before the typed error is returned.
    let parsed = serde_json::from_slice::<LocDocumentFormat>(data);
    if let Ok(value) = serde_json::from_slice::<Value>(data) {
        check_gabkit_value(&value)?;
    }
    let document = parsed?;
    Ok(match document {
        LocDocumentFormat::Canonical(document) => document,
        LocDocumentFormat::Legacy(tables) => LocDocument {
            gabkit: GabkitConfig::default(),
            tables,
        },
    })
}

/// Settings of a Lokate (Unity) workspace that the GabKit localize editor no longer reads.
/// Each is reported once as a `deprecated_setting` warning and otherwise ignored.
fn deprecated_loc_settings(data: &[u8]) -> Vec<String> {
    let Ok(value) = serde_json::from_slice::<Value>(strip_bom(data)) else {
        return Vec::new();
    };
    let mut notes = Vec::new();
    if value.get("dynamicAnalyzer").is_some() {
        notes.push(
            "loc.json dynamicAnalyzer is ignored: there is no Roslyn additional file any more; Generate writes gabkit/dynamic.json"
                .to_string(),
        );
    }
    let tables = value
        .as_array()
        .or_else(|| value.get("tables").and_then(Value::as_array));
    for table in tables.into_iter().flatten() {
        let key = table.get("key").and_then(Value::as_str).unwrap_or("?");
        if let Some(output) = table.get("output").and_then(Value::as_str) {
            if !output.trim().is_empty() {
                let has_export = table
                    .get("export")
                    .and_then(Value::as_str)
                    .is_some_and(|export| !export.trim().is_empty());
                notes.push(if has_export {
                    format!("table {key}: output {output:?} is ignored; the file is no longer written")
                } else {
                    format!(
                        "table {key}: output {output:?} is a Unity setting; only its file name still names the exported table, so write \"export\": \"{}\" instead",
                        crate::gabkit::legacy_export_name(output)
                    )
                });
            }
        }
    }
    notes
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkableMetadata {
    #[serde(rename = "type")]
    pub element_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkSourceMetadata {
    #[serde(rename = "type")]
    pub element_type: String,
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
    #[serde(default)]
    pub gabkit: GabkitConfig,
    pub locs: Vec<FileMetadata>,
    pub refs: Vec<FileMetadata>,
    pub styles: BTreeMap<String, StyleEntry>,
    pub json_sources: BTreeMap<String, Value>,
    pub tables: BTreeMap<String, StringTable>,
    #[serde(default)]
    pub aliases: BTreeMap<String, String>,
    pub load_report: DiagnosticReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringTable {
    pub key: String,
    pub path: Option<String>,
    /// The GabKit table name this table is exported as, when it is exported.
    pub export: Option<String>,
    pub keyword: Option<String>,
    pub is_translator: bool,
    pub is_resource: bool,
    pub stylize: bool,
    pub style: Option<String>,
    #[serde(default)]
    pub has_dynamic_column: bool,
    #[serde(default)]
    pub has_is_link_column: bool,
    pub languages: Vec<String>,
    pub entries: BTreeMap<String, StringEntry>,
    pub order: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StringEntry {
    pub key: String,
    pub id: String,
    #[serde(default)]
    pub is_dynamic: bool,
    #[serde(default)]
    pub is_link: Option<bool>,
    pub values: BTreeMap<String, String>,
    pub format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSummary {
    pub key: String,
    pub path: Option<String>,
    pub export: Option<String>,
    pub keyword: Option<String>,
    pub stylize: bool,
    pub style: Option<String>,
    pub is_translator: bool,
    pub is_format: bool,
    pub is_linkable: bool,
    pub rows: usize,
    pub languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowSummary {
    pub key: String,
    pub id: String,
    pub is_dynamic: bool,
    pub is_link: bool,
    pub source: String,
    pub target: Option<String>,
    pub missing_languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RowDetail {
    pub table: String,
    pub key: String,
    pub id: String,
    pub is_dynamic: bool,
    pub is_link: bool,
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
        let loc_bytes = fs::read(root.join("loc.json"))?;
        let loc_document = parse_loc_document(&loc_bytes)?;
        for note in deprecated_loc_settings(&loc_bytes) {
            load_report.push(Diagnostic::warning("deprecated_setting", note).at_file("loc.json"));
        }
        let gabkit = loc_document.gabkit;
        let locs = loc_document.tables;
        let refs: Vec<FileMetadata> = read_json(root.join("ref.json"))?;
        let styles = read_styles(root.join("style.json"))?;

        let mut tables = BTreeMap::new();
        let mut aliases = BTreeMap::new();
        let mut source_paths: BTreeMap<String, String> = BTreeMap::new();
        load_resource_tables(&root, &languages, &mut tables, &mut load_report)?;
        for loc in &locs {
            let key = loc.key.to_lowercase();
            let source_path_key = table_alias_signature(loc);
            if let Some(canonical) = source_paths.get(&source_path_key) {
                aliases.insert(key, canonical.clone());
                continue;
            }
            let table = load_configured_table(&root, &languages, loc, &mut load_report)?;
            source_paths.insert(source_path_key, table.key.clone());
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
            gabkit,
            locs,
            refs,
            styles,
            json_sources,
            tables,
            aliases,
            load_report,
        })
    }

    pub fn init_metadata_dirs(&self) -> std::io::Result<()> {
        for dir in [
            "cache",
            "snapshots",
            "imports",
            "exports",
            "history",
            "releases",
            "ai",
            "ai/context",
            "ai/drafts",
        ] {
            fs::create_dir_all(self.root.join(".lokate").join(dir))?;
        }
        Ok(())
    }

    pub fn table(&self, table: &str) -> Option<&StringTable> {
        let key = table.to_lowercase();
        self.tables.get(&key).or_else(|| {
            self.aliases
                .get(&key)
                .and_then(|canonical| self.tables.get(canonical))
        })
    }

    pub fn table_mut(&mut self, table: &str) -> Option<&mut StringTable> {
        let key = table.to_lowercase();
        let canonical = self.aliases.get(&key).cloned().unwrap_or(key);
        self.tables.get_mut(&canonical)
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
                export: table.export.clone(),
                keyword: table.keyword.clone(),
                stylize: table.stylize,
                style: table.style.clone(),
                is_translator: table.is_translator,
                is_format: !table.is_translator,
                is_linkable: self.table_is_linkable(&table.key),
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
                is_dynamic: entry.is_dynamic,
                is_link: self.entry_is_linked(table_key, entry),
                source: entry
                    .values
                    .get(&self.source_language)
                    .cloned()
                    .or_else(|| entry.format.clone())
                    .unwrap_or_default(),
                target: target_language.and_then(|lang| entry.values.get(lang).cloned()),
                missing_languages: table
                    .languages
                    .iter()
                    .filter(|language| {
                        entry
                            .values
                            .get(*language)
                            .map_or(true, |value| value.trim().is_empty())
                    })
                    .cloned()
                    .collect(),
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
            is_dynamic: entry.is_dynamic,
            is_link: self.entry_is_linked(table_key, entry),
            values: entry.values.clone(),
            format: entry.format.clone(),
            languages: table.languages.clone(),
        })
    }

    pub fn table_is_linkable(&self, table_key: &str) -> bool {
        let Some(canonical_key) = self.table(table_key).map(|table| table.key.clone()) else {
            return false;
        };
        self.locs.iter().any(|metadata| {
            (metadata.linkable.is_some() || metadata.stylize)
                && self
                    .table(&metadata.key)
                    .is_some_and(|table| table.key == canonical_key)
        })
    }

    pub fn entry_is_linked(&self, table_key: &str, entry: &StringEntry) -> bool {
        self.table_is_linkable(table_key) && entry.is_link.unwrap_or(true)
    }
}

impl StringTable {
    /// The GabKit table name, when this table is exported.
    pub fn export_name(&self) -> Option<&str> {
        self.export.as_deref().filter(|v| !v.is_empty())
    }
}

/// The export name of a table: `export`, else the legacy `output` stem.
pub(crate) fn export_of(metadata: &FileMetadata) -> Option<String> {
    let export = metadata.export.trim();
    if !export.is_empty() {
        return Some(export.to_string());
    }
    let output = metadata.output.trim();
    (!output.is_empty()).then(|| crate::gabkit::legacy_export_name(output))
}

fn read_json<T: for<'de> Deserialize<'de>>(path: impl AsRef<Path>) -> Result<T> {
    let data = fs::read(path)?;
    let data = strip_bom(&data);
    Ok(serde_json::from_slice(data)?)
}

fn read_styles(path: impl AsRef<Path>) -> Result<BTreeMap<String, StyleEntry>> {
    let data = fs::read(path)?;
    let value: Value = serde_json::from_slice(strip_bom(&data))?;
    let Some(root) = value.as_object() else {
        return Err(WorkspaceError::Message(
            "style.json must be an object keyed by style name".to_string(),
        ));
    };

    if root.values().all(is_style_entry_value) {
        return Ok(serde_json::from_value(value)?);
    }

    if root.len() == 1 {
        if let Some(legacy_styles) = root.values().next().and_then(Value::as_object) {
            if legacy_styles.values().all(is_style_entry_value) {
                return Ok(serde_json::from_value(Value::Object(
                    legacy_styles.clone(),
                ))?);
            }
        }
    }

    Err(WorkspaceError::Message(
        "style.json must contain one flat collection of style definitions".to_string(),
    ))
}

fn is_style_entry_value(value: &Value) -> bool {
    let Some(entry) = value.as_object() else {
        return false;
    };
    entry
        .keys()
        .all(|key| matches!(key.as_str(), "color" | "style" | "size" | "start" | "end"))
}

pub(crate) fn strip_bom(data: &[u8]) -> &[u8] {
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

fn normalize_metadata_path(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

fn table_alias_signature(metadata: &FileMetadata) -> String {
    let linkable = serde_json::to_string(&metadata.linkable).unwrap_or_default();
    let link_source = serde_json::to_string(&metadata.link_source).unwrap_or_default();
    [
        normalize_metadata_path(&metadata.path),
        metadata.is_translator.to_string(),
        export_of(metadata).unwrap_or_default().to_lowercase(),
        normalize_metadata_path(&metadata.keyword),
        metadata.style.to_lowercase(),
        metadata.stylize.to_string(),
        linkable,
        link_source,
    ]
    .join("|")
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
    let dynamic_idx = header_index(&headers, "Dynamic");
    let is_link_idx = header_index(&headers, "IsLink");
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
        let fallback = first_available_language_value(
            &record,
            &headers,
            key_idx,
            id_idx,
            dynamic_idx,
            is_link_idx,
        );
        let is_dynamic = dynamic_idx
            .map(|idx| parse_dynamic_value(field(&record, idx), key, &row_key, path, report))
            .unwrap_or(false);
        let is_link = is_link_idx
            .and_then(|idx| parse_is_link_value(field(&record, idx), key, &row_key, path, report));
        for language in languages {
            let value = language_indices
                .get(language)
                .map(|idx| field(&record, *idx).to_string())
                .unwrap_or_else(|| fallback.clone());
            values.insert(language.clone(), value);
        }
        order.push(row_key.clone());
        entries.insert(
            row_key.clone(),
            StringEntry {
                key: row_key,
                id,
                is_dynamic,
                is_link,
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
        export: metadata.and_then(export_of),
        keyword: metadata
            .map(|m| m.keyword.clone())
            .filter(|v| !v.is_empty()),
        is_translator: metadata.is_some_and(|m| m.is_translator),
        is_resource,
        stylize: metadata.is_some_and(|m| m.stylize),
        style: metadata.and_then(|m| (!m.style.is_empty()).then(|| m.style.clone())),
        has_dynamic_column: dynamic_idx.is_some(),
        has_is_link_column: is_link_idx.is_some(),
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
                is_dynamic: false,
                is_link: None,
                values: BTreeMap::new(),
                format: Some(format),
            },
        );
    }

    Ok(StringTable {
        key: key.to_string(),
        path: Some(metadata.path.clone()),
        export: export_of(metadata),
        keyword: (!metadata.keyword.is_empty()).then(|| metadata.keyword.clone()),
        is_translator: false,
        is_resource: false,
        stylize: metadata.stylize,
        style: (!metadata.style.is_empty()).then(|| metadata.style.clone()),
        has_dynamic_column: false,
        has_is_link_column: false,
        languages: Vec::new(),
        entries,
        order,
    })
}

pub fn write_language_table(path: &Path, table: &StringTable, languages: &[String]) -> Result<()> {
    let mut writer = WriterBuilder::new().from_path(path)?;
    let mut header = vec!["Key".to_string(), "Id".to_string()];
    header.extend(languages.iter().cloned());
    let write_dynamic =
        table.has_dynamic_column || table.entries.values().any(|entry| entry.is_dynamic);
    if write_dynamic {
        header.push("Dynamic".to_string());
    }
    let write_is_link =
        table.has_is_link_column || table.entries.values().any(|entry| entry.is_link.is_some());
    if write_is_link {
        header.push("IsLink".to_string());
    }
    writer.write_record(header)?;
    for key in &table.order {
        if let Some(entry) = table.entries.get(key) {
            let mut record = vec![entry.key.clone(), entry.id.clone()];
            for language in languages {
                record.push(entry.values.get(language).cloned().unwrap_or_default());
            }
            if write_dynamic {
                record.push(entry.is_dynamic.to_string());
            }
            if write_is_link {
                record.push(
                    entry
                        .is_link
                        .map(|value| value.to_string())
                        .unwrap_or_default(),
                );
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
    update_translator_cell_with_origin(
        workspace, table_key, row_key, row_key, "", language, value, "manual", None,
    )
}

pub fn update_translator_cell_with_origin(
    workspace: &mut Workspace,
    table_key: &str,
    row_key: &str,
    new_key: &str,
    id: &str,
    language: &str,
    value: &str,
    origin: &str,
    draft_id: Option<String>,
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
    let old_entry = table
        .entries
        .get(row_key)
        .ok_or_else(|| WorkspaceError::Message(format!("key {table_key}#{row_key} not found")))?;
    let old_key = old_entry.key.clone();
    let old_id = old_entry.id.clone();
    let old_value = old_entry.values.get(language).cloned().unwrap_or_default();
    if row_key != new_key {
        if new_key.trim().is_empty() {
            return Err(WorkspaceError::Message("key cannot be empty".to_string()));
        }
        if table.entries.contains_key(new_key) {
            return Err(WorkspaceError::Message(format!(
                "key {new_key} already exists"
            )));
        }
    }
    let new_id = if id.is_empty() {
        old_id.clone()
    } else {
        id.to_string()
    };
    if row_key != new_key {
        let mut moved = table.entries.remove(row_key).ok_or_else(|| {
            WorkspaceError::Message(format!("key {table_key}#{row_key} not found"))
        })?;
        moved.key = new_key.to_string();
        moved.id = new_id.clone();
        moved.values.insert(language.to_string(), value.to_string());
        for key in &mut table.order {
            if key == row_key {
                *key = new_key.to_string();
            }
        }
        table.entries.insert(new_key.to_string(), moved);
    } else {
        let entry = table.entries.get_mut(row_key).ok_or_else(|| {
            WorkspaceError::Message(format!("key {table_key}#{row_key} not found"))
        })?;
        entry.id = new_id.clone();
        entry.values.insert(language.to_string(), value.to_string());
    }
    let record = CellEditRecord {
        table: table.key.clone(),
        old_key,
        new_key: new_key.to_string(),
        old_id,
        new_id,
        language: language.to_string(),
        old_value,
        new_value: value.to_string(),
        origin: origin.to_string(),
        draft_id,
    };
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
    record_cell_edit(workspace, record)?;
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
    update_translator_cell_with_origin(
        workspace, table_key, row_key, new_key, new_id, language, value, "manual", None,
    )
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
    if new_key.trim().is_empty() {
        return Err(WorkspaceError::Message("key cannot be empty".to_string()));
    }
    if row_key != new_key && table.entries.contains_key(new_key) {
        return Err(WorkspaceError::Message(format!(
            "key {new_key} already exists"
        )));
    }
    let old_entry =
        table.entries.get(row_key).cloned().ok_or_else(|| {
            WorkspaceError::Message(format!("key {table_key}#{row_key} not found"))
        })?;
    let old_value = old_entry.format.clone().unwrap_or_default();
    let mut entry = table
        .entries
        .remove(row_key)
        .ok_or_else(|| WorkspaceError::Message(format!("key {table_key}#{row_key} not found")))?;
    entry.key = new_key.to_string();
    entry.format = Some(value.to_string());
    for key in &mut table.order {
        if key == row_key {
            *key = new_key.to_string();
        }
    }
    let record = CellEditRecord {
        table: table.key.clone(),
        old_key: old_entry.key,
        new_key: new_key.to_string(),
        old_id: old_entry.id,
        new_id: String::new(),
        language: "format".to_string(),
        old_value,
        new_value: value.to_string(),
        origin: "manual".to_string(),
        draft_id: None,
    };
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
    record_cell_edit(workspace, record)?;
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
            is_dynamic: false,
            is_link: None,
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
    record_row_created(workspace, &table_key, row_key, "manual")?;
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
            is_dynamic: false,
            is_link: None,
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
    record_row_created(workspace, &table_key, row_key, "manual")?;
    Ok(backup)
}

pub fn delete_row(workspace: &mut Workspace, table_key: &str, row_key: &str) -> Result<String> {
    let root = workspace.root.clone();
    let languages = workspace.languages.clone();
    let snapshot = {
        let table = workspace
            .table(table_key)
            .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
        let deleted = table
            .entries
            .get(row_key)
            .ok_or_else(|| WorkspaceError::Message(format!("key {row_key} not found")))?;
        current_row_snapshot(workspace, table, deleted)
    };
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
    record_row_deleted(&root, snapshot)?;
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
    record_row_created(workspace, &table_key, new_key, "duplicate")?;
    Ok(backup)
}

pub fn set_translator_rows_dynamic(
    workspace: &mut Workspace,
    table_key: &str,
    row_keys: &[String],
    is_dynamic: bool,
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

    let unique_keys = row_keys
        .iter()
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    if unique_keys.is_empty() {
        return Err(WorkspaceError::Message(
            "at least one key is required".to_string(),
        ));
    }
    for key in &unique_keys {
        if !table.entries.contains_key(key) {
            return Err(WorkspaceError::Message(format!("key {key} not found")));
        }
    }

    let changed = unique_keys.iter().any(|key| {
        table
            .entries
            .get(key)
            .is_some_and(|entry| entry.is_dynamic != is_dynamic)
    });
    if !changed {
        return Ok(String::new());
    }
    for key in unique_keys {
        if let Some(entry) = table.entries.get_mut(&key) {
            entry.is_dynamic = is_dynamic;
        }
    }
    table.has_dynamic_column = true;

    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let canonical_table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&canonical_table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {canonical_table_key} not found")))?;
    write_language_table(&full_path, table, &languages)?;
    Ok(backup)
}

pub fn set_translator_rows_link(
    workspace: &mut Workspace,
    table_key: &str,
    row_keys: &[String],
    is_link: bool,
) -> Result<String> {
    if !workspace.table_is_linkable(table_key) {
        return Err(WorkspaceError::Message(format!(
            "table {table_key} is not a linkable translator table"
        )));
    }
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

    let unique_keys = row_keys
        .iter()
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    if unique_keys.is_empty() {
        return Err(WorkspaceError::Message(
            "at least one key is required".to_string(),
        ));
    }
    for key in &unique_keys {
        if !table.entries.contains_key(key) {
            return Err(WorkspaceError::Message(format!("key {key} not found")));
        }
    }

    let changed = unique_keys.iter().any(|key| {
        table
            .entries
            .get(key)
            .is_some_and(|entry| entry.is_link != Some(is_link))
    });
    if !changed {
        return Ok(String::new());
    }
    for key in unique_keys {
        if let Some(entry) = table.entries.get_mut(&key) {
            entry.is_link = Some(is_link);
        }
    }
    table.has_is_link_column = true;

    let path = table
        .path
        .clone()
        .ok_or_else(|| WorkspaceError::Message("table has no source path".to_string()))?;
    let canonical_table_key = table.key.clone();
    let full_path = root.join(path);
    let backup = backup_file(&root, &full_path)?;
    let table = workspace
        .table(&canonical_table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {canonical_table_key} not found")))?;
    write_language_table(&full_path, table, &languages)?;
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
    dynamic_idx: Option<usize>,
    is_link_idx: Option<usize>,
) -> String {
    for idx in 0..headers.len() {
        if idx != key_idx && idx != id_idx && dynamic_idx != Some(idx) && is_link_idx != Some(idx) {
            let value = field(record, idx);
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }
    String::new()
}

fn parse_dynamic_value(
    value: &str,
    table_key: &str,
    row_key: &str,
    path: &Path,
    report: &mut DiagnosticReport,
) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("false") {
        return false;
    }
    if trimmed.eq_ignore_ascii_case("true") {
        return true;
    }
    report.push(
        Diagnostic::warning(
            "invalid_dynamic_flag",
            format!("Dynamic must be true, false, or blank; found {trimmed:?}."),
        )
        .at_entry(table_key, row_key, None)
        .at_file(path.display().to_string()),
    );
    false
}

fn parse_is_link_value(
    value: &str,
    table_key: &str,
    row_key: &str,
    path: &Path,
    report: &mut DiagnosticReport,
) -> Option<bool> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("true") {
        return Some(true);
    }
    if trimmed.eq_ignore_ascii_case("false") {
        return Some(false);
    }
    report.push(
        Diagnostic::warning(
            "invalid_is_link_flag",
            format!("IsLink must be true, false, or blank; found {trimmed:?}."),
        )
        .at_entry(table_key, row_key, None)
        .at_file(path.display().to_string()),
    );
    None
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_metadata_is_type_only_and_ignores_legacy_identity_fields() {
        let linkable: LinkableMetadata = serde_json::from_value(serde_json::json!({
            "type": "keyword",
            "idSource": "id"
        }))
        .unwrap();
        let link_source: LinkSourceMetadata = serde_json::from_value(serde_json::json!({
            "type": "perk",
            "idPattern": "^perk_(?P<id>[0-9]+)_des$"
        }))
        .unwrap();

        assert_eq!(linkable.element_type, "keyword");
        assert_eq!(link_source.element_type, "perk");
        assert_eq!(
            serde_json::to_value(linkable).unwrap(),
            serde_json::json!({"type": "keyword"})
        );
        assert_eq!(
            serde_json::to_value(link_source).unwrap(),
            serde_json::json!({"type": "perk"})
        );
    }

    #[test]
    fn parses_canonical_loc_document_and_ignores_unity_settings() {
        let document = parse_loc_document(
            br#"{
                "dynamicAnalyzer":"Studio.Project.Generator",
                "gabkit":{"output":"out"},
                "tables":[{"key":"ui","path":"translator/UI.csv","istranslator":true}]
            }"#,
        )
        .unwrap();

        assert_eq!(document.gabkit.output, "out");
        assert_eq!(document.tables.len(), 1);
        assert_eq!(document.tables[0].key, "ui");
        assert_eq!(
            deprecated_loc_settings(
                br#"{"dynamicAnalyzer":"X","tables":[{"key":"ui","path":"a.csv","output":"final/UILocalize.csv"}]}"#
            )
            .len(),
            2
        );
    }

    #[test]
    fn defaults_canonical_and_legacy_loc_documents_to_the_gabkit_directory() {
        let canonical =
            parse_loc_document(br#"{"tables":[{"key":"ui","path":"translator/UI.csv"}]}"#).unwrap();
        let legacy = parse_loc_document(
            br#"[{
                "key":"ui",
                "path":"translator/UI.csv",
                "dynamicAnalyzer":"Ignored.One"
            },{
                "key":"items",
                "path":"translator/Items.csv",
                "dynamicAnalyzer":"Ignored.Two"
            }]"#,
        )
        .unwrap();

        assert_eq!(canonical.gabkit.output, DEFAULT_GABKIT_OUTPUT);
        assert_eq!(legacy.gabkit.output, DEFAULT_GABKIT_OUTPUT);
        assert_eq!(legacy.tables.len(), 2);
    }

    #[test]
    fn reads_flat_style_collection() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("style.json");
        fs::write(
            &path,
            r##"{"info":{"color":"#40800c"},"emphasis":{"style":"bold"}}"##,
        )
        .unwrap();

        let styles = read_styles(path).unwrap();

        assert_eq!(styles.len(), 2);
        assert_eq!(styles.get("info").unwrap().color, "#40800c");
        assert_eq!(styles.get("emphasis").unwrap().style, "bold");
    }

    #[test]
    fn unwraps_one_legacy_style_collection() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("style.json");
        fs::write(&path, r##"{"legacy_theme":{"info":{"color":"#40800c"}}}"##).unwrap();

        let styles = read_styles(path).unwrap();

        assert_eq!(styles.len(), 1);
        assert_eq!(styles.get("info").unwrap().color, "#40800c");
    }

    #[test]
    fn rejects_multiple_legacy_style_collections() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("style.json");
        fs::write(
            &path,
            r##"{"theme_a":{"info":{"color":"#40800c"}},"theme_b":{"warning":{"color":"#ff784f"}}}"##,
        )
        .unwrap();

        let error = read_styles(path).unwrap_err();

        assert!(error
            .to_string()
            .contains("one flat collection of style definitions"));
    }

    #[test]
    fn same_path_tables_with_different_stylize_are_distinct() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join("language.json"),
            r#"["English(en)","French(fr)"]"#,
        )
        .unwrap();
        fs::write(dir.path().join("ref.json"), "[]").unwrap();
        fs::write(dir.path().join("style.json"), "{}").unwrap();
        fs::create_dir_all(dir.path().join("translator")).unwrap();
        fs::write(
            dir.path().join("translator/ItemTranslator.csv"),
            "Key,Id,English(en),French(fr)\npotion,1,Potion,Potion\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("loc.json"),
            r#"[
                {"key":"item_format","path":"translator/ItemTranslator.csv","istranslator":true},
                {"key":"item","path":"translator/ItemTranslator.csv","stylize":true,"istranslator":true}
            ]"#,
        )
        .unwrap();

        let workspace = Workspace::load(dir.path()).unwrap();
        assert_eq!(workspace.tables.len(), 2);
        assert!(workspace.aliases.is_empty());
        assert!(!workspace.table("item_format").unwrap().stylize);
        assert!(workspace.table("item").unwrap().stylize);
        assert_eq!(
            workspace
                .entry("item", "potion")
                .and_then(|entry| entry.values.get("English(en)"))
                .map(String::as_str),
            Some("Potion")
        );
    }

    #[test]
    fn same_path_tables_with_different_output_are_distinct() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("language.json"), r#"["English(en)"]"#).unwrap();
        fs::write(dir.path().join("ref.json"), "[]").unwrap();
        fs::write(dir.path().join("style.json"), "{}").unwrap();
        fs::create_dir_all(dir.path().join("translator")).unwrap();
        fs::write(
            dir.path().join("translator/UITranslator.csv"),
            "Key,Id,English(en)\nplay,1,Play\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("loc.json"),
            r#"[
                {"key":"general","path":"translator/UITranslator.csv","istranslator":true},
                {"key":"UITranslator","path":"translator/UITranslator.csv","output":"final/UILocalize.csv","istranslator":true}
            ]"#,
        )
        .unwrap();

        let workspace = Workspace::load(dir.path()).unwrap();
        assert_eq!(workspace.tables.len(), 2);
        assert!(workspace.aliases.is_empty());
        assert!(workspace.table("general").is_some());
        assert_eq!(
            workspace
                .table("uitranslator")
                .and_then(|table| table.export.as_deref()),
            Some("UI")
        );
    }

    #[test]
    fn same_path_tables_with_identical_metadata_can_alias() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("language.json"), r#"["English(en)"]"#).unwrap();
        fs::write(dir.path().join("ref.json"), "[]").unwrap();
        fs::write(dir.path().join("style.json"), "{}").unwrap();
        fs::create_dir_all(dir.path().join("translator")).unwrap();
        fs::write(
            dir.path().join("translator/KeywordTranslator.csv"),
            "Key,Id,English(en)\n106,1,Water\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("loc.json"),
            r#"[
                {"key":"keyword_a","path":"translator/KeywordTranslator.csv","istranslator":true},
                {"key":"keyword_b","path":"translator/KeywordTranslator.csv","istranslator":true}
            ]"#,
        )
        .unwrap();

        let workspace = Workspace::load(dir.path()).unwrap();
        assert_eq!(workspace.tables.len(), 1);
        assert_eq!(
            workspace.aliases.get("keyword_b").map(String::as_str),
            Some("keyword_a")
        );
        assert_eq!(
            workspace
                .entry("keyword_b", "106")
                .and_then(|entry| entry.values.get("English(en)"))
                .map(String::as_str),
            Some("Water")
        );
    }

    #[test]
    fn row_summaries_report_every_missing_language() {
        let languages = vec![
            "English(en)".to_string(),
            "French(fr)".to_string(),
            "Japanese(ja)".to_string(),
        ];
        let workspace = Workspace {
            root: PathBuf::new(),
            languages: languages.clone(),
            source_language: "English(en)".to_string(),
            gabkit: Default::default(),
            locs: Vec::new(),
            refs: Vec::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::from([(
                "ui".to_string(),
                StringTable {
                    key: "ui".to_string(),
                    path: Some("ui.csv".to_string()),
                    export: None,
                    keyword: None,
                    is_translator: true,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages,
                    entries: BTreeMap::from([(
                        "play".to_string(),
                        StringEntry {
                            key: "play".to_string(),
                            id: "1".to_string(),
                            is_dynamic: false,
                            is_link: None,
                            values: BTreeMap::from([
                                ("English(en)".to_string(), "Play".to_string()),
                                ("French(fr)".to_string(), "  ".to_string()),
                            ]),
                            format: None,
                        },
                    )]),
                    order: vec!["play".to_string()],
                },
            )]),
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        };

        let rows = workspace.list_rows("ui", Some("French(fr)")).unwrap();
        assert_eq!(
            rows[0].missing_languages,
            vec!["French(fr)".to_string(), "Japanese(ja)".to_string()]
        );
    }

    #[test]
    fn loads_dynamic_column_without_using_it_as_a_language_fallback() {
        let dir = dynamic_test_workspace(
            "Key,Id,English(en),Dynamic\nmarked,,Hello,TrUe\ninvalid,,Bye,yes\nblank,,Static,\n",
        );

        let workspace = Workspace::load(dir.path()).unwrap();
        let table = workspace.table("ui").unwrap();
        assert!(table.has_dynamic_column);
        assert!(table.entries["marked"].is_dynamic);
        assert!(!table.entries["invalid"].is_dynamic);
        assert!(!table.entries["blank"].is_dynamic);
        assert_eq!(table.entries["marked"].values["French(fr)"], "Hello");
        assert!(workspace.load_report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "invalid_dynamic_flag"
                && diagnostic.key.as_deref() == Some("invalid")
        }));
    }

    #[test]
    fn sets_dynamic_rows_atomically_and_preserves_the_column() {
        let dir =
            dynamic_test_workspace("Key,Id,English(en),French(fr)\none,,One,Un\ntwo,,Two,Deux\n");
        let mut workspace = Workspace::load(dir.path()).unwrap();
        let csv_path = dir.path().join("translator/UITranslator.csv");
        let before = fs::read_to_string(&csv_path).unwrap();

        let error = set_translator_rows_dynamic(
            &mut workspace,
            "ui",
            &["one".to_string(), "missing".to_string()],
            true,
        )
        .unwrap_err();
        assert!(error.to_string().contains("key missing not found"));
        assert!(!workspace.entry("ui", "one").unwrap().is_dynamic);
        assert_eq!(fs::read_to_string(&csv_path).unwrap(), before);

        set_translator_rows_dynamic(
            &mut workspace,
            "ui",
            &["one".to_string(), "two".to_string()],
            true,
        )
        .unwrap();
        assert!(workspace.entry("ui", "one").unwrap().is_dynamic);
        assert!(workspace.entry("ui", "two").unwrap().is_dynamic);
        let marked = fs::read_to_string(&csv_path).unwrap();
        assert!(marked.lines().next().unwrap().ends_with(",Dynamic"));
        assert!(marked.contains("one,,One,Un,true"));

        set_translator_rows_dynamic(
            &mut workspace,
            "ui",
            &["one".to_string(), "two".to_string()],
            false,
        )
        .unwrap();
        let unmarked = fs::read_to_string(&csv_path).unwrap();
        assert!(unmarked.lines().next().unwrap().ends_with(",Dynamic"));
        assert!(unmarked.contains("one,,One,Un,false"));
        assert!(unmarked.contains("two,,Two,Deux,false"));
    }

    #[test]
    fn loads_inherited_and_explicit_is_link_values_safely() {
        let dir = link_test_workspace(
            "Key,Id,English(en),Dynamic,IsLink\ninherited,,Hello,,\nexplicit,,Yes,,TrUe\nexcluded,,No,,false\ninvalid,,Fallback,,sometimes\n",
        );

        let workspace = Workspace::load(dir.path()).unwrap();
        let table = workspace.table("ui").unwrap();
        assert!(table.has_is_link_column);
        assert_eq!(table.entries["inherited"].is_link, None);
        assert_eq!(table.entries["explicit"].is_link, Some(true));
        assert_eq!(table.entries["excluded"].is_link, Some(false));
        assert_eq!(table.entries["invalid"].is_link, None);
        assert_eq!(table.entries["excluded"].values["French(fr)"], "No");
        assert!(workspace.entry_is_linked("ui", &table.entries["inherited"]));
        assert!(!workspace.entry_is_linked("ui", &table.entries["excluded"]));
        assert!(workspace.load_report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "invalid_is_link_flag"
                && diagnostic.key.as_deref() == Some("invalid")
        }));
    }

    #[test]
    fn sets_link_rows_atomically_and_preserves_inheritance() {
        let dir =
            link_test_workspace("Key,Id,English(en),French(fr)\none,,One,Un\ntwo,,Two,Deux\n");
        let mut workspace = Workspace::load(dir.path()).unwrap();
        let csv_path = dir.path().join("translator/UITranslator.csv");
        let before = fs::read_to_string(&csv_path).unwrap();

        let error = set_translator_rows_link(
            &mut workspace,
            "ui",
            &["one".to_string(), "missing".to_string()],
            false,
        )
        .unwrap_err();
        assert!(error.to_string().contains("key missing not found"));
        assert_eq!(workspace.entry("ui", "one").unwrap().is_link, None);
        assert_eq!(fs::read_to_string(&csv_path).unwrap(), before);

        set_translator_rows_link(&mut workspace, "ui", &["one".to_string()], false).unwrap();
        assert_eq!(workspace.entry("ui", "one").unwrap().is_link, Some(false));
        assert_eq!(workspace.entry("ui", "two").unwrap().is_link, None);
        let excluded = fs::read_to_string(&csv_path).unwrap();
        assert_eq!(
            excluded.lines().next().unwrap(),
            "Key,Id,English(en),French(fr),IsLink"
        );
        assert!(excluded.contains("one,,One,Un,false"));
        assert!(excluded.contains("two,,Two,Deux,"));

        duplicate_row(&mut workspace, "ui", "one", "one_copy").unwrap();
        create_translator_row(&mut workspace, "ui", "three", "", "English(en)", "Three").unwrap();
        assert_eq!(
            workspace.entry("ui", "one_copy").unwrap().is_link,
            Some(false)
        );
        assert_eq!(workspace.entry("ui", "three").unwrap().is_link, None);
    }

    #[test]
    fn derives_linkability_from_an_alias_sharing_the_canonical_csv() {
        let dir = dynamic_test_workspace("Key,Id,English(en)\none,,One\n");
        let mut workspace = Workspace::load(dir.path()).unwrap();
        workspace.locs.push(FileMetadata {
            key: "ui_alias".to_string(),
            path: "translator/UITranslator.csv".to_string(),
            export: String::new(),
            output: String::new(),
            keyword: String::new(),
            stylize: false,
            style: String::new(),
            is_translator: true,
            linkable: Some(LinkableMetadata {
                element_type: "ui".to_string(),
            }),
            link_source: None,
        });
        workspace
            .aliases
            .insert("ui_alias".to_string(), "ui".to_string());

        assert!(workspace.table_is_linkable("ui"));
        assert!(workspace.table_is_linkable("ui_alias"));
        let summary = workspace
            .list_tables()
            .into_iter()
            .find(|table| table.key == "ui")
            .unwrap();
        assert!(summary.is_linkable);
        assert!(workspace.list_rows("ui", None).unwrap()[0].is_link);
    }

    fn dynamic_test_workspace(csv: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("translator")).unwrap();
        fs::write(
            dir.path().join("language.json"),
            r#"["English(en)","French(fr)"]"#,
        )
        .unwrap();
        fs::write(dir.path().join("ref.json"), "[]").unwrap();
        fs::write(dir.path().join("style.json"), "{}").unwrap();
        fs::write(
            dir.path().join("loc.json"),
            r#"[{"key":"ui","path":"translator/UITranslator.csv","istranslator":true}]"#,
        )
        .unwrap();
        fs::write(dir.path().join("translator/UITranslator.csv"), csv).unwrap();
        dir
    }

    fn link_test_workspace(csv: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("translator")).unwrap();
        fs::write(
            dir.path().join("language.json"),
            r#"["English(en)","French(fr)"]"#,
        )
        .unwrap();
        fs::write(dir.path().join("ref.json"), "[]").unwrap();
        fs::write(dir.path().join("style.json"), "{}").unwrap();
        let loc = r#"[{"key":"ui","path":"translator/UITranslator.csv","istranslator":true,"linkable":{"type":"ui"}}]"#;
        fs::write(dir.path().join("loc.json"), loc).unwrap();
        fs::write(dir.path().join("translator/UITranslator.csv"), csv).unwrap();
        dir
    }
}
