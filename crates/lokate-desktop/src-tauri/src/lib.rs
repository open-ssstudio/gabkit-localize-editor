use lokate_core::{
    atomic_write,
    build_reference_report, create_format_row as core_create_format_row,
    create_translator_row as core_create_translator_row, delete_row as core_delete_row,
    duplicate_row as core_duplicate_row, export_package as core_export_package,
    generate_workspace as core_generate_workspace, import_package as core_import_package,
    import_preview as core_import_preview, key_reference_report, preview_row as core_preview_row,
    resolve_value as core_resolve_value, update_format_row as core_update_format_row,
    update_translator_row as core_update_translator_row,
    validate_workspace as core_validate_workspace, DiagnosticReport, ExportResult, GenerateResult,
    ImportResult, KeyReferenceReport, PreviewResult, ReferenceReport, RowDetail, RowSummary,
    StyleEntry, TableSummary, Workspace,
};
use lokate_db::{LokateDb, RowWorkflow};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Serialize)]
struct OpenWorkspaceResult {
    path: String,
    languages: Vec<String>,
    source_language: String,
    tables: Vec<TableSummary>,
    styles: BTreeMap<String, BTreeMap<String, StyleEntry>>,
    validation: DiagnosticReport,
}

#[derive(Debug, Serialize)]
struct CompletionItem {
    kind: String,
    label: String,
    value: String,
    preview: String,
}

#[derive(Debug, Serialize)]
struct SpriteEntry {
    name: String,
    image_path: String,
    sheet_path: String,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    sheet_width: u32,
    sheet_height: u32,
}

#[derive(Debug, Serialize)]
struct JsonFileEntry {
    key: String,
    path: String,
    value: Value,
}

#[tauri::command]
fn open_workspace(path: String) -> Result<OpenWorkspaceResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    ws.init_metadata_dirs().map_err(|err| err.to_string())?;
    LokateDb::open(&path).map_err(|err| err.to_string())?;
    let validation = core_validate_workspace(&ws);
    Ok(OpenWorkspaceResult {
        path,
        languages: ws.languages.clone(),
        source_language: ws.source_language.clone(),
        tables: ws.list_tables(),
        styles: ws.styles.clone(),
        validation,
    })
}

#[tauri::command]
fn validate_workspace(path: String) -> Result<DiagnosticReport, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    Ok(core_validate_workspace(&ws))
}

#[tauri::command]
fn list_rows(
    path: String,
    table: String,
    target_language: Option<String>,
) -> Result<Vec<RowSummary>, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    ws.list_rows(&table, target_language.as_deref())
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn get_row(path: String, table: String, key: String) -> Result<RowDetail, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    ws.get_row(&table, &key).map_err(|err| err.to_string())
}

#[tauri::command]
fn preview_row(
    path: String,
    table: String,
    key: String,
    language: String,
    draft: Option<String>,
) -> Result<PreviewResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_preview_row(&ws, &table, &key, &language, draft.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
fn resolve_preview(
    path: String,
    table: String,
    language: String,
    value: String,
) -> Result<String, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    Ok(core_resolve_value(&ws, &table, &value, &language))
}

#[tauri::command]
fn analyze_refs(path: String) -> Result<ReferenceReport, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    Ok(build_reference_report(&ws))
}

#[tauri::command]
fn key_refs(path: String, table: String, key: String) -> Result<KeyReferenceReport, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    Ok(key_reference_report(&ws, &table, &key))
}

#[tauri::command]
fn json_files(path: String) -> Result<Vec<JsonFileEntry>, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let mut files = Vec::new();
    for reference in &ws.refs {
        let value = ws
            .json_sources
            .get(&reference.key)
            .cloned()
            .unwrap_or(Value::Null);
        files.push(JsonFileEntry {
            key: reference.key.clone(),
            path: reference.path.clone(),
            value,
        });
    }
    Ok(files)
}

#[tauri::command]
fn save_json_file(path: String, key: String, value: Value) -> Result<String, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let reference = ws
        .refs
        .iter()
        .find(|reference| reference.key == key)
        .ok_or_else(|| format!("json reference {key} not found"))?;
    let full_path = PathBuf::from(&path).join(&reference.path);
    let backup = backup_plain_file(&PathBuf::from(&path), &full_path)?;
    let bytes = serde_json::to_vec_pretty(&value).map_err(|err| err.to_string())?;
    atomic_write(&full_path, &bytes).map_err(|err| err.to_string())?;
    Ok(backup)
}

#[tauri::command]
fn save_styles(
    path: String,
    styles: BTreeMap<String, BTreeMap<String, StyleEntry>>,
) -> Result<String, String> {
    let full_path = PathBuf::from(&path).join("style.json");
    let backup = backup_plain_file(&PathBuf::from(&path), &full_path)?;
    let bytes = serde_json::to_vec_pretty(&styles).map_err(|err| err.to_string())?;
    atomic_write(&full_path, &bytes).map_err(|err| err.to_string())?;
    Ok(backup)
}

#[tauri::command]
fn completion_items(path: String, query: Option<String>) -> Result<Vec<CompletionItem>, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let query = query.unwrap_or_default().to_lowercase();
    let mut items = Vec::new();

    for table in ws.tables.values() {
        for key in &table.order {
            let value = format!("[{}#{}]", table.key, key);
            if query.is_empty() || value.to_lowercase().contains(&query) {
                items.push(CompletionItem {
                    kind: "reference".to_string(),
                    label: format!("{}#{}", table.key, key),
                    value,
                    preview: table
                        .entries
                        .get(key)
                        .and_then(|entry| {
                            entry
                                .values
                                .get(&ws.source_language)
                                .cloned()
                                .or_else(|| entry.format.clone())
                                .or_else(|| {
                                    entry
                                        .values
                                        .values()
                                        .find(|value| !value.is_empty())
                                        .cloned()
                                })
                        })
                        .unwrap_or_default(),
                });
            }
        }
    }

    for (file, json) in &ws.json_sources {
        flatten_json_paths(file, json, Vec::new(), &query, &mut items);
    }

    items.sort_by(|a, b| a.label.cmp(&b.label));
    Ok(items)
}

#[tauri::command]
fn sprite_catalog(path: String) -> Result<Vec<SpriteEntry>, String> {
    let root = PathBuf::from(path);
    let sprites_dir = root.join("sprites");
    let mut sprites = Vec::new();
    if !sprites_dir.exists() {
        return Ok(sprites);
    }
    let entries = std::fs::read_dir(&sprites_dir).map_err(|err| err.to_string())?;
    for entry in entries {
        let sheet_path = entry.map_err(|err| err.to_string())?.path();
        if sheet_path.extension().and_then(|ext| ext.to_str()) != Some("tpsheet") {
            continue;
        }
        parse_tpsheet(&root, &sheet_path, &mut sprites)?;
    }
    sprites.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(sprites)
}

#[tauri::command]
fn generate_workspace(path: String) -> Result<GenerateResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_generate_workspace(&ws).map_err(|err| err.to_string())
}

#[tauri::command]
fn update_translator_cell(
    path: String,
    table: String,
    key: String,
    new_key: String,
    id: String,
    language: String,
    value: String,
) -> Result<String, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_update_translator_row(&mut ws, &table, &key, &new_key, &id, &language, &value)
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn update_format_row(
    path: String,
    table: String,
    key: String,
    new_key: String,
    value: String,
) -> Result<String, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_update_format_row(&mut ws, &table, &key, &new_key, &value).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_translator_row(
    path: String,
    table: String,
    key: String,
    id: String,
    language: String,
    value: String,
) -> Result<String, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_create_translator_row(&mut ws, &table, &key, &id, &language, &value)
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn create_format_row(
    path: String,
    table: String,
    key: String,
    value: String,
) -> Result<String, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_create_format_row(&mut ws, &table, &key, &value).map_err(|err| err.to_string())
}

#[tauri::command]
fn delete_row(path: String, table: String, key: String) -> Result<String, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_delete_row(&mut ws, &table, &key).map_err(|err| err.to_string())
}

#[tauri::command]
fn duplicate_row(
    path: String,
    table: String,
    key: String,
    new_key: String,
) -> Result<String, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_duplicate_row(&mut ws, &table, &key, &new_key).map_err(|err| err.to_string())
}

#[tauri::command]
fn open_source_in_explorer(path: String, file_path: String) -> Result<(), String> {
    let full_path = PathBuf::from(path).join(file_path);
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg("/select,")
            .arg(&full_path)
            .spawn()
            .map_err(|err| err.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(&full_path)
            .spawn()
            .map_err(|err| err.to_string())?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let target = full_path.parent().unwrap_or_else(|| Path::new("."));
        Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|err| err.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn export_translator_package(
    path: String,
    table: String,
    language: String,
    out_dir: String,
) -> Result<ExportResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_export_package(&ws, &table, &language, out_dir).map_err(|err| err.to_string())
}

#[tauri::command]
fn import_translator_package(path: String, package_dir: String) -> Result<ImportResult, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_import_package(&mut ws, package_dir).map_err(|err| err.to_string())
}

#[derive(Debug, Serialize, Deserialize)]
struct MergePackagesResult {
    imported: Vec<ImportResult>,
    skipped: Vec<String>,
}

#[tauri::command]
fn merge_translator_packages(
    path: String,
    packages_dir: String,
) -> Result<MergePackagesResult, String> {
    let package_dirs =
        discover_package_dirs(Path::new(&packages_dir)).map_err(|err| err.to_string())?;
    let mut imported = Vec::new();
    let mut skipped = Vec::new();
    for package_dir in package_dirs {
        let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
        match core_import_preview(&ws, &package_dir) {
            Ok(preview)
                if preview.stale_sources.is_empty()
                    && preview.target_conflicts.is_empty()
                    && preview.unknown_keys.is_empty() =>
            {
                match core_import_package(&mut ws, &package_dir) {
                    Ok(result) => imported.push(result),
                    Err(err) => skipped.push(format!("{}: {err}", package_dir.display())),
                }
            }
            Ok(preview) => skipped.push(format!(
                "{}: {} stale, {} conflicts, {} unknown",
                package_dir.display(),
                preview.stale_sources.len(),
                preview.target_conflicts.len(),
                preview.unknown_keys.len()
            )),
            Err(err) => skipped.push(format!("{}: {err}", package_dir.display())),
        }
    }
    Ok(MergePackagesResult { imported, skipped })
}

#[tauri::command]
fn get_workflow(
    path: String,
    table: String,
    key: String,
    language: String,
) -> Result<RowWorkflow, String> {
    let db = LokateDb::open(path).map_err(|err| err.to_string())?;
    db.get_row_workflow(&table, &key, &language)
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn set_workflow(path: String, workflow: RowWorkflow) -> Result<(), String> {
    let db = LokateDb::open(path).map_err(|err| err.to_string())?;
    db.set_row_workflow(&workflow)
        .map_err(|err| err.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            open_workspace,
            validate_workspace,
            list_rows,
            get_row,
            preview_row,
            resolve_preview,
            analyze_refs,
            key_refs,
            json_files,
            save_json_file,
            save_styles,
            completion_items,
            sprite_catalog,
            generate_workspace,
            update_translator_cell,
            update_format_row,
            create_translator_row,
            create_format_row,
            delete_row,
            duplicate_row,
            open_source_in_explorer,
            export_translator_package,
            import_translator_package,
            merge_translator_packages,
            get_workflow,
            set_workflow
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lokate");
}

fn discover_package_dirs(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    if root.join("manifest.json").exists() {
        dirs.push(root.to_path_buf());
        return Ok(dirs);
    }
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() && path.join("manifest.json").exists() {
            dirs.push(path);
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn flatten_json_paths(
    file: &str,
    value: &Value,
    path: Vec<String>,
    query: &str,
    items: &mut Vec<CompletionItem>,
) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if key == "$namespace" {
                    continue;
                }
                let mut next = path.clone();
                next.push(key.clone());
                flatten_json_paths(file, child, next, query, items);
            }
        }
        Value::Array(values) => {
            for (index, child) in values.iter().enumerate() {
                let mut next = path.clone();
                next.push(index.to_string());
                flatten_json_paths(file, child, next, query, items);
            }
        }
        _ => {
            if path.is_empty() {
                return;
            }
            let token = format!("[json.{}.{}]", file, path.join("."));
            if query.is_empty() || token.to_lowercase().contains(query) {
                items.push(CompletionItem {
                    kind: "json".to_string(),
                    label: format!("{}.{}", file, path.join(".")),
                    value: token,
                    preview: json_preview_value(value),
                });
            }
        }
    }
}

fn json_preview_value(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => value.clone(),
        _ => value.to_string(),
    }
}

fn backup_plain_file(root: &Path, path: &Path) -> Result<String, String> {
    let dir = root.join(".lokate").join("snapshots");
    std::fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("json");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|err| err.to_string())?
        .as_secs();
    let backup = dir.join(format!("{stamp}-{name}.bak"));
    if path.exists() {
        std::fs::copy(path, &backup).map_err(|err| err.to_string())?;
    }
    Ok(backup.display().to_string())
}

fn parse_tpsheet(
    root: &Path,
    sheet_path: &Path,
    sprites: &mut Vec<SpriteEntry>,
) -> Result<(), String> {
    let text = std::fs::read_to_string(sheet_path).map_err(|err| err.to_string())?;
    let mut texture = None::<String>;
    let mut sheet_width = 0u32;
    let mut sheet_height = 0u32;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(value) = line.strip_prefix(":texture=") {
            texture = Some(value.trim().to_string());
            continue;
        }
        if let Some(value) = line.strip_prefix(":size=") {
            let mut parts = value.split('x');
            sheet_width = parts.next().and_then(|item| item.parse().ok()).unwrap_or(0);
            sheet_height = parts.next().and_then(|item| item.parse().ok()).unwrap_or(0);
            continue;
        }
        if line.starts_with(':') {
            continue;
        }
        let Some(texture) = texture.as_deref() else {
            continue;
        };
        let fields = line.split(';').map(str::trim).collect::<Vec<_>>();
        if fields.len() < 5 {
            continue;
        }
        let Some(parent) = sheet_path.parent() else {
            continue;
        };
        let image_path = parent.join(texture);
        let image_path = image_path
            .strip_prefix(root)
            .unwrap_or(&image_path)
            .to_string_lossy()
            .replace('\\', "/");
        let sheet_path = sheet_path
            .strip_prefix(root)
            .unwrap_or(sheet_path)
            .to_string_lossy()
            .replace('\\', "/");
        sprites.push(SpriteEntry {
            name: fields[0].to_string(),
            image_path,
            sheet_path,
            x: fields[1].parse().unwrap_or(0),
            y: fields[2].parse().unwrap_or(0),
            width: fields[3].parse().unwrap_or(0),
            height: fields[4].parse().unwrap_or(0),
            sheet_width,
            sheet_height,
        });
    }
    Ok(())
}
