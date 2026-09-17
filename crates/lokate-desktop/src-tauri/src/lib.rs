use lokate_app::*;
use lokate_core::{
    AiAcceptResult, AiContextPacket, AiDraft, AiDraftList, ChangesReconcileCell,
    ChangesReconcileResult, ChangesRowValueRequest, ChangesRowValues, CreateTableRequest,
    DiagnosticReport, ExportResult, GenerateResult, Glossary, HistoryInitResult, ImportResult,
    KeyHistory, KeyReferenceReport, PreviewResult, ReferenceReport, ReleaseCreateResult,
    ReleaseDiff, ReleaseListItem, RowDetail, RowSummary, SpriteEntry, StaleReport, StyleEntry,
};
use lokate_db::RowWorkflow;
use serde_json::Value;
use std::collections::BTreeMap;
use tauri::State;

macro_rules! delegate {
    (fn $name:ident($($arg:ident : $ty:ty),* $(,)?) -> $return:ty; $($call:expr),* $(,)?) => {
        #[tauri::command]
        fn $name($($arg: $ty),*) -> $return {
            lokate_app::$name($($call),*)
        }
    };
}

delegate! { fn create_starter_workspace(parent: String, name: String) -> Result<CreateStarterWorkspaceResult, String>; parent, name }
delegate! { fn create_table(state: State<'_, WorkspaceSessionStore>, path: String, table: CreateTableRequest) -> Result<CreateTableCommandResult, String>; &state, path, table }
delegate! { fn create_workspace_gitignore(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<String, String>; &state, path }
delegate! { fn open_workspace(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<OpenWorkspaceResult, String>; &state, path }
delegate! { fn refresh_workspace(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<OpenWorkspaceResult, String>; &state, path }
delegate! { fn refresh_table(state: State<'_, WorkspaceSessionStore>, path: String, table: String, target_language: Option<String>) -> Result<Vec<RowSummary>, String>; &state, path, table, target_language }
delegate! { fn validate_workspace(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<DiagnosticReport, String>; &state, path }
delegate! { fn list_rows(state: State<'_, WorkspaceSessionStore>, path: String, table: String, target_language: Option<String>) -> Result<Vec<RowSummary>, String>; &state, path, table, target_language }
delegate! { fn get_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String) -> Result<RowDetail, String>; &state, path, table, key }
delegate! { fn get_rows(state: State<'_, WorkspaceSessionStore>, path: String, items: Vec<RowLookup>) -> Result<Vec<RowLookupResult>, String>; &state, path, items }
delegate! { fn inspect_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, language: String, workflow_language: String, preview_table: Option<String>, draft: Option<String>) -> Result<InspectRowResult, String>; &state, path, table, key, language, workflow_language, preview_table, draft }
delegate! { fn preview_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, language: String, draft: Option<String>) -> Result<PreviewResult, String>; &state, path, table, key, language, draft }
delegate! { fn resolve_preview(state: State<'_, WorkspaceSessionStore>, path: String, table: String, language: String, value: String) -> Result<String, String>; &state, path, table, language, value }
delegate! { fn analyze_refs(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<ReferenceReport, String>; &state, path }
delegate! { fn key_refs(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String) -> Result<KeyReferenceReport, String>; &state, path, table, key }
delegate! { fn json_files(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<Vec<JsonFileEntry>, String>; &state, path }
delegate! { fn save_json_file(state: State<'_, WorkspaceSessionStore>, path: String, key: String, value: Value) -> Result<String, String>; &state, path, key, value }
delegate! { fn save_styles(state: State<'_, WorkspaceSessionStore>, path: String, styles: BTreeMap<String, StyleEntry>) -> Result<String, String>; &state, path, styles }
delegate! { fn completion_items(state: State<'_, WorkspaceSessionStore>, path: String, query: Option<String>, limit: Option<usize>) -> Result<Vec<CompletionItem>, String>; &state, path, query, limit }
delegate! { fn sprite_catalog(path: String) -> Result<Vec<SpriteEntry>, String>; path }
delegate! { fn reference_aliases(path: String) -> Result<Vec<ReferenceAlias>, String>; path }
delegate! { fn save_reference_aliases(state: State<'_, WorkspaceSessionStore>, path: String, aliases: Vec<ReferenceAlias>) -> Result<String, String>; &state, path, aliases }
delegate! { fn undo_status(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<UndoStatus, String>; &state, path }
delegate! { fn undo_history(state: State<'_, WorkspaceSessionStore>, path: String, limit: Option<usize>) -> Result<UndoHistoryResult, String>; &state, path, limit }
delegate! { fn undo_begin_group(state: State<'_, WorkspaceSessionStore>, path: String, label: String, origin: Option<String>) -> Result<UndoStatus, String>; &state, path, label, origin }
delegate! { fn undo_end_group(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<UndoStatus, String>; &state, path }
delegate! { fn undo_cancel_group(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<UndoStatus, String>; &state, path }
delegate! { fn undo_last(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<UndoCommandResult, String>; &state, path }
delegate! { fn redo_last(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<UndoCommandResult, String>; &state, path }
delegate! { fn generate_workspace(state: State<'_, WorkspaceSessionStore>, path: String, ignore_errors: Option<bool>) -> Result<GenerateResult, String>; &state, path, ignore_errors }
delegate! { fn update_translator_cell(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, new_key: String, id: String, language: String, value: String) -> Result<String, String>; &state, path, table, key, new_key, id, language, value }
delegate! { fn set_dynamic_keys(state: State<'_, WorkspaceSessionStore>, path: String, table: String, keys: Vec<String>, is_dynamic: bool) -> Result<usize, String>; &state, path, table, keys, is_dynamic }
delegate! { fn set_link_keys(state: State<'_, WorkspaceSessionStore>, path: String, table: String, keys: Vec<String>, is_link: bool) -> Result<usize, String>; &state, path, table, keys, is_link }
delegate! { fn update_format_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, new_key: String, value: String) -> Result<String, String>; &state, path, table, key, new_key, value }
delegate! { fn create_translator_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, id: String, language: String, value: String) -> Result<String, String>; &state, path, table, key, id, language, value }
delegate! { fn create_format_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, value: String) -> Result<String, String>; &state, path, table, key, value }
delegate! { fn delete_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String) -> Result<String, String>; &state, path, table, key }
delegate! { fn duplicate_row(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, new_key: String) -> Result<String, String>; &state, path, table, key, new_key }
delegate! { fn open_source_in_explorer(path: String, file_path: String) -> Result<(), String>; path, file_path }
#[tauri::command]
fn start_external_csv_edit(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
) -> Result<ExternalCsvEditSession, String> {
    lokate_app::start_external_csv_edit(&state, path, table, |full_path| {
        tauri_plugin_opener::open_path(full_path, None::<&str>).map_err(|err| err.to_string())
    })
}
delegate! { fn get_external_csv_edit(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<Option<ExternalCsvEditSession>, String>; &state, path }
#[tauri::command]
fn reopen_external_csv_edit(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<ExternalCsvEditSession, String> {
    lokate_app::reopen_external_csv_edit(&state, path, |full_path| {
        tauri_plugin_opener::open_path(full_path, None::<&str>).map_err(|err| err.to_string())
    })
}
delegate! { fn finish_external_csv_edit(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<ExternalCsvReloadResult, String>; &state, path }
delegate! { fn export_translator_package(state: State<'_, WorkspaceSessionStore>, path: String, table: String, language: String, out_dir: String) -> Result<ExportResult, String>; &state, path, table, language, out_dir }
delegate! { fn import_translator_package(state: State<'_, WorkspaceSessionStore>, path: String, package_dir: String) -> Result<ImportResult, String>; &state, path, package_dir }
delegate! { fn merge_translator_packages(state: State<'_, WorkspaceSessionStore>, path: String, packages_dir: String) -> Result<MergePackagesResult, String>; &state, path, packages_dir }
delegate! { fn get_workflow(path: String, table: String, key: String, language: String) -> Result<RowWorkflow, String>; path, table, key, language }
delegate! { fn set_workflow(state: State<'_, WorkspaceSessionStore>, path: String, workflow: RowWorkflow) -> Result<(), String>; &state, path, workflow }
delegate! { fn history_init(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<HistoryInitResult, String>; &state, path }
delegate! { fn key_history(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String) -> Result<KeyHistory, String>; &state, path, table, key }
delegate! { fn list_releases(path: String) -> Result<Vec<ReleaseListItem>, String>; path }
delegate! { fn create_release(state: State<'_, WorkspaceSessionStore>, path: String, version: String, note: Option<String>) -> Result<ReleaseCreateResult, String>; &state, path, version, note }
delegate! { fn release_diff(state: State<'_, WorkspaceSessionStore>, path: String, version: String) -> Result<ReleaseDiff, String>; &state, path, version }
delegate! { fn stale_report(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<StaleReport, String>; &state, path }
delegate! { fn changes_summary(state: State<'_, WorkspaceSessionStore>, path: String, selected_release: Option<String>) -> Result<ChangesSummaryCommandResult, String>; &state, path, selected_release }
delegate! { fn changes_row_values(state: State<'_, WorkspaceSessionStore>, path: String, selected_release: Option<String>, rows: Vec<ChangesRowValueRequest>) -> Result<ChangesRowValues, String>; &state, path, selected_release, rows }
delegate! { fn changes_reconcile(state: State<'_, WorkspaceSessionStore>, path: String, mode: String, cells: Vec<ChangesReconcileCell>) -> Result<ChangesReconcileResult, String>; &state, path, mode, cells }
delegate! { fn ai_context(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, language: String) -> Result<AiContextPacket, String>; &state, path, table, key, language }
delegate! { fn ai_context_prompt(state: State<'_, WorkspaceSessionStore>, path: String, table: String, key: String, language: String) -> Result<String, String>; &state, path, table, key, language }
delegate! { fn ai_suggest(state: State<'_, WorkspaceSessionStore>, codex: State<'_, CodexAppServerState>, path: String, table: String, key: String, language: String, model: Option<String>) -> Result<AiDraft, String>; &state, &codex, path, table, key, language, model }
delegate! { fn ai_suggest_batch(state: State<'_, WorkspaceSessionStore>, codex: State<'_, CodexAppServerState>, path: String, cells: Vec<AiSuggestBatchCell>, model: Option<String>) -> Result<AiDraftBatchCommandResult, String>; &state, &codex, path, cells, model }
delegate! { fn ai_accept(state: State<'_, WorkspaceSessionStore>, path: String, draft_id: String) -> Result<AiAcceptResult, String>; &state, path, draft_id }
delegate! { fn ai_reject(state: State<'_, WorkspaceSessionStore>, path: String, draft_id: String, note: Option<String>) -> Result<AiDraft, String>; &state, path, draft_id, note }
delegate! { fn ai_drafts(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<AiDraftList, String>; &state, path }
delegate! { fn get_glossary(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<Glossary, String>; &state, path }
delegate! { fn save_glossary(state: State<'_, WorkspaceSessionStore>, path: String, glossary: Glossary) -> Result<(), String>; &state, path, glossary }
delegate! { fn get_game_context(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<String, String>; &state, path }
delegate! { fn save_game_context(state: State<'_, WorkspaceSessionStore>, path: String, text: String) -> Result<(), String>; &state, path, text }
delegate! { fn ai_generate_glossary(state: State<'_, WorkspaceSessionStore>, codex: State<'_, CodexAppServerState>, path: String, glossary: Glossary, model: Option<String>) -> Result<AiGlossaryCommandResult, String>; &state, &codex, path, glossary, model }
delegate! { fn ai_translate_glossary(state: State<'_, WorkspaceSessionStore>, codex: State<'_, CodexAppServerState>, path: String, glossary: Glossary, model: Option<String>) -> Result<AiGlossaryCommandResult, String>; &state, &codex, path, glossary, model }
delegate! { fn ai_generate_game_context(state: State<'_, WorkspaceSessionStore>, codex: State<'_, CodexAppServerState>, path: String, glossary: Glossary, current_context: String, model: Option<String>) -> Result<AiTextCommandResult, String>; &state, &codex, path, glossary, current_context, model }
delegate! { fn chatgpt_account_status(codex: State<'_, CodexAppServerState>) -> Result<ChatGptAccountStatus, String>; &codex }
#[tauri::command]
fn chatgpt_login_start(codex: State<'_, CodexAppServerState>) -> Result<ChatGptLoginStart, String> {
    let login = lokate_app::chatgpt_login_start(&codex)?;
    tauri_plugin_opener::open_url(&login.auth_url, None::<&str>)
        .map_err(|err| format!("Could not open the ChatGPT sign-in page: {err}"))?;
    Ok(login)
}
delegate! { fn chatgpt_logout(codex: State<'_, CodexAppServerState>) -> Result<(), String>; &codex }
delegate! { fn list_ai_models(codex: State<'_, CodexAppServerState>, path: String, provider: Option<AiProviderKind>) -> Result<AiModelCatalog, String>; &codex, path, provider }
delegate! { fn get_app_settings(path: String) -> Result<AppSettings, String>; path }
delegate! { fn save_app_settings(state: State<'_, WorkspaceSessionStore>, path: String, settings: AppSettings) -> Result<(), String>; &state, path, settings }

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(WorkspaceSessionStore::default())
        .manage(CodexAppServerState::default())
        .invoke_handler(tauri::generate_handler![
            create_starter_workspace,
            create_table,
            create_workspace_gitignore,
            open_workspace,
            refresh_workspace,
            refresh_table,
            validate_workspace,
            list_rows,
            get_row,
            get_rows,
            inspect_row,
            preview_row,
            resolve_preview,
            analyze_refs,
            key_refs,
            json_files,
            save_json_file,
            save_styles,
            completion_items,
            sprite_catalog,
            reference_aliases,
            save_reference_aliases,
            undo_status,
            undo_history,
            undo_begin_group,
            undo_end_group,
            undo_cancel_group,
            undo_last,
            redo_last,
            generate_workspace,
            update_translator_cell,
            set_dynamic_keys,
            set_link_keys,
            update_format_row,
            create_translator_row,
            create_format_row,
            delete_row,
            duplicate_row,
            open_source_in_explorer,
            start_external_csv_edit,
            get_external_csv_edit,
            reopen_external_csv_edit,
            finish_external_csv_edit,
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
            changes_summary,
            changes_row_values,
            changes_reconcile,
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
            chatgpt_account_status,
            chatgpt_login_start,
            chatgpt_logout,
            list_ai_models,
            get_app_settings,
            save_app_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lokate");
}
