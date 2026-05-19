use lokate_core::{
    accept_ai_draft as core_accept_ai_draft, ai_prompt_text, atomic_write,
    build_ai_context as core_build_ai_context, build_reference_report,
    create_format_row as core_create_format_row, create_release as core_create_release,
    create_translator_row as core_create_translator_row, delete_row as core_delete_row,
    duplicate_row as core_duplicate_row, export_package as core_export_package,
    generate_workspace as core_generate_workspace, import_package as core_import_package,
    import_preview as core_import_preview, init_history as core_init_history,
    key_history as core_key_history, key_reference_report, list_ai_drafts as core_list_ai_drafts,
    list_releases as core_list_releases, load_glossary as core_load_glossary,
    preview_row as core_preview_row, reject_ai_draft as core_reject_ai_draft,
    release_diff as core_release_diff, resolve_value as core_resolve_value,
    save_glossary as core_save_glossary, stale_report as core_stale_report,
    store_ai_draft as core_store_ai_draft, update_format_row as core_update_format_row,
    update_translator_row as core_update_translator_row,
    validate_workspace as core_validate_workspace, AiAcceptResult, AiContextPacket, AiDraft,
    AiDraftList, AiTokenUsage, DiagnosticReport, ExportResult, GenerateResult, Glossary,
    GlossaryTerm, HistoryInitResult, ImportResult, KeyHistory, KeyReferenceReport, PreviewResult,
    ReferenceReport, ReleaseCreateResult, ReleaseDiff, ReleaseListItem, RowDetail, RowSummary,
    StaleReport, StyleEntry, TableSummary, Workspace,
};
use lokate_db::{LokateDb, RowWorkflow};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

const AI_BATCH_CHUNK_SIZE: usize = 40;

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

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppSettings {
    #[serde(default)]
    openai_api_key: String,
    #[serde(default = "default_openai_model")]
    openai_model: String,
    #[serde(default = "default_openai_base_url")]
    openai_base_url: String,
}

#[derive(Debug, Serialize)]
struct AiGlossaryCommandResult {
    glossary: Glossary,
    token_usage: Option<AiTokenUsage>,
}

#[derive(Debug, Serialize)]
struct AiTextCommandResult {
    text: String,
    token_usage: Option<AiTokenUsage>,
}

#[derive(Debug, Serialize)]
struct AiDraftBatchCommandResult {
    drafts: Vec<AiDraft>,
    token_usages: Vec<AiTokenUsage>,
}

#[derive(Debug, Clone, Deserialize)]
struct AiSuggestBatchCell {
    table: String,
    key: String,
    language: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            openai_api_key: String::new(),
            openai_model: default_openai_model(),
            openai_base_url: default_openai_base_url(),
        }
    }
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
fn generate_workspace(path: String, ignore_errors: Option<bool>) -> Result<GenerateResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_generate_workspace(&ws, ignore_errors.unwrap_or(false)).map_err(|err| err.to_string())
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

#[tauri::command]
fn history_init(path: String) -> Result<HistoryInitResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_init_history(&ws).map_err(|err| err.to_string())
}

#[tauri::command]
fn key_history(path: String, table: String, key: String) -> Result<KeyHistory, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_key_history(&ws, &table, &key).map_err(|err| err.to_string())
}

#[tauri::command]
fn list_releases(path: String) -> Result<Vec<ReleaseListItem>, String> {
    core_list_releases(Path::new(&path)).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_release(
    path: String,
    version: String,
    note: Option<String>,
) -> Result<ReleaseCreateResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_create_release(&ws, &version, note.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
fn release_diff(path: String, version: String) -> Result<ReleaseDiff, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_release_diff(&ws, &version).map_err(|err| err.to_string())
}

#[tauri::command]
fn stale_report(path: String) -> Result<StaleReport, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_stale_report(&ws).map_err(|err| err.to_string())
}

#[tauri::command]
fn ai_context(
    path: String,
    table: String,
    key: String,
    language: String,
) -> Result<AiContextPacket, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_build_ai_context(&ws, &table, &key, &language).map_err(|err| err.to_string())
}

#[tauri::command]
fn ai_context_prompt(
    path: String,
    table: String,
    key: String,
    language: String,
) -> Result<String, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let context =
        core_build_ai_context(&ws, &table, &key, &language).map_err(|err| err.to_string())?;
    Ok(ai_prompt_text(&context))
}

#[tauri::command]
fn ai_suggest(
    path: String,
    table: String,
    key: String,
    language: String,
    model: Option<String>,
) -> Result<AiDraft, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let context =
        core_build_ai_context(&ws, &table, &key, &language).map_err(|err| err.to_string())?;
    if context.source_text.trim().is_empty() {
        return Err(format!(
            "Cannot request AI for {}#{} because the source text for {} is empty.",
            context.table, context.key, context.source_language
        ));
    }
    let config = openai_config_for_workspace(&path, model).map_err(|err| err.to_string())?;
    let response =
        lokate_ai::suggest_with_openai(config, &context).map_err(|err| err.to_string())?;
    core_store_ai_draft(
        &ws,
        context,
        response.suggestion,
        "openai",
        &response.model,
        response.token_usage,
    )
    .map_err(|err| err.to_string())
}

#[tauri::command]
fn ai_suggest_batch(
    path: String,
    cells: Vec<AiSuggestBatchCell>,
    model: Option<String>,
) -> Result<AiDraftBatchCommandResult, String> {
    if cells.is_empty() {
        return Ok(AiDraftBatchCommandResult {
            drafts: Vec::new(),
            token_usages: Vec::new(),
        });
    }
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let mut next_request_key = 0usize;
    let contexts = cells
        .iter()
        .map(|cell| {
            let context = core_build_ai_context(&ws, &cell.table, &cell.key, &cell.language)
                .map_err(|err| err.to_string())?;
            if context.source_text.trim().is_empty() {
                return Err(format!(
                    "Cannot request AI for {}#{} -> {} because the source text for {} is empty.",
                    context.table, context.key, context.target_language, context.source_language
                ));
            }
            let request_key = next_request_key.to_string();
            next_request_key += 1;
            Ok((request_key.clone(), context))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let config = openai_config_for_workspace(&path, model).map_err(|err| err.to_string())?;
    let mut suggestions = Vec::new();
    let mut token_usages = Vec::new();
    let mut response_model = config.model.clone();
    for chunk in contexts.chunks(AI_BATCH_CHUNK_SIZE) {
        let response = lokate_ai::suggest_batch_with_openai(config.clone(), chunk)
            .map_err(|err| err.to_string())?;
        if response.suggestions.len() != chunk.len() {
            return Err(format!(
                "AI returned {} draft(s), expected {}",
                response.suggestions.len(),
                chunk.len()
            ));
        }
        response_model = response.model;
        let token_usage = response.token_usage;
        if let Some(usage) = token_usage.clone() {
            token_usages.push(usage);
        }
        suggestions.extend(
            response
                .suggestions
                .into_iter()
                .map(|suggestion| (suggestion, token_usage.clone())),
        );
    }
    let context_by_id = contexts
        .into_iter()
        .map(|(request_key, context)| {
            (
                format!("{}#{}", request_key, context.target_language),
                context,
            )
        })
        .collect::<BTreeMap<String, AiContextPacket>>();
    if suggestions.len() != context_by_id.len() {
        return Err(format!(
            "AI returned {} draft(s), expected {}",
            suggestions.len(),
            context_by_id.len()
        ));
    }
    let mut drafts = Vec::new();
    for (suggestion, token_usage) in suggestions {
        let context = context_by_id
            .get(&format!(
                "{}#{}",
                suggestion.request_key, suggestion.target_language
            ))
            .cloned()
            .ok_or_else(|| {
                format!(
                    "AI returned unknown request_key/language {} / {}",
                    suggestion.request_key, suggestion.target_language
                )
            })?;
        let draft = core_store_ai_draft(
            &ws,
            context,
            suggestion.suggestion,
            "openai",
            &response_model,
            token_usage,
        )
        .map_err(|err| err.to_string())?;
        drafts.push(draft);
    }
    Ok(AiDraftBatchCommandResult {
        drafts,
        token_usages,
    })
}

#[tauri::command]
fn ai_accept(path: String, draft_id: String) -> Result<AiAcceptResult, String> {
    let mut ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_accept_ai_draft(&mut ws, &draft_id).map_err(|err| err.to_string())
}

#[tauri::command]
fn ai_reject(path: String, draft_id: String, note: Option<String>) -> Result<AiDraft, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_reject_ai_draft(&ws, &draft_id, note.as_deref()).map_err(|err| err.to_string())
}

#[tauri::command]
fn ai_drafts(path: String) -> Result<AiDraftList, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_list_ai_drafts(&ws).map_err(|err| err.to_string())
}

#[tauri::command]
fn get_glossary(path: String) -> Result<Glossary, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_load_glossary(&ws).map_err(|err| err.to_string())
}

#[tauri::command]
fn save_glossary(path: String, glossary: Glossary) -> Result<(), String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    core_save_glossary(&ws, &glossary).map_err(|err| err.to_string())
}

#[tauri::command]
fn get_game_context(path: String) -> Result<String, String> {
    let root = PathBuf::from(path);
    let context_path = root.join(".lokate").join("ai").join("game_context.md");
    if !context_path.exists() {
        std::fs::create_dir_all(root.join(".lokate").join("ai")).map_err(|err| err.to_string())?;
        atomic_write(
            &context_path,
            b"# Game Context\n\nDescribe the game, tone, setting, UI voice, and translation rules here.\n",
        )
        .map_err(|err| err.to_string())?;
    }
    std::fs::read_to_string(context_path).map_err(|err| err.to_string())
}

#[tauri::command]
fn save_game_context(path: String, text: String) -> Result<(), String> {
    let root = PathBuf::from(path);
    std::fs::create_dir_all(root.join(".lokate").join("ai")).map_err(|err| err.to_string())?;
    let context_path = root.join(".lokate").join("ai").join("game_context.md");
    atomic_write(&context_path, text.as_bytes()).map_err(|err| err.to_string())
}

#[tauri::command]
fn ai_generate_glossary(
    path: String,
    glossary: Glossary,
    model: Option<String>,
) -> Result<AiGlossaryCommandResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let input = ai_knowledge_input(&ws, glossary);
    let config = openai_config_for_workspace(&path, model).map_err(|err| err.to_string())?;
    let response =
        lokate_ai::generate_glossary_with_openai(config, &input).map_err(|err| err.to_string())?;
    Ok(AiGlossaryCommandResult {
        glossary: merge_glossary_fill(input.existing_glossary, response.glossary),
        token_usage: response.token_usage,
    })
}

#[tauri::command]
fn ai_translate_glossary(
    path: String,
    glossary: Glossary,
    model: Option<String>,
) -> Result<AiGlossaryCommandResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let input = ai_knowledge_input(&ws, glossary);
    let config = openai_config_for_workspace(&path, model).map_err(|err| err.to_string())?;
    let response =
        lokate_ai::translate_glossary_with_openai(config, &input).map_err(|err| err.to_string())?;
    Ok(AiGlossaryCommandResult {
        glossary: merge_glossary_overlay(input.existing_glossary, response.glossary),
        token_usage: response.token_usage,
    })
}

#[tauri::command]
fn ai_generate_game_context(
    path: String,
    glossary: Glossary,
    current_context: String,
    model: Option<String>,
) -> Result<AiTextCommandResult, String> {
    let ws = Workspace::load(&path).map_err(|err| err.to_string())?;
    let mut input = ai_knowledge_input(&ws, glossary);
    input.existing_game_context = current_context;
    let config = openai_config_for_workspace(&path, model).map_err(|err| err.to_string())?;
    let response = lokate_ai::generate_game_context_with_openai(config, &input)
        .map_err(|err| err.to_string())?;
    Ok(AiTextCommandResult {
        text: response.text,
        token_usage: response.token_usage,
    })
}

#[tauri::command]
fn get_app_settings(path: String) -> Result<AppSettings, String> {
    read_app_settings(Path::new(&path)).map_err(|err| err.to_string())
}

#[tauri::command]
fn save_app_settings(path: String, settings: AppSettings) -> Result<(), String> {
    let root = PathBuf::from(path);
    std::fs::create_dir_all(root.join(".lokate").join("ai")).map_err(|err| err.to_string())?;
    let normalized = AppSettings {
        openai_model: if settings.openai_model.trim().is_empty() {
            default_openai_model()
        } else {
            settings.openai_model.trim().to_string()
        },
        openai_base_url: if settings.openai_base_url.trim().is_empty() {
            default_openai_base_url()
        } else {
            settings
                .openai_base_url
                .trim()
                .trim_end_matches('/')
                .to_string()
        },
        openai_api_key: settings.openai_api_key.trim().to_string(),
    };
    let bytes = serde_json::to_vec_pretty(&normalized).map_err(|err| err.to_string())?;
    atomic_write(&app_settings_path(&root), &bytes).map_err(|err| err.to_string())
}

fn ai_knowledge_input(workspace: &Workspace, glossary: Glossary) -> lokate_ai::AiKnowledgeInput {
    let context_path = workspace
        .root
        .join(".lokate")
        .join("ai")
        .join("game_context.md");
    let existing_game_context = std::fs::read_to_string(context_path).unwrap_or_default();
    lokate_ai::AiKnowledgeInput {
        source_language: workspace.source_language.clone(),
        target_languages: workspace
            .languages
            .iter()
            .filter(|language| *language != &workspace.source_language)
            .cloned()
            .collect(),
        existing_game_context,
        existing_glossary: glossary,
        samples: source_samples(workspace, 220),
    }
}

fn source_samples(workspace: &Workspace, limit: usize) -> Vec<lokate_ai::AiSourceSample> {
    let mut samples = Vec::new();
    let mut seen_text = BTreeSet::new();
    for table in workspace
        .tables
        .values()
        .filter(|table| table.is_translator && !table.is_resource)
    {
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let Some(source) = entry.values.get(&workspace.source_language) else {
                continue;
            };
            let source = source.trim();
            if source.is_empty() {
                continue;
            }
            if !seen_text.insert(source.to_lowercase()) {
                continue;
            }
            samples.push(lokate_ai::AiSourceSample {
                table: table.key.clone(),
                key: entry.key.clone(),
                source_text: truncate_chars(source, 180),
            });
            if samples.len() >= limit {
                return samples;
            }
        }
    }
    samples
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_string();
    }
    value.chars().take(max_chars).collect::<String>() + "..."
}

fn merge_glossary_fill(existing: Glossary, generated: Glossary) -> Glossary {
    let mut terms = existing.terms;
    for generated_term in generated.terms {
        if generated_term.source.trim().is_empty() {
            continue;
        }
        if let Some(existing_term) = terms
            .iter_mut()
            .find(|term| term.source.eq_ignore_ascii_case(&generated_term.source))
        {
            fill_glossary_term(existing_term, generated_term);
        } else {
            terms.push(generated_term);
        }
    }
    Glossary { terms }
}

fn merge_glossary_overlay(existing: Glossary, generated: Glossary) -> Glossary {
    let mut terms = existing.terms;
    for generated_term in generated.terms {
        if generated_term.source.trim().is_empty() {
            continue;
        }
        if let Some(existing_term) = terms
            .iter_mut()
            .find(|term| term.source.eq_ignore_ascii_case(&generated_term.source))
        {
            overlay_glossary_term(existing_term, generated_term);
        } else {
            terms.push(generated_term);
        }
    }
    Glossary { terms }
}

fn fill_glossary_term(target: &mut GlossaryTerm, source: GlossaryTerm) {
    if target.meaning.trim().is_empty() {
        target.meaning = source.meaning;
    }
    if target.notes.trim().is_empty() {
        target.notes = source.notes;
    }
    for (language, value) in source.translations {
        if value.trim().is_empty() {
            continue;
        }
        target.translations.entry(language).or_insert(value);
    }
}

fn overlay_glossary_term(target: &mut GlossaryTerm, source: GlossaryTerm) {
    if !source.meaning.trim().is_empty() {
        target.meaning = source.meaning;
    }
    if !source.notes.trim().is_empty() {
        target.notes = source.notes;
    }
    target.locked = source.locked;
    for (language, value) in source.translations {
        if !value.trim().is_empty() {
            target.translations.insert(language, value);
        }
    }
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
            set_workflow,
            history_init,
            key_history,
            list_releases,
            create_release,
            release_diff,
            stale_report,
            ai_context,
            ai_context_prompt,
            ai_suggest,
            ai_suggest_batch,
            ai_accept,
            ai_reject,
            ai_drafts,
            get_glossary,
            save_glossary,
            get_game_context,
            save_game_context,
            ai_generate_glossary,
            ai_translate_glossary,
            ai_generate_game_context,
            get_app_settings,
            save_app_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lokate");
}

fn read_app_settings(root: &Path) -> std::io::Result<AppSettings> {
    let path = app_settings_path(root);
    if !path.exists() {
        return Ok(AppSettings::default());
    }
    let data = std::fs::read(path)?;
    let settings = serde_json::from_slice(&data).unwrap_or_default();
    Ok(settings)
}

fn openai_config_for_workspace(
    path: &str,
    model_override: Option<String>,
) -> Result<lokate_ai::OpenAiConfig, lokate_ai::AiError> {
    let settings = read_app_settings(Path::new(path))
        .map_err(|err| lokate_ai::AiError::Message(err.to_string()))?;
    let api_key = if settings.openai_api_key.trim().is_empty() {
        std::env::var("OPENAI_API_KEY").map_err(|_| lokate_ai::AiError::MissingApiKey)?
    } else {
        settings.openai_api_key
    };
    Ok(lokate_ai::OpenAiConfig {
        api_key,
        model: model_override
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(settings.openai_model),
        base_url: settings.openai_base_url,
    })
}

fn app_settings_path(root: &Path) -> PathBuf {
    root.join(".lokate").join("ai").join("local_settings.json")
}

fn default_openai_model() -> String {
    "gpt-5.4-mini".to_string()
}

fn default_openai_base_url() -> String {
    "https://api.openai.com/v1".to_string()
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
