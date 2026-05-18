use lokate_core::{
    build_reference_report, export_package as core_export_package,
    generate_workspace as core_generate_workspace, import_package as core_import_package,
    import_preview as core_import_preview, key_reference_report, preview_row as core_preview_row,
    update_format_row as core_update_format_row,
    update_translator_row as core_update_translator_row,
    validate_workspace as core_validate_workspace, DiagnosticReport, ExportResult, GenerateResult,
    ImportResult, KeyReferenceReport, PreviewResult, ReferenceReport, RowDetail, RowSummary,
    TableSummary, Workspace,
};
use lokate_db::{LokateDb, RowWorkflow};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize)]
struct OpenWorkspaceResult {
    path: String,
    languages: Vec<String>,
    source_language: String,
    tables: Vec<TableSummary>,
    validation: DiagnosticReport,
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
            analyze_refs,
            key_refs,
            generate_workspace,
            update_translator_cell,
            update_format_row,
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
