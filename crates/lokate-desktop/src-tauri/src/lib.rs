use lokate_core::{
    accept_ai_draft as core_accept_ai_draft, ai_prompt_text, atomic_write,
    build_ai_context_with_tokens as core_build_ai_context_with_tokens, build_changes_summary,
    build_content_index, build_reference_report_with_tokens, content_index_path,
    create_format_row as core_create_format_row,
    create_lokate_gitignore as core_create_lokate_gitignore, create_release as core_create_release,
    create_starter_workspace as core_create_starter_workspace, create_table as core_create_table,
    create_translator_row as core_create_translator_row, delete_row as core_delete_row,
    duplicate_row as core_duplicate_row, ensure_content_baseline, entry_uid_for_table,
    export_package as core_export_package, fingerprint_files,
    generate_workspace_with_validation_report as core_generate_workspace_with_validation_report,
    hydrate_change_row_values as core_hydrate_change_row_values,
    import_package as core_import_package, import_preview as core_import_preview,
    init_history as core_init_history, inspect_lokate_gitignore, key_history as core_key_history,
    key_reference_report_from_report, list_ai_drafts as core_list_ai_drafts,
    list_releases as core_list_releases, load_glossary as core_load_glossary,
    load_sprite_catalog as core_load_sprite_catalog, parse_loc_document,
    preview_row_with_tokens as core_preview_row_with_tokens, read_content_index,
    read_history_state, read_release as core_read_release,
    reconcile_changes as core_reconcile_changes, reject_ai_draft as core_reject_ai_draft,
    release_diff as core_release_diff, resolve_value_with_tokens as core_resolve_value_with_tokens,
    save_glossary as core_save_glossary,
    set_translator_rows_dynamic as core_set_translator_rows_dynamic,
    set_translator_rows_link as core_set_translator_rows_link, source_revision_for_entry,
    sprite_catalog_dependency_paths, store_ai_draft as core_store_ai_draft,
    update_format_row as core_update_format_row,
    update_translator_row as core_update_translator_row,
    validate_workspace_with_reference_report as core_validate_workspace_with_reference_report,
    write_format_table, write_language_table, AiAcceptResult, AiContextPacket, AiDraft,
    AiDraftList, AiTokenUsage, CacheDependency, CacheKey, CacheStore, ChangesReconcileCell,
    ChangesReconcileResult, ChangesRowValueRequest, ChangesRowValues, ChangesSummary,
    CreateTableRequest, CreateTableResult as CoreCreateTableResult, DiagnosticReport, ExportResult,
    FileMetadata, GenerateResult, Glossary, GlossaryTerm, HistoryInitResult, ImportResult,
    KeyHistory, KeyReferenceReport, LokateGitignoreWarning, PreviewResult, ReferenceReport,
    ReleaseCreateResult, ReleaseDiff, ReleaseListItem, RowDetail, RowSummary, SpriteEntry,
    StaleCell, StaleReport, StringEntry, StyleEntry, TableSummary, TextTokenCache, Workspace,
    WorkspaceContentIndex, WorkspaceFingerprint,
};
use lokate_db::{LokateDb, RowWorkflow};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::State;

const AI_BATCH_CHUNK_SIZE: usize = 40;
static UNDO_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Serialize)]
struct OpenWorkspaceResult {
    path: String,
    languages: Vec<String>,
    source_language: String,
    tables: Vec<TableSummary>,
    styles: BTreeMap<String, StyleEntry>,
    validation: DiagnosticReport,
    gitignore_warning: Option<LokateGitignoreWarning>,
}

#[derive(Debug, Serialize)]
struct CreateStarterWorkspaceResult {
    path: String,
}

#[derive(Debug, Serialize)]
struct CreateTableCommandResult {
    workspace: OpenWorkspaceResult,
    table: CoreCreateTableResult,
}

#[derive(Debug, Clone, Serialize)]
struct ExternalCsvEditSession {
    table: String,
    relative_path: String,
    file_name: String,
}

#[derive(Debug, Serialize)]
struct ExternalCsvReloadResult {
    workspace: OpenWorkspaceResult,
    session: ExternalCsvEditSession,
}

#[derive(Debug, Serialize)]
struct InspectRowResult {
    row: RowDetail,
    workflow: RowWorkflow,
    preview: PreviewResult,
    refs: KeyReferenceReport,
}

#[derive(Debug, Deserialize)]
struct RowLookup {
    table: String,
    key: String,
}

#[derive(Debug, Serialize)]
struct RowLookupResult {
    table: String,
    key: String,
    row: Option<RowDetail>,
    error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CompletionItem {
    kind: String,
    label: String,
    value: String,
    preview: String,
}

#[derive(Debug, Serialize)]
struct JsonFileEntry {
    key: String,
    path: String,
    value: Value,
    paths: Vec<JsonPathEntry>,
}

#[derive(Default)]
struct WorkspaceSessionStore {
    sessions: Mutex<BTreeMap<PathBuf, WorkspaceSession>>,
    undo_sessions: Mutex<BTreeMap<PathBuf, UndoSession>>,
    external_csv_edits: Mutex<BTreeMap<PathBuf, ExternalCsvEditSession>>,
}

struct WorkspaceSession {
    root: PathBuf,
    dependency_snapshot: WorkspaceDependencySnapshot,
    content_fingerprint: Option<WorkspaceFingerprint>,
    workspace: Workspace,
    token_cache: TextTokenCache,
    completion_index: Option<Vec<CompletionItem>>,
    json_path_index: Option<JsonPathIndex>,
    reference_report: Option<ReferenceReport>,
    history_index: Option<HistoryIndex>,
    history_fingerprint: Option<WorkspaceFingerprint>,
    current_content_index: Option<WorkspaceContentIndex>,
    baseline_content_index: Option<WorkspaceContentIndex>,
    baseline_content_snapshot: Option<WorkspaceFileSnapshot>,
    validation: Option<DiagnosticReport>,
    opened_at: String,
    last_used_at: String,
}

#[derive(Debug, Clone, Default)]
struct UndoSession {
    undo_stack: Vec<UndoTransaction>,
    redo_stack: Vec<UndoTransaction>,
    active_group: Option<UndoGroup>,
}

#[derive(Debug, Clone)]
struct UndoGroup {
    id: String,
    label: String,
    origin: String,
    occurred_at: String,
    changes: Vec<UndoChange>,
}

#[derive(Debug, Clone)]
struct UndoTransaction {
    id: String,
    label: String,
    origin: String,
    occurred_at: String,
    changes: Vec<UndoChange>,
}

#[derive(Debug, Clone)]
enum UndoChange {
    Row {
        before: Option<UndoRowSnapshot>,
        after: Option<UndoRowSnapshot>,
    },
    JsonFile {
        label: String,
        relative_path: String,
        before: Value,
        after: Value,
    },
    TextFile {
        label: String,
        relative_path: String,
        before: String,
        after: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UndoRowSnapshot {
    table: String,
    key: String,
    id: String,
    values: BTreeMap<String, String>,
    format: Option<String>,
    is_dynamic: bool,
    is_link: Option<bool>,
    is_translator: bool,
    order_index: usize,
}

#[derive(Debug, Clone, Serialize)]
struct UndoAffectedItem {
    kind: String,
    label: String,
    table: Option<String>,
    key: Option<String>,
    file: Option<String>,
    changed_languages: Vec<String>,
    created: bool,
    deleted: bool,
}

#[derive(Debug, Clone, Serialize)]
struct UndoTransactionSummary {
    id: String,
    label: String,
    origin: String,
    occurred_at: String,
    change_count: usize,
    affected: Vec<UndoAffectedItem>,
}

#[derive(Debug, Clone, Serialize)]
struct UndoStatus {
    can_undo: bool,
    can_redo: bool,
    undo: Option<UndoTransactionSummary>,
    redo: Option<UndoTransactionSummary>,
}

#[derive(Debug, Clone, Serialize)]
struct UndoHistoryItem {
    state: String,
    transaction: UndoTransactionSummary,
}

#[derive(Debug, Clone, Serialize)]
struct UndoHistoryResult {
    items: Vec<UndoHistoryItem>,
}

#[derive(Debug, Clone, Serialize)]
struct UndoCommandResult {
    action: String,
    transaction: UndoTransactionSummary,
    status: UndoStatus,
}

#[derive(Debug, Clone, Copy)]
enum UndoDirection {
    Undo,
    Redo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct WorkspaceDependencySnapshot {
    files: BTreeMap<String, WorkspaceFileSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct WorkspaceFileSnapshot {
    exists: bool,
    len: u64,
    modified_millis: Option<u128>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JsonPathEntry {
    path: Vec<String>,
    path_text: String,
    value_type: String,
    scalar_preview: String,
    line: Option<usize>,
    column: Option<usize>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct JsonPathIndex {
    files: BTreeMap<String, Vec<JsonPathEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistoryIndexEntry {
    table: String,
    key: String,
    id: String,
    entry_uid: String,
    source_revision: String,
    translated_from_source_revisions: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct HistoryIndex {
    initialized: bool,
    entries_by_uid: BTreeMap<String, HistoryIndexEntry>,
    entries_by_table_key: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
enum RefreshScope {
    All,
    Tables,
    Json,
    Styles,
    Sprites,
    History,
    AiMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppSettings {
    #[serde(default)]
    ai_provider: AiProviderKind,
    #[serde(default)]
    openai_api_key: String,
    #[serde(default = "default_openai_model")]
    openai_model: String,
    #[serde(default = "default_openai_base_url")]
    openai_base_url: String,
    #[serde(default)]
    chatgpt_model: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum AiProviderKind {
    #[serde(rename = "openai_api")]
    OpenAiApi,
    #[serde(rename = "chatgpt_subscription")]
    ChatGptSubscription,
}

impl Default for AiProviderKind {
    fn default() -> Self {
        Self::OpenAiApi
    }
}

#[derive(Debug, Serialize)]
struct AiModelCatalog {
    provider: AiProviderKind,
    models: Vec<AiModelDescriptor>,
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

#[derive(Debug, Serialize)]
struct ChangesSummaryCommandResult {
    #[serde(flatten)]
    summary: ChangesSummary,
    releases: Vec<ReleaseListItem>,
}

#[derive(Debug, Clone, Deserialize)]
struct AiSuggestBatchCell {
    table: String,
    key: String,
    language: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct ReferenceAlias {
    shortcut: String,
    value: String,
    #[serde(default)]
    note: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ai_provider: AiProviderKind::OpenAiApi,
            openai_api_key: String::new(),
            openai_model: default_openai_model(),
            openai_base_url: default_openai_base_url(),
            chatgpt_model: String::new(),
        }
    }
}

impl WorkspaceSession {
    fn new(
        root: PathBuf,
        dependency_snapshot: WorkspaceDependencySnapshot,
        workspace: Workspace,
        token_cache: TextTokenCache,
    ) -> Self {
        let stamp = now_stamp();
        Self {
            root,
            dependency_snapshot,
            content_fingerprint: None,
            workspace,
            token_cache,
            completion_index: None,
            json_path_index: None,
            reference_report: None,
            history_index: None,
            history_fingerprint: None,
            current_content_index: None,
            baseline_content_index: None,
            baseline_content_snapshot: None,
            validation: None,
            opened_at: stamp.clone(),
            last_used_at: stamp,
        }
    }

    fn touch(&mut self) {
        self.last_used_at = now_stamp();
        if self.opened_at.is_empty() {
            self.opened_at = self.last_used_at.clone();
        }
    }
}

impl UndoChange {
    fn is_noop(&self) -> bool {
        match self {
            UndoChange::Row { before, after } => {
                undo_row_snapshots_equal(before.as_ref(), after.as_ref())
            }
            UndoChange::JsonFile { before, after, .. } => before == after,
            UndoChange::TextFile { before, after, .. } => before == after,
        }
    }
}

fn new_undo_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let count = UNDO_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("u{nanos:x}-{count:x}")
}

fn undo_transaction(
    label: impl Into<String>,
    origin: impl Into<String>,
    changes: Vec<UndoChange>,
) -> UndoTransaction {
    UndoTransaction {
        id: new_undo_id(),
        label: label.into(),
        origin: origin.into(),
        occurred_at: now_stamp(),
        changes: changes
            .into_iter()
            .filter(|change| !change.is_noop())
            .collect(),
    }
}

fn record_undo_transaction(
    store: &State<'_, WorkspaceSessionStore>,
    path: &str,
    transaction: UndoTransaction,
) -> Result<(), String> {
    if transaction.changes.is_empty() {
        return Ok(());
    }
    let root = normalize_workspace_root(path);
    let mut sessions = store.undo_sessions.lock().map_err(|err| err.to_string())?;
    let session = sessions.entry(root).or_default();
    if let Some(group) = session.active_group.as_mut() {
        group.changes.extend(transaction.changes);
        return Ok(());
    }
    session.undo_stack.push(transaction);
    session.redo_stack.clear();
    trim_undo_stack(&mut session.undo_stack);
    Ok(())
}

fn trim_undo_stack(stack: &mut Vec<UndoTransaction>) {
    const MAX_UNDO_TRANSACTIONS: usize = 200;
    if stack.len() > MAX_UNDO_TRANSACTIONS {
        let excess = stack.len() - MAX_UNDO_TRANSACTIONS;
        stack.drain(0..excess);
    }
}

fn compact_undo_changes(changes: Vec<UndoChange>) -> Vec<UndoChange> {
    let mut compacted = Vec::<UndoChange>::new();
    for change in changes.into_iter().filter(|change| !change.is_noop()) {
        match change {
            UndoChange::Row { before, after } => {
                let identity = undo_row_identity(before.as_ref(), after.as_ref());
                if let Some(position) = compacted.iter().position(|existing| {
                    matches!(
                        existing,
                        UndoChange::Row {
                            before: existing_before,
                            after: existing_after
                        } if undo_row_identity(existing_before.as_ref(), existing_after.as_ref()) == identity
                    )
                }) {
                    if let UndoChange::Row {
                        before: existing_before,
                        after: existing_after,
                    } = &mut compacted[position]
                    {
                        *existing_after = after;
                        if undo_row_snapshots_equal(existing_before.as_ref(), existing_after.as_ref()) {
                            compacted.remove(position);
                        }
                    }
                } else {
                    compacted.push(UndoChange::Row { before, after });
                }
            }
            UndoChange::JsonFile {
                label,
                relative_path,
                before,
                after,
            } => {
                if let Some(position) = compacted.iter().position(|existing| {
                    matches!(existing, UndoChange::JsonFile { relative_path: existing_path, .. } if existing_path == &relative_path)
                }) {
                    if let UndoChange::JsonFile {
                        before: existing_before,
                        after: existing_after,
                        ..
                    } = &mut compacted[position]
                    {
                        *existing_after = after;
                        if existing_before == existing_after {
                            compacted.remove(position);
                        }
                    }
                } else {
                    compacted.push(UndoChange::JsonFile {
                        label,
                        relative_path,
                        before,
                        after,
                    });
                }
            }
            UndoChange::TextFile {
                label,
                relative_path,
                before,
                after,
            } => {
                if let Some(position) = compacted.iter().position(|existing| {
                    matches!(existing, UndoChange::TextFile { relative_path: existing_path, .. } if existing_path == &relative_path)
                }) {
                    if let UndoChange::TextFile {
                        before: existing_before,
                        after: existing_after,
                        ..
                    } = &mut compacted[position]
                    {
                        *existing_after = after;
                        if existing_before == existing_after {
                            compacted.remove(position);
                        }
                    }
                } else {
                    compacted.push(UndoChange::TextFile {
                        label,
                        relative_path,
                        before,
                        after,
                    });
                }
            }
        }
    }
    compacted
}

fn undo_row_identity(before: Option<&UndoRowSnapshot>, after: Option<&UndoRowSnapshot>) -> String {
    let snapshot = after.or(before);
    format!(
        "{}#{}",
        snapshot.map(|item| item.table.as_str()).unwrap_or_default(),
        snapshot.map(|item| item.key.as_str()).unwrap_or_default()
    )
}

fn undo_row_snapshots_equal(
    left: Option<&UndoRowSnapshot>,
    right: Option<&UndoRowSnapshot>,
) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(left), Some(right)) => {
            left.table == right.table
                && left.key == right.key
                && left.id == right.id
                && left.values == right.values
                && left.format == right.format
                && left.is_dynamic == right.is_dynamic
                && left.is_link == right.is_link
                && left.is_translator == right.is_translator
                && left.order_index == right.order_index
        }
        _ => false,
    }
}

fn undo_status_for(
    store: &State<'_, WorkspaceSessionStore>,
    path: &str,
) -> Result<UndoStatus, String> {
    let root = normalize_workspace_root(path);
    let sessions = store.undo_sessions.lock().map_err(|err| err.to_string())?;
    let session = sessions.get(&root).cloned().unwrap_or_default();
    Ok(UndoStatus {
        can_undo: session.undo_stack.last().is_some(),
        can_redo: session.redo_stack.last().is_some(),
        undo: session.undo_stack.last().map(undo_transaction_summary),
        redo: session.redo_stack.last().map(undo_transaction_summary),
    })
}

fn undo_transaction_summary(transaction: &UndoTransaction) -> UndoTransactionSummary {
    UndoTransactionSummary {
        id: transaction.id.clone(),
        label: transaction.label.clone(),
        origin: transaction.origin.clone(),
        occurred_at: transaction.occurred_at.clone(),
        change_count: transaction.changes.len(),
        affected: undo_affected_items(&transaction.changes),
    }
}

fn undo_affected_items(changes: &[UndoChange]) -> Vec<UndoAffectedItem> {
    let mut positions: BTreeMap<String, usize> = BTreeMap::new();
    let mut items: Vec<UndoAffectedItem> = Vec::new();
    for change in changes {
        let item = match change {
            UndoChange::Row { before, after } => {
                let snapshot = after.as_ref().or(before.as_ref());
                let Some(snapshot) = snapshot else {
                    continue;
                };
                UndoAffectedItem {
                    kind: "row".to_string(),
                    label: format!("{}#{}", snapshot.table, snapshot.key),
                    table: Some(snapshot.table.clone()),
                    key: Some(snapshot.key.clone()),
                    file: None,
                    changed_languages: changed_row_languages(before.as_ref(), after.as_ref()),
                    created: before.is_none() && after.is_some(),
                    deleted: before.is_some() && after.is_none(),
                }
            }
            UndoChange::JsonFile {
                label,
                relative_path,
                ..
            } => UndoAffectedItem {
                kind: "json".to_string(),
                label: label.clone(),
                table: None,
                key: None,
                file: Some(relative_path.clone()),
                changed_languages: Vec::new(),
                created: false,
                deleted: false,
            },
            UndoChange::TextFile {
                label,
                relative_path,
                ..
            } => UndoAffectedItem {
                kind: "text".to_string(),
                label: label.clone(),
                table: None,
                key: None,
                file: Some(relative_path.clone()),
                changed_languages: Vec::new(),
                created: false,
                deleted: false,
            },
        };
        let key = format!(
            "{}:{}:{}",
            item.kind,
            item.table.as_deref().unwrap_or_default(),
            item.file
                .as_deref()
                .unwrap_or(item.key.as_deref().unwrap_or_default())
        );
        if let Some(index) = positions.get(&key).copied() {
            let existing = &mut items[index];
            existing
                .changed_languages
                .extend(item.changed_languages.into_iter());
            existing.changed_languages.sort();
            existing.changed_languages.dedup();
            existing.created |= item.created;
            existing.deleted |= item.deleted;
        } else {
            positions.insert(key, items.len());
            items.push(item);
        }
    }
    items
}

fn changed_row_languages(
    before: Option<&UndoRowSnapshot>,
    after: Option<&UndoRowSnapshot>,
) -> Vec<String> {
    let mut languages = BTreeSet::new();
    if let Some(snapshot) = before {
        languages.extend(snapshot.values.keys().cloned());
    }
    if let Some(snapshot) = after {
        languages.extend(snapshot.values.keys().cloned());
    }
    languages
        .into_iter()
        .filter(|language| {
            before.and_then(|snapshot| snapshot.values.get(language))
                != after.and_then(|snapshot| snapshot.values.get(language))
        })
        .collect()
}

fn with_workspace<R>(
    store: &WorkspaceSessionStore,
    path: &str,
    f: impl FnOnce(&mut WorkspaceSession) -> Result<R, String>,
) -> Result<R, String> {
    let root = normalize_workspace_root(path);
    let is_frozen = store
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())?
        .contains_key(&root);
    let dependency_snapshot = if is_frozen {
        None
    } else {
        Some(workspace_dependency_snapshot(&root)?)
    };
    let mut sessions = store.sessions.lock().map_err(|err| err.to_string())?;
    let needs_refresh = if is_frozen {
        !sessions.contains_key(&root)
    } else {
        sessions
            .get(&root)
            .map(|session| Some(&session.dependency_snapshot) != dependency_snapshot.as_ref())
            .unwrap_or(true)
    };
    if needs_refresh {
        if is_frozen {
            return Err("The frozen workspace session is unavailable. Close and reopen Lokate to reload the CSV safely.".to_string());
        }
        let session = load_workspace_session(
            root.clone(),
            dependency_snapshot.expect("non-frozen workspace has a dependency snapshot"),
        )?;
        sessions.insert(root.clone(), session);
    }
    let session = sessions
        .get_mut(&root)
        .ok_or_else(|| format!("workspace session {} was not initialized", root.display()))?;
    session.touch();
    f(session)
}

fn ensure_workspace_writable(store: &WorkspaceSessionStore, path: &str) -> Result<(), String> {
    let root = normalize_workspace_root(path);
    if store
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())?
        .contains_key(&root)
    {
        return Err(
            "This workspace is read-only while its CSV is open externally. Close the CSV and reload it in Lokate before making changes."
                .to_string(),
        );
    }
    Ok(())
}

fn ensure_workspace_can_open(store: &WorkspaceSessionStore, path: &str) -> Result<(), String> {
    let requested_root = normalize_workspace_root(path);
    let edits = store
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())?;
    if edits.keys().any(|root| root != &requested_root) {
        return Err("Finish external CSV editing before switching workspaces.".to_string());
    }
    Ok(())
}

fn workspace_for_mutation(
    store: &State<'_, WorkspaceSessionStore>,
    path: &str,
) -> Result<Workspace, String> {
    ensure_workspace_writable(store, path)?;
    with_workspace(store, path, |session| Ok(session.workspace.clone()))
}

fn workspace_result(session: &mut WorkspaceSession) -> Result<OpenWorkspaceResult, String> {
    session
        .workspace
        .init_metadata_dirs()
        .map_err(|err| err.to_string())?;
    LokateDb::open(&session.root).map_err(|err| err.to_string())?;
    let gitignore_warning = inspect_lokate_gitignore(&session.root);
    Ok(OpenWorkspaceResult {
        path: session.root.display().to_string(),
        languages: session.workspace.languages.clone(),
        source_language: session.workspace.source_language.clone(),
        tables: session.workspace.list_tables(),
        styles: session.workspace.styles.clone(),
        validation: session.workspace.load_report.clone(),
        gitignore_warning,
    })
}

fn refresh_session(store: &State<'_, WorkspaceSessionStore>, path: &str, scope: RefreshScope) {
    match scope {
        RefreshScope::All | RefreshScope::Tables | RefreshScope::Json | RefreshScope::Styles => {
            invalidate_workspace(store, path);
        }
        RefreshScope::History => {
            let root = normalize_workspace_root(path);
            if let Ok(mut sessions) = store.sessions.lock() {
                if let Some(session) = sessions.get_mut(&root) {
                    session.history_index = None;
                    session.history_fingerprint = None;
                    session.baseline_content_index = None;
                    session.baseline_content_snapshot = None;
                    session.validation = None;
                }
            }
        }
        RefreshScope::Sprites | RefreshScope::AiMetadata => {
            let root = normalize_workspace_root(path);
            if let Ok(mut sessions) = store.sessions.lock() {
                if let Some(session) = sessions.get_mut(&root) {
                    session.validation = None;
                }
            }
        }
    }
}

fn invalidate_workspace(store: &State<'_, WorkspaceSessionStore>, path: &str) {
    let root = normalize_workspace_root(path);
    if let Ok(mut sessions) = store.sessions.lock() {
        sessions.remove(&root);
    }
}

fn explicitly_refreshed_workspace_session(
    store: &WorkspaceSessionStore,
    path: &str,
) -> Result<(PathBuf, WorkspaceSession), String> {
    ensure_workspace_can_open(store, path)?;
    let root = normalize_workspace_root(path);
    if store
        .external_csv_edits
        .lock()
        .map_err(|error| error.to_string())?
        .contains_key(&root)
    {
        return Err("Finish the external CSV edit before refreshing this workspace.".to_string());
    }
    let dependency_snapshot = workspace_dependency_snapshot(&root)?;
    let session = load_workspace_session(root.clone(), dependency_snapshot)?;
    Ok((root, session))
}

fn refresh_workspace_inner(
    store: &WorkspaceSessionStore,
    path: &str,
) -> Result<OpenWorkspaceResult, String> {
    let (root, mut session) = explicitly_refreshed_workspace_session(store, path)?;
    let result = workspace_result(&mut session)?;
    store
        .sessions
        .lock()
        .map_err(|error| error.to_string())?
        .insert(root, session);
    Ok(result)
}

fn refresh_table_inner(
    store: &WorkspaceSessionStore,
    path: &str,
    table: &str,
    target_language: Option<&str>,
) -> Result<Vec<RowSummary>, String> {
    let (root, session) = explicitly_refreshed_workspace_session(store, path)?;
    let rows = session
        .workspace
        .list_rows(table, target_language)
        .map_err(|error| error.to_string())?;
    store
        .sessions
        .lock()
        .map_err(|error| error.to_string())?
        .insert(root, session);
    Ok(rows)
}

fn undo_row_snapshot(
    workspace: &Workspace,
    table_key: &str,
    row_key: &str,
) -> Result<Option<UndoRowSnapshot>, String> {
    let Some(table) = workspace.table(table_key) else {
        return Ok(None);
    };
    let Some(entry) = table.entries.get(row_key) else {
        return Ok(None);
    };
    Ok(Some(UndoRowSnapshot {
        table: table.key.clone(),
        key: entry.key.clone(),
        id: entry.id.clone(),
        values: entry.values.clone(),
        format: entry.format.clone(),
        is_dynamic: entry.is_dynamic,
        is_link: entry.is_link,
        is_translator: table.is_translator,
        order_index: table
            .order
            .iter()
            .position(|key| key == row_key)
            .unwrap_or(table.order.len()),
    }))
}

fn require_undo_row_snapshot(
    workspace: &Workspace,
    table_key: &str,
    row_key: &str,
) -> Result<UndoRowSnapshot, String> {
    undo_row_snapshot(workspace, table_key, row_key)?
        .ok_or_else(|| format!("key {table_key}#{row_key} not found"))
}

fn undo_row_change(before: Option<UndoRowSnapshot>, after: Option<UndoRowSnapshot>) -> UndoChange {
    UndoChange::Row { before, after }
}

fn read_json_value_at(path: &Path) -> Result<Value, String> {
    let bytes = std::fs::read(path).map_err(|err| err.to_string())?;
    serde_json::from_slice(&bytes).map_err(|err| err.to_string())
}

fn write_json_value_at(root: &Path, path: &Path, value: &Value) -> Result<String, String> {
    let backup = backup_plain_file(root, path)?;
    let bytes = serde_json::to_vec_pretty(value).map_err(|err| err.to_string())?;
    atomic_write(path, &bytes).map_err(|err| err.to_string())?;
    Ok(backup)
}

fn write_text_at(root: &Path, path: &Path, value: &str) -> Result<String, String> {
    let backup = backup_plain_file(root, path)?;
    atomic_write(path, value.as_bytes()).map_err(|err| err.to_string())?;
    Ok(backup)
}

fn apply_undo_transaction(
    store: &State<'_, WorkspaceSessionStore>,
    path: &str,
    transaction: &UndoTransaction,
    direction: UndoDirection,
) -> Result<(), String> {
    let mut workspace = workspace_for_mutation(store, path)?;
    let root = workspace.root.clone();
    let ordered_changes: Vec<&UndoChange> = match direction {
        UndoDirection::Undo => transaction.changes.iter().rev().collect(),
        UndoDirection::Redo => transaction.changes.iter().collect(),
    };
    let mut affected_tables = BTreeSet::new();
    let mut json_writes = Vec::<(String, String, Value)>::new();
    let mut text_writes = Vec::<(String, String, String)>::new();

    for change in ordered_changes {
        match change {
            UndoChange::Row { before, after } => {
                let (expected, replacement) = match direction {
                    UndoDirection::Undo => (after.as_ref(), before.as_ref()),
                    UndoDirection::Redo => (before.as_ref(), after.as_ref()),
                };
                apply_undo_row_change(&mut workspace, expected, replacement)?;
                if let Some(snapshot) = expected.or(replacement) {
                    affected_tables.insert(snapshot.table.clone());
                }
            }
            UndoChange::JsonFile {
                label,
                relative_path,
                before,
                after,
            } => {
                let (expected, replacement) = match direction {
                    UndoDirection::Undo => (after, before),
                    UndoDirection::Redo => (before, after),
                };
                let full_path = root.join(relative_path);
                let current = read_json_value_at(&full_path)?;
                if &current != expected {
                    return Err(format!(
                        "Cannot {} {} because {} changed outside the undo stack.",
                        undo_direction_label(direction),
                        label,
                        relative_path
                    ));
                }
                json_writes.push((label.clone(), relative_path.clone(), replacement.clone()));
            }
            UndoChange::TextFile {
                label,
                relative_path,
                before,
                after,
            } => {
                let (expected, replacement) = match direction {
                    UndoDirection::Undo => (after, before),
                    UndoDirection::Redo => (before, after),
                };
                let full_path = root.join(relative_path);
                let current = std::fs::read_to_string(&full_path).unwrap_or_default();
                if &current != expected {
                    return Err(format!(
                        "Cannot {} {} because {} changed outside the undo stack.",
                        undo_direction_label(direction),
                        label,
                        relative_path
                    ));
                }
                text_writes.push((label.clone(), relative_path.clone(), replacement.clone()));
            }
        }
    }

    for table_key in affected_tables {
        write_undo_table(&workspace, &table_key)?;
    }
    for (_label, relative_path, value) in json_writes {
        write_json_value_at(&root, &root.join(relative_path), &value)?;
    }
    for (_label, relative_path, value) in text_writes {
        write_text_at(&root, &root.join(relative_path), &value)?;
    }
    refresh_session(store, path, RefreshScope::All);
    Ok(())
}

fn undo_direction_label(direction: UndoDirection) -> &'static str {
    match direction {
        UndoDirection::Undo => "undo",
        UndoDirection::Redo => "redo",
    }
}

fn apply_undo_row_change(
    workspace: &mut Workspace,
    expected: Option<&UndoRowSnapshot>,
    replacement: Option<&UndoRowSnapshot>,
) -> Result<(), String> {
    ensure_undo_row_matches(workspace, expected)?;
    let table_key = expected
        .or(replacement)
        .map(|snapshot| snapshot.table.clone())
        .ok_or_else(|| "empty row undo change".to_string())?;
    let table = workspace
        .table_mut(&table_key)
        .ok_or_else(|| format!("table {table_key} not found"))?;
    if let Some(expected) = expected {
        table.entries.remove(&expected.key);
        table.order.retain(|key| key != &expected.key);
    }
    if let Some(replacement) = replacement {
        if table.is_translator != replacement.is_translator {
            return Err(format!(
                "Cannot restore {}#{} because table type changed.",
                replacement.table, replacement.key
            ));
        }
        if table.entries.contains_key(&replacement.key) {
            return Err(format!(
                "Cannot restore {}#{} because the key already exists.",
                replacement.table, replacement.key
            ));
        }
        table.entries.insert(
            replacement.key.clone(),
            StringEntry {
                key: replacement.key.clone(),
                id: replacement.id.clone(),
                is_dynamic: replacement.is_dynamic,
                is_link: replacement.is_link,
                values: replacement.values.clone(),
                format: replacement.format.clone(),
            },
        );
        let index = replacement.order_index.min(table.order.len());
        table.order.insert(index, replacement.key.clone());
    }
    Ok(())
}

fn ensure_undo_row_matches(
    workspace: &Workspace,
    expected: Option<&UndoRowSnapshot>,
) -> Result<(), String> {
    let Some(expected) = expected else {
        return Ok(());
    };
    let current = undo_row_snapshot(workspace, &expected.table, &expected.key)?;
    if undo_row_snapshots_equal(current.as_ref(), Some(expected)) {
        return Ok(());
    }
    Err(format!(
        "Cannot apply undo for {}#{} because the row changed outside the undo stack.",
        expected.table, expected.key
    ))
}

fn write_undo_table(workspace: &Workspace, table_key: &str) -> Result<String, String> {
    let table = workspace
        .table(table_key)
        .ok_or_else(|| format!("table {table_key} not found"))?;
    let path = table
        .path
        .clone()
        .ok_or_else(|| format!("table {table_key} has no source path"))?;
    let full_path = workspace.root.join(path);
    let backup = backup_plain_file(&workspace.root, &full_path)?;
    if table.is_translator {
        write_language_table(&full_path, table, &workspace.languages)
            .map_err(|err| err.to_string())?;
    } else {
        write_format_table(&full_path, table).map_err(|err| err.to_string())?;
    }
    Ok(backup)
}

fn load_workspace_session(
    root: PathBuf,
    dependency_snapshot: WorkspaceDependencySnapshot,
) -> Result<WorkspaceSession, String> {
    let start = Instant::now();
    let workspace = Workspace::load(&root).map_err(|err| err.to_string())?;
    perf_log("workspace.load.cold", start);
    let token_start = Instant::now();
    let token_cache = TextTokenCache::new();
    perf_log("tokens.index", token_start);
    perf_log_token_stats(&token_cache);
    Ok(WorkspaceSession::new(
        root,
        dependency_snapshot,
        workspace,
        token_cache,
    ))
}

fn workspace_fingerprint(root: &Path) -> Result<WorkspaceFingerprint, String> {
    fingerprint_files(root, workspace_cache_dependencies(root)).map_err(|err| err.to_string())
}

fn workspace_content_fingerprint(
    session: &mut WorkspaceSession,
) -> Result<WorkspaceFingerprint, String> {
    if let Some(fingerprint) = &session.content_fingerprint {
        return Ok(fingerprint.clone());
    }
    let fingerprint = workspace_fingerprint(&session.root)?;
    session.content_fingerprint = Some(fingerprint.clone());
    Ok(fingerprint)
}

fn workspace_dependency_snapshot(root: &Path) -> Result<WorkspaceDependencySnapshot, String> {
    let mut files = BTreeMap::new();
    for dep in workspace_cache_dependencies(root) {
        let relative_path = dep.relative_path.to_string_lossy().replace('\\', "/");
        let path = root.join(&dep.relative_path);
        files.insert(relative_path, file_snapshot(&path)?);
    }
    Ok(WorkspaceDependencySnapshot { files })
}

fn file_snapshot(path: &Path) -> Result<WorkspaceFileSnapshot, String> {
    match std::fs::metadata(path) {
        Ok(metadata) => {
            let modified_millis = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis());
            Ok(WorkspaceFileSnapshot {
                exists: true,
                len: metadata.len(),
                modified_millis,
            })
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(WorkspaceFileSnapshot {
            exists: false,
            len: 0,
            modified_millis: None,
        }),
        Err(err) => Err(err.to_string()),
    }
}

fn workspace_cache_dependencies(root: &Path) -> Vec<CacheDependency> {
    let mut deps = BTreeMap::<String, CacheDependency>::new();
    add_required_dep(&mut deps, "language.json");
    add_required_dep(&mut deps, "loc.json");
    add_required_dep(&mut deps, "ref.json");
    add_required_dep(&mut deps, "style.json");
    add_metadata_deps(root, "loc.json", &mut deps);
    add_metadata_deps(root, "ref.json", &mut deps);
    add_resource_deps(root, &mut deps);
    deps.into_values().collect()
}

fn add_required_dep(deps: &mut BTreeMap<String, CacheDependency>, path: impl AsRef<str>) {
    let path = path.as_ref().replace('\\', "/");
    deps.insert(path.clone(), CacheDependency::required(path));
}

fn add_optional_dep(deps: &mut BTreeMap<String, CacheDependency>, path: impl AsRef<str>) {
    let path = path.as_ref().replace('\\', "/");
    if Path::new(&path).is_relative() {
        deps.entry(path.clone())
            .or_insert_with(|| CacheDependency::optional(path));
    }
}

fn add_metadata_deps(
    root: &Path,
    metadata_path: &str,
    deps: &mut BTreeMap<String, CacheDependency>,
) {
    let Ok(bytes) = std::fs::read(root.join(metadata_path)) else {
        return;
    };
    let items = if metadata_path == "loc.json" {
        let Ok(document) = parse_loc_document(&bytes) else {
            return;
        };
        document.tables
    } else {
        let Ok(items) = serde_json::from_slice::<Vec<FileMetadata>>(&bytes) else {
            return;
        };
        items
    };
    for item in items {
        if !item.path.trim().is_empty() {
            add_optional_dep(deps, item.path);
        }
    }
}

fn add_resource_deps(root: &Path, deps: &mut BTreeMap<String, CacheDependency>) {
    let resource_dir = root.join("resource");
    let Ok(entries) = std::fs::read_dir(resource_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("csv") {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|file_name| file_name.to_str()) else {
            continue;
        };
        add_optional_dep(deps, format!("resource/{file_name}"));
    }
}

fn session_validation(session: &mut WorkspaceSession) -> DiagnosticReport {
    if let Some(report) = &session.validation {
        return report.clone();
    }
    let start = Instant::now();
    let reference_report = session_reference_report(session);
    let report = core_validate_workspace_with_reference_report(
        &session.workspace,
        &mut session.token_cache,
        &reference_report,
    );
    perf_log("validation.full", start);
    perf_log_token_stats(&session.token_cache);
    session.validation = Some(report.clone());
    report
}

fn session_completion_index(session: &mut WorkspaceSession) -> &Vec<CompletionItem> {
    if session.completion_index.as_ref().is_some_and(|items| {
        items.is_empty() && !workspace_completion_sources_empty(&session.workspace)
    }) {
        let start = Instant::now();
        let items = build_completion_index(&session.workspace);
        perf_log("completion.index", start);
        session.completion_index = Some(items);
    }
    if session.completion_index.is_none() {
        let items = match workspace_content_fingerprint(session) {
            Ok(fingerprint) => {
                let cache = CacheStore::new(session.root.clone());
                let key = CacheKey::new("completion_index", &fingerprint);
                let read_start = Instant::now();
                if let Some(items) = cache.read::<Vec<CompletionItem>>(&key).unwrap_or(None) {
                    perf_log("cache.read", read_start);
                    if !items.is_empty() || workspace_completion_sources_empty(&session.workspace) {
                        items
                    } else {
                        let start = Instant::now();
                        let rebuilt = build_completion_index(&session.workspace);
                        perf_log("completion.index", start);
                        let write_start = Instant::now();
                        let _ = cache.write(&key, &rebuilt);
                        perf_log("cache.write", write_start);
                        rebuilt
                    }
                } else {
                    perf_log("cache.read", read_start);
                    let start = Instant::now();
                    let items = build_completion_index(&session.workspace);
                    perf_log("completion.index", start);
                    let write_start = Instant::now();
                    let _ = cache.write(&key, &items);
                    perf_log("cache.write", write_start);
                    items
                }
            }
            Err(err) => {
                eprintln!("lokate cache fingerprint error: {err}");
                build_completion_index(&session.workspace)
            }
        };
        session.completion_index = Some(items);
    }
    session
        .completion_index
        .as_ref()
        .expect("completion index initialized")
}

fn workspace_completion_sources_empty(ws: &Workspace) -> bool {
    ws.tables.values().all(|table| table.order.is_empty()) && ws.json_sources.is_empty()
}

fn session_json_path_index(session: &mut WorkspaceSession) -> JsonPathIndex {
    if let Some(index) = &session.json_path_index {
        return index.clone();
    }
    let fingerprint = match workspace_content_fingerprint(session) {
        Ok(fingerprint) => fingerprint,
        Err(err) => {
            eprintln!("lokate cache fingerprint error: {err}");
            return build_json_path_index(&session.workspace);
        }
    };
    let cache = CacheStore::new(session.root.clone());
    let key = CacheKey::new("json_path_index", &fingerprint);
    let read_start = Instant::now();
    if let Some(index) = cache.read::<JsonPathIndex>(&key).unwrap_or(None) {
        perf_log("cache.read", read_start);
        session.json_path_index = Some(index.clone());
        return index;
    }
    perf_log("cache.read", read_start);

    let index = build_json_path_index(&session.workspace);
    let write_start = Instant::now();
    let _ = cache.write(&key, &index);
    perf_log("cache.write", write_start);
    session.json_path_index = Some(index.clone());
    index
}

fn session_reference_report(session: &mut WorkspaceSession) -> ReferenceReport {
    if let Some(report) = &session.reference_report {
        return report.clone();
    }
    let fingerprint = match workspace_content_fingerprint(session) {
        Ok(fingerprint) => fingerprint,
        Err(err) => {
            eprintln!("lokate cache fingerprint error: {err}");
            return build_reference_report_with_tokens(
                &session.workspace,
                &mut session.token_cache,
            );
        }
    };
    let cache = CacheStore::new(session.root.clone());
    let key = CacheKey::new("reference_graph", &fingerprint);
    let read_start = Instant::now();
    if let Some(report) = cache.read::<ReferenceReport>(&key).unwrap_or(None) {
        perf_log("cache.read", read_start);
        session.reference_report = Some(report.clone());
        return report;
    }
    perf_log("cache.read", read_start);

    let start = Instant::now();
    let report = build_reference_report_with_tokens(&session.workspace, &mut session.token_cache);
    perf_log("references.graph", start);
    perf_log_token_stats(&session.token_cache);
    let write_start = Instant::now();
    let _ = cache.write(&key, &report);
    perf_log("cache.write", write_start);
    session.reference_report = Some(report.clone());
    report
}

fn session_history_index(session: &mut WorkspaceSession) -> Result<HistoryIndex, String> {
    let fingerprint = history_fingerprint(&session.root)?;
    if let (Some(index), Some(existing_fingerprint)) =
        (&session.history_index, &session.history_fingerprint)
    {
        if existing_fingerprint == &fingerprint {
            return Ok(index.clone());
        }
    }
    if let Some(index) = &session.history_index {
        if session.history_fingerprint.as_ref() == Some(&fingerprint) {
            return Ok(index.clone());
        }
    }
    let cache = CacheStore::new(session.root.clone());
    let key = CacheKey::new("history_index", &fingerprint);
    let read_start = Instant::now();
    if let Some(index) = cache.read::<HistoryIndex>(&key).unwrap_or(None) {
        perf_log("cache.read", read_start);
        session.history_fingerprint = Some(fingerprint);
        session.history_index = Some(index.clone());
        return Ok(index.clone());
    }
    perf_log("cache.read", read_start);

    let index = build_history_index(&session.root)?;
    let write_start = Instant::now();
    let _ = cache.write(&key, &index);
    perf_log("cache.write", write_start);
    session.history_fingerprint = Some(fingerprint);
    session.history_index = Some(index.clone());
    Ok(index)
}

fn session_current_content_index(
    session: &mut WorkspaceSession,
) -> Result<WorkspaceContentIndex, String> {
    if let Some(index) = &session.current_content_index {
        return Ok(index.clone());
    }
    let start = Instant::now();
    let index = build_content_index(&session.workspace);
    perf_log("changes.index", start);
    session.current_content_index = Some(index.clone());
    Ok(index)
}

fn session_baseline_content_index(
    session: &mut WorkspaceSession,
) -> Result<Option<WorkspaceContentIndex>, String> {
    let path = content_index_path(&session.root);
    let snapshot = file_snapshot(&path)?;
    if session.baseline_content_snapshot.as_ref() == Some(&snapshot) {
        return Ok(session.baseline_content_index.clone());
    }
    let index = read_content_index(&session.root).map_err(|err| err.to_string())?;
    session.baseline_content_snapshot = Some(snapshot);
    session.baseline_content_index = index.clone();
    Ok(index)
}

fn build_json_path_index(ws: &Workspace) -> JsonPathIndex {
    let mut index = JsonPathIndex::default();
    for (file, value) in &ws.json_sources {
        let text = serde_json::to_string_pretty(value).unwrap_or_default();
        let mut entries = Vec::new();
        collect_json_path_entries(value, Vec::new(), &text, &mut entries);
        index.files.insert(file.clone(), entries);
    }
    index
}

fn collect_json_path_entries(
    value: &Value,
    path: Vec<String>,
    text: &str,
    entries: &mut Vec<JsonPathEntry>,
) {
    if !path.is_empty() {
        let (line, column) = find_pretty_json_path_position(text, &path)
            .map(|position| (Some(position.0), Some(position.1)))
            .unwrap_or((None, None));
        entries.push(JsonPathEntry {
            path: path.clone(),
            path_text: path.join("."),
            value_type: json_value_type(value).to_string(),
            scalar_preview: json_path_preview_value(value),
            line,
            column,
        });
    }

    match value {
        Value::Object(map) => {
            for (key, child) in map {
                if key == "$namespace" {
                    continue;
                }
                let mut next = path.clone();
                next.push(key.clone());
                collect_json_path_entries(child, next, text, entries);
            }
        }
        Value::Array(values) => {
            for (index, child) in values.iter().enumerate() {
                let mut next = path.clone();
                next.push(index.to_string());
                collect_json_path_entries(child, next, text, entries);
            }
        }
        _ => {}
    }
}

fn find_pretty_json_path_position(text: &str, path: &[String]) -> Option<(usize, usize)> {
    if path.is_empty() {
        return Some((1, 0));
    }
    let lines = text.lines().collect::<Vec<_>>();
    let mut start_line = 0usize;
    let mut found = None::<(usize, usize)>;

    for (depth, part) in path.iter().enumerate() {
        let indent_len = (depth + 1) * 2;
        found = None;
        if let Ok(target_index) = part.parse::<usize>() {
            let mut seen = 0usize;
            for (line_index, line) in lines.iter().enumerate().skip(start_line) {
                let leading = leading_spaces(line);
                if leading < indent_len && line_index > start_line {
                    break;
                }
                let trimmed = line.trim_start();
                if leading == indent_len && !trimmed.starts_with(']') && !trimmed.starts_with('}') {
                    if seen == target_index {
                        found = Some((line_index, leading));
                        break;
                    }
                    seen += 1;
                }
            }
        } else {
            let quoted = serde_json::to_string(part).ok()?;
            let key_prefix = format!("{quoted}:");
            for (line_index, line) in lines.iter().enumerate().skip(start_line) {
                let leading = leading_spaces(line);
                if leading < indent_len && line_index > start_line {
                    break;
                }
                if leading == indent_len && line[leading..].starts_with(&key_prefix) {
                    found = Some((line_index, leading));
                    break;
                }
            }
        }
        let (line_index, column) = found?;
        start_line = line_index + 1;
        found = Some((line_index, column));
    }

    found.map(|(line, column)| (line + 1, column))
}

fn leading_spaces(value: &str) -> usize {
    value.bytes().take_while(|byte| *byte == b' ').count()
}

fn json_value_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn json_path_preview_value(value: &Value) -> String {
    match value {
        Value::Array(values) => format!("{} item(s)", values.len()),
        Value::Object(map) => format!("{} field(s)", map.len()),
        _ => json_preview_value(value),
    }
}

fn history_cache_dependencies() -> Vec<CacheDependency> {
    vec![CacheDependency::optional(".lokate/history/state.json")]
}

fn history_fingerprint(root: &Path) -> Result<WorkspaceFingerprint, String> {
    fingerprint_files(root, history_cache_dependencies()).map_err(|err| err.to_string())
}

fn build_history_index(root: &Path) -> Result<HistoryIndex, String> {
    if !root
        .join(".lokate")
        .join("history")
        .join("state.json")
        .exists()
    {
        return Ok(HistoryIndex::default());
    }
    let state = read_history_state(root).map_err(|err| err.to_string())?;
    let mut index = HistoryIndex {
        initialized: true,
        ..HistoryIndex::default()
    };
    for entry in state.entries {
        let revisions = entry
            .language_revisions
            .into_iter()
            .map(|(language, revision)| (language, revision.translated_from_source_revision))
            .collect::<BTreeMap<_, _>>();
        let indexed = HistoryIndexEntry {
            table: entry.table.clone(),
            key: entry.key.clone(),
            id: entry.id,
            entry_uid: entry.entry_uid.clone(),
            source_revision: entry.source_revision,
            translated_from_source_revisions: revisions,
        };
        index.entries_by_table_key.insert(
            format!("{}#{}", entry.table, entry.key),
            indexed.entry_uid.clone(),
        );
        index
            .entries_by_uid
            .insert(indexed.entry_uid.clone(), indexed);
    }
    Ok(index)
}

fn stale_report_from_history_index(session: &mut WorkspaceSession) -> Result<StaleReport, String> {
    let index = session_history_index(session)?;
    if !index.initialized {
        return Ok(StaleReport {
            initialized: false,
            ..StaleReport::default()
        });
    }

    let mut report = StaleReport {
        initialized: true,
        ..StaleReport::default()
    };
    for table in session
        .workspace
        .tables
        .values()
        .filter(|table| table.is_translator)
    {
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let uid = entry_uid_for_table(table, entry);
            let table_key = format!("{}#{}", table.key, entry.key);
            let tracked = index.entries_by_uid.get(&uid).or_else(|| {
                index
                    .entries_by_table_key
                    .get(&table_key)
                    .and_then(|tracked_uid| index.entries_by_uid.get(tracked_uid))
            });
            let current_source_revision =
                source_revision_for_entry(&session.workspace, table, entry);
            for language in &session.workspace.languages {
                if language == &session.workspace.source_language {
                    continue;
                }
                let current_value = entry.values.get(language).cloned().unwrap_or_default();
                let translated_from_source_revision = tracked
                    .and_then(|entry| entry.translated_from_source_revisions.get(language))
                    .cloned()
                    .unwrap_or_default();
                if current_value.trim().is_empty() {
                    report.missing.push(StaleCell {
                        table: table.key.clone(),
                        key: entry.key.clone(),
                        language: language.clone(),
                        entry_uid: uid.clone(),
                        current_source_revision: current_source_revision.clone(),
                        translated_from_source_revision,
                        current_value,
                        reason: "missing_translation".to_string(),
                    });
                } else if translated_from_source_revision != current_source_revision {
                    report.stale.push(StaleCell {
                        table: table.key.clone(),
                        key: entry.key.clone(),
                        language: language.clone(),
                        entry_uid: uid.clone(),
                        current_source_revision: current_source_revision.clone(),
                        translated_from_source_revision,
                        current_value,
                        reason: "source_changed".to_string(),
                    });
                } else {
                    report.up_to_date += 1;
                }
            }
        }
    }
    Ok(report)
}

fn session_stale_report(session: &mut WorkspaceSession) -> Result<StaleReport, String> {
    let history_fingerprint = history_fingerprint(&session.root)?;
    let workspace_fingerprint = workspace_content_fingerprint(session)?;
    let cache = CacheStore::new(session.root.clone());
    let key = CacheKey::with_options(
        "stale_report",
        &workspace_fingerprint,
        &history_fingerprint.hash,
    );
    let read_start = Instant::now();
    if let Some(report) = cache.read::<StaleReport>(&key).unwrap_or(None) {
        perf_log("cache.read", read_start);
        return Ok(report);
    }
    perf_log("cache.read", read_start);

    let report = stale_report_from_history_index(session)?;
    let write_start = Instant::now();
    let _ = cache.write(&key, &report);
    perf_log("cache.write", write_start);
    Ok(report)
}

fn build_completion_index(ws: &Workspace) -> Vec<CompletionItem> {
    let mut items = Vec::new();
    for table in ws.tables.values() {
        for key in &table.order {
            let value = format!("[{}#{}]", table.key, key);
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

    for (file, json) in &ws.json_sources {
        flatten_json_paths(file, json, Vec::new(), "", &mut items);
    }

    items.sort_by(|a, b| a.label.cmp(&b.label));
    items
}

fn filter_completion_items(
    items: &[CompletionItem],
    query: Option<&str>,
    limit: Option<usize>,
) -> Vec<CompletionItem> {
    let query = query.unwrap_or_default().to_lowercase();
    let limit = limit.unwrap_or(usize::MAX);
    if query.is_empty() {
        return items.iter().take(limit).cloned().collect();
    }
    items
        .iter()
        .filter(|item| {
            item.value.to_lowercase().contains(&query)
                || item.label.to_lowercase().contains(&query)
                || item.preview.to_lowercase().contains(&query)
        })
        .take(limit)
        .cloned()
        .collect()
}

fn cached_sprite_catalog(root: &Path) -> Result<Vec<SpriteEntry>, String> {
    let deps = sprite_cache_dependencies(root)?;
    if deps.is_empty() && !root.join("sprites").exists() {
        return Ok(Vec::new());
    }
    let fingerprint = fingerprint_files(root, deps).map_err(|err| err.to_string())?;
    let cache = CacheStore::new(root.to_path_buf());
    let key = CacheKey::new("sprite_catalog", &fingerprint);
    let read_start = Instant::now();
    if let Some(sprites) = cache.read::<Vec<SpriteEntry>>(&key).unwrap_or(None) {
        perf_log("cache.read", read_start);
        return Ok(sprites);
    }
    perf_log("cache.read", read_start);

    let sprites = build_sprite_catalog(root)?;
    let write_start = Instant::now();
    let _ = cache.write(&key, &sprites);
    perf_log("cache.write", write_start);
    Ok(sprites)
}

fn sprite_cache_dependencies(root: &Path) -> Result<Vec<CacheDependency>, String> {
    let mut deps = BTreeMap::<String, CacheDependency>::new();
    let paths = sprite_catalog_dependency_paths(root).map_err(|error| error.to_string())?;
    for path in paths {
        add_optional_dep(&mut deps, path.to_string_lossy());
    }
    Ok(deps.into_values().collect())
}

fn build_sprite_catalog(root: &Path) -> Result<Vec<SpriteEntry>, String> {
    core_load_sprite_catalog(root).map_err(|err| err.to_string())
}

fn normalize_workspace_root(path: &str) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path))
}

fn now_stamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .to_string()
}

fn perf_log(label: &str, start: Instant) {
    if std::env::var("LOKATE_PERF_LOG").ok().as_deref() == Some("1") {
        eprintln!("lokate_perf {label} {}ms", start.elapsed().as_millis());
    }
}

fn perf_log_token_stats(token_cache: &TextTokenCache) {
    if std::env::var("LOKATE_PERF_LOG").ok().as_deref() == Some("1") {
        let stats = token_cache.stats();
        eprintln!("lokate_perf tokens.hit {}", stats.hits);
        eprintln!("lokate_perf tokens.miss {}", stats.misses);
        eprintln!("lokate_perf tokens.unique {}", stats.unique_texts);
        eprintln!("lokate_perf tokens.locations {}", stats.locations);
    }
}

#[tauri::command]
fn create_starter_workspace(
    parent: String,
    name: String,
) -> Result<CreateStarterWorkspaceResult, String> {
    let result =
        core_create_starter_workspace(Path::new(&parent), &name).map_err(|err| err.to_string())?;
    Ok(CreateStarterWorkspaceResult {
        path: result.path.display().to_string(),
    })
}

#[tauri::command]
fn create_workspace_gitignore(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<String, String> {
    with_workspace(&state, &path, |session| {
        core_create_lokate_gitignore(&session.root)
            .map(|created| created.display().to_string())
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    "The .lokate/.gitignore file already exists. Lokate left it unchanged. Reopen the workspace to check its current rules.".to_string()
                } else {
                    format!("Could not create .lokate/.gitignore: {error}")
                }
            })
    })
}

#[tauri::command]
fn open_workspace(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<OpenWorkspaceResult, String> {
    ensure_workspace_can_open(&state, &path)?;
    with_workspace(&state, &path, workspace_result)
}

#[tauri::command]
fn refresh_workspace(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<OpenWorkspaceResult, String> {
    refresh_workspace_inner(&state, &path)
}

#[tauri::command]
fn refresh_table(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    target_language: Option<String>,
) -> Result<Vec<RowSummary>, String> {
    refresh_table_inner(&state, &path, &table, target_language.as_deref())
}

#[tauri::command]
fn create_table(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: CreateTableRequest,
) -> Result<CreateTableCommandResult, String> {
    let workspace = workspace_for_mutation(&state, &path)?;
    let table = core_create_table(&workspace, table).map_err(|error| error.to_string())?;
    refresh_session(&state, &path, RefreshScope::All);
    let workspace = with_workspace(&state, &path, workspace_result)?;
    Ok(CreateTableCommandResult { workspace, table })
}

#[tauri::command]
fn validate_workspace(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<DiagnosticReport, String> {
    with_workspace(&state, &path, |session| Ok(session_validation(session)))
}

#[tauri::command]
fn list_rows(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    target_language: Option<String>,
) -> Result<Vec<RowSummary>, String> {
    with_workspace(&state, &path, |session| {
        session
            .workspace
            .list_rows(&table, target_language.as_deref())
            .map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn get_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
) -> Result<RowDetail, String> {
    with_workspace(&state, &path, |session| {
        session
            .workspace
            .get_row(&table, &key)
            .map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn get_rows(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    items: Vec<RowLookup>,
) -> Result<Vec<RowLookupResult>, String> {
    with_workspace(&state, &path, |session| {
        Ok(items
            .into_iter()
            .map(
                |item| match session.workspace.get_row(&item.table, &item.key) {
                    Ok(row) => RowLookupResult {
                        table: item.table,
                        key: item.key,
                        row: Some(row),
                        error: None,
                    },
                    Err(err) => RowLookupResult {
                        table: item.table,
                        key: item.key,
                        row: None,
                        error: Some(err.to_string()),
                    },
                },
            )
            .collect())
    })
}

#[tauri::command]
fn inspect_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    language: String,
    workflow_language: String,
    preview_table: Option<String>,
    draft: Option<String>,
) -> Result<InspectRowResult, String> {
    with_workspace(&state, &path, |session| {
        let row = session
            .workspace
            .get_row(&table, &key)
            .map_err(|err| err.to_string())?;
        let preview_table = preview_table.unwrap_or_else(|| table.clone());
        let preview = match core_preview_row_with_tokens(
            &session.workspace,
            &mut session.token_cache,
            &preview_table,
            &key,
            &language,
            draft.as_deref(),
        ) {
            Ok(preview) => preview,
            Err(err) if preview_table != table => core_preview_row_with_tokens(
                &session.workspace,
                &mut session.token_cache,
                &table,
                &key,
                &language,
                draft.as_deref(),
            )
            .map_err(|fallback_err| format!("{err}; fallback failed: {fallback_err}"))?,
            Err(err) => return Err(err.to_string()),
        };
        let reference_report = session_reference_report(session);
        let refs = key_reference_report_from_report(&reference_report, &table, &key);
        let workflow = LokateDb::open(&session.root)
            .map_err(|err| err.to_string())?
            .get_row_workflow(&table, &key, &workflow_language)
            .map_err(|err| err.to_string())?;
        perf_log_token_stats(&session.token_cache);
        Ok(InspectRowResult {
            row,
            workflow,
            preview,
            refs,
        })
    })
}

#[tauri::command]
fn preview_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    language: String,
    draft: Option<String>,
) -> Result<PreviewResult, String> {
    with_workspace(&state, &path, |session| {
        let result = core_preview_row_with_tokens(
            &session.workspace,
            &mut session.token_cache,
            &table,
            &key,
            &language,
            draft.as_deref(),
        )
        .map_err(|err| err.to_string());
        perf_log_token_stats(&session.token_cache);
        result
    })
}

#[tauri::command]
fn resolve_preview(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    language: String,
    value: String,
) -> Result<String, String> {
    with_workspace(&state, &path, |session| {
        let value = core_resolve_value_with_tokens(
            &session.workspace,
            &mut session.token_cache,
            &table,
            &value,
            &language,
        );
        perf_log_token_stats(&session.token_cache);
        Ok(value)
    })
}

#[tauri::command]
fn analyze_refs(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<ReferenceReport, String> {
    with_workspace(&state, &path, |session| {
        Ok(session_reference_report(session))
    })
}

#[tauri::command]
fn key_refs(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
) -> Result<KeyReferenceReport, String> {
    with_workspace(&state, &path, |session| {
        let reference_report = session_reference_report(session);
        Ok(key_reference_report_from_report(
            &reference_report,
            &table,
            &key,
        ))
    })
}

#[tauri::command]
fn json_files(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<Vec<JsonFileEntry>, String> {
    with_workspace(&state, &path, |session| {
        let path_index = session_json_path_index(session);
        let mut files = Vec::new();
        for reference in &session.workspace.refs {
            let value = session
                .workspace
                .json_sources
                .get(&reference.key)
                .cloned()
                .unwrap_or(Value::Null);
            files.push(JsonFileEntry {
                key: reference.key.clone(),
                path: reference.path.clone(),
                value,
                paths: path_index
                    .files
                    .get(&reference.key)
                    .cloned()
                    .unwrap_or_default(),
            });
        }
        Ok(files)
    })
}

#[tauri::command]
fn save_json_file(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    key: String,
    value: Value,
) -> Result<String, String> {
    ensure_workspace_writable(&state, &path)?;
    let (root, relative_path, before) = with_workspace(&state, &path, |session| {
        let reference = session
            .workspace
            .refs
            .iter()
            .find(|reference| reference.key == key)
            .ok_or_else(|| format!("json reference {key} not found"))?;
        let before = session
            .workspace
            .json_sources
            .get(&key)
            .cloned()
            .unwrap_or(Value::Null);
        Ok((session.root.clone(), reference.path.clone(), before))
    })?;
    let full_path = root.join(relative_path);
    let backup = backup_plain_file(&root, &full_path)?;
    let bytes = serde_json::to_vec_pretty(&value).map_err(|err| err.to_string())?;
    atomic_write(&full_path, &bytes).map_err(|err| err.to_string())?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Save JSON {key}"),
            "json",
            vec![UndoChange::JsonFile {
                label: format!("JSON {key}"),
                relative_path: full_path
                    .strip_prefix(&root)
                    .unwrap_or(&full_path)
                    .to_string_lossy()
                    .replace('\\', "/"),
                before,
                after: value,
            }],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Json);
    Ok(backup)
}

#[tauri::command]
fn save_styles(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    styles: BTreeMap<String, StyleEntry>,
) -> Result<String, String> {
    ensure_workspace_writable(&state, &path)?;
    let before = with_workspace(&state, &path, |session| {
        serde_json::to_value(&session.workspace.styles).map_err(|err| err.to_string())
    })?;
    let root = PathBuf::from(&path);
    let full_path = root.join("style.json");
    let backup = backup_plain_file(&root, &full_path)?;
    let bytes = serde_json::to_vec_pretty(&styles).map_err(|err| err.to_string())?;
    atomic_write(&full_path, &bytes).map_err(|err| err.to_string())?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            "Save styles",
            "styles",
            vec![UndoChange::JsonFile {
                label: "Styles".to_string(),
                relative_path: "style.json".to_string(),
                before,
                after: serde_json::to_value(&styles).map_err(|err| err.to_string())?,
            }],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Styles);
    Ok(backup)
}

#[tauri::command]
fn completion_items(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    query: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<CompletionItem>, String> {
    with_workspace(&state, &path, |session| {
        let items = session_completion_index(session);
        Ok(filter_completion_items(items, query.as_deref(), limit))
    })
}

#[tauri::command]
fn sprite_catalog(path: String) -> Result<Vec<SpriteEntry>, String> {
    cached_sprite_catalog(&normalize_workspace_root(&path))
}

#[tauri::command]
fn reference_aliases(path: String) -> Result<Vec<ReferenceAlias>, String> {
    read_reference_aliases(&normalize_workspace_root(&path))
}

#[tauri::command]
fn save_reference_aliases(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    aliases: Vec<ReferenceAlias>,
) -> Result<String, String> {
    ensure_workspace_writable(&state, &path)?;
    let root = normalize_workspace_root(&path);
    let alias_path = reference_aliases_path(&root);
    let before = std::fs::read_to_string(&alias_path).unwrap_or_default();
    let normalized = aliases
        .into_iter()
        .map(normalize_reference_alias)
        .filter(|alias| !alias.shortcut.is_empty() && !alias.value.is_empty())
        .collect::<Vec<_>>();
    let bytes = reference_aliases_to_csv(&normalized)?;
    let backup = backup_plain_file(&root, &alias_path)?;
    atomic_write(&alias_path, &bytes).map_err(|err| err.to_string())?;
    let after = String::from_utf8(bytes).map_err(|err| err.to_string())?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            "Save aliases",
            "aliases",
            vec![UndoChange::TextFile {
                label: "Reference aliases".to_string(),
                relative_path: "alias.csv".to_string(),
                before,
                after,
            }],
        ),
    )?;
    Ok(backup)
}

#[tauri::command]
fn undo_status(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<UndoStatus, String> {
    undo_status_for(&state, &path)
}

#[tauri::command]
fn undo_history(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    limit: Option<usize>,
) -> Result<UndoHistoryResult, String> {
    let root = normalize_workspace_root(&path);
    let sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
    let session = sessions.get(&root).cloned().unwrap_or_default();
    let limit = limit.unwrap_or(30).min(200);
    let mut items = Vec::new();
    for transaction in session.undo_stack.iter().rev().take(limit) {
        items.push(UndoHistoryItem {
            state: "undoable".to_string(),
            transaction: undo_transaction_summary(transaction),
        });
    }
    for transaction in session
        .redo_stack
        .iter()
        .rev()
        .take(limit.saturating_sub(items.len()))
    {
        items.push(UndoHistoryItem {
            state: "redoable".to_string(),
            transaction: undo_transaction_summary(transaction),
        });
    }
    Ok(UndoHistoryResult { items })
}

#[tauri::command]
fn undo_begin_group(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    label: String,
    origin: Option<String>,
) -> Result<UndoStatus, String> {
    ensure_workspace_writable(&state, &path)?;
    let root = normalize_workspace_root(&path);
    {
        let mut sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
        let session = sessions.entry(root).or_default();
        if session.active_group.is_some() {
            return Err("An undo group is already active.".to_string());
        }
        session.active_group = Some(UndoGroup {
            id: new_undo_id(),
            label: label.trim().to_string(),
            origin: origin.unwrap_or_else(|| "manual".to_string()),
            occurred_at: now_stamp(),
            changes: Vec::new(),
        });
    }
    undo_status_for(&state, &path)
}

#[tauri::command]
fn undo_end_group(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<UndoStatus, String> {
    ensure_workspace_writable(&state, &path)?;
    let root = normalize_workspace_root(&path);
    let mut had_group = false;
    {
        let mut sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
        let session = sessions.entry(root).or_default();
        if let Some(group) = session.active_group.take() {
            had_group = true;
            let changes = compact_undo_changes(group.changes);
            if !changes.is_empty() {
                session.undo_stack.push(UndoTransaction {
                    id: group.id,
                    label: group.label,
                    origin: group.origin,
                    occurred_at: group.occurred_at,
                    changes,
                });
                session.redo_stack.clear();
                trim_undo_stack(&mut session.undo_stack);
            }
        }
    }
    let _ = had_group;
    undo_status_for(&state, &path)
}

#[tauri::command]
fn undo_cancel_group(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<UndoStatus, String> {
    ensure_workspace_writable(&state, &path)?;
    let root = normalize_workspace_root(&path);
    {
        let mut sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
        if let Some(session) = sessions.get_mut(&root) {
            session.active_group = None;
        }
    }
    undo_status_for(&state, &path)
}

#[tauri::command]
fn undo_last(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<UndoCommandResult, String> {
    ensure_workspace_writable(&state, &path)?;
    let root = normalize_workspace_root(&path);
    let transaction = {
        let sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
        sessions
            .get(&root)
            .and_then(|session| session.undo_stack.last())
            .cloned()
            .ok_or_else(|| "Nothing to undo.".to_string())?
    };
    apply_undo_transaction(&state, &path, &transaction, UndoDirection::Undo)?;
    {
        let mut sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
        let session = sessions.entry(root).or_default();
        let Some(popped) = session.undo_stack.pop() else {
            return Err("Undo stack changed before the operation completed.".to_string());
        };
        if popped.id != transaction.id {
            session.undo_stack.push(popped);
            return Err("Undo stack changed before the operation completed.".to_string());
        }
        session.redo_stack.push(transaction.clone());
    }
    Ok(UndoCommandResult {
        action: "undo".to_string(),
        transaction: undo_transaction_summary(&transaction),
        status: undo_status_for(&state, &path)?,
    })
}

#[tauri::command]
fn redo_last(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<UndoCommandResult, String> {
    ensure_workspace_writable(&state, &path)?;
    let root = normalize_workspace_root(&path);
    let transaction = {
        let sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
        sessions
            .get(&root)
            .and_then(|session| session.redo_stack.last())
            .cloned()
            .ok_or_else(|| "Nothing to redo.".to_string())?
    };
    apply_undo_transaction(&state, &path, &transaction, UndoDirection::Redo)?;
    {
        let mut sessions = state.undo_sessions.lock().map_err(|err| err.to_string())?;
        let session = sessions.entry(root).or_default();
        let Some(popped) = session.redo_stack.pop() else {
            return Err("Redo stack changed before the operation completed.".to_string());
        };
        if popped.id != transaction.id {
            session.redo_stack.push(popped);
            return Err("Redo stack changed before the operation completed.".to_string());
        }
        session.undo_stack.push(transaction.clone());
        trim_undo_stack(&mut session.undo_stack);
    }
    Ok(UndoCommandResult {
        action: "redo".to_string(),
        transaction: undo_transaction_summary(&transaction),
        status: undo_status_for(&state, &path)?,
    })
}

#[tauri::command]
fn generate_workspace(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    ignore_errors: Option<bool>,
) -> Result<GenerateResult, String> {
    ensure_workspace_writable(&state, &path)?;
    with_workspace(&state, &path, |session| {
        let validation = session_validation(session);
        let result = core_generate_workspace_with_validation_report(
            &session.workspace,
            ignore_errors.unwrap_or(false),
            &mut session.token_cache,
            &validation,
        )
        .map_err(|err| err.to_string());
        perf_log_token_stats(&session.token_cache);
        result
    })
}

#[tauri::command]
fn update_translator_cell(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    new_key: String,
    id: String,
    language: String,
    value: String,
) -> Result<String, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = require_undo_row_snapshot(&ws, &table, &key)?;
    let result =
        core_update_translator_row(&mut ws, &table, &key, &new_key, &id, &language, &value)
            .map_err(|err| err.to_string())?;
    let after = require_undo_row_snapshot(&ws, &table, &new_key)?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Edit {table}#{new_key}"),
            "manual",
            vec![undo_row_change(Some(before), Some(after))],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
}

#[tauri::command]
fn set_dynamic_keys(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    keys: Vec<String>,
    is_dynamic: bool,
) -> Result<usize, String> {
    let unique_keys = keys.into_iter().collect::<BTreeSet<_>>();
    if unique_keys.is_empty() {
        return Err("at least one key is required".to_string());
    }
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = unique_keys
        .iter()
        .map(|key| require_undo_row_snapshot(&ws, &table, key))
        .collect::<Result<Vec<_>, _>>()?;
    let keys = unique_keys.into_iter().collect::<Vec<_>>();
    core_set_translator_rows_dynamic(&mut ws, &table, &keys, is_dynamic)
        .map_err(|err| err.to_string())?;
    let after = keys
        .iter()
        .map(|key| require_undo_row_snapshot(&ws, &table, key))
        .collect::<Result<Vec<_>, _>>()?;
    let changed = before
        .iter()
        .zip(&after)
        .filter(|(left, right)| !undo_row_snapshots_equal(Some(left), Some(right)))
        .count();
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            if keys.len() == 1 {
                format!(
                    "{} dynamic localization for {}#{}",
                    if is_dynamic { "Enable" } else { "Disable" },
                    table,
                    keys[0]
                )
            } else {
                format!(
                    "{} dynamic localization for {} keys",
                    if is_dynamic { "Enable" } else { "Disable" },
                    keys.len()
                )
            },
            "dynamic_keys",
            before
                .into_iter()
                .zip(after)
                .map(|(before, after)| undo_row_change(Some(before), Some(after)))
                .collect(),
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(changed)
}

#[tauri::command]
fn set_link_keys(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    keys: Vec<String>,
    is_link: bool,
) -> Result<usize, String> {
    let unique_keys = keys.into_iter().collect::<BTreeSet<_>>();
    if unique_keys.is_empty() {
        return Err("at least one key is required".to_string());
    }
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = unique_keys
        .iter()
        .map(|key| require_undo_row_snapshot(&ws, &table, key))
        .collect::<Result<Vec<_>, _>>()?;
    let keys = unique_keys.into_iter().collect::<Vec<_>>();
    core_set_translator_rows_link(&mut ws, &table, &keys, is_link)
        .map_err(|err| err.to_string())?;
    let after = keys
        .iter()
        .map(|key| require_undo_row_snapshot(&ws, &table, key))
        .collect::<Result<Vec<_>, _>>()?;
    let changed = before
        .iter()
        .zip(&after)
        .filter(|(left, right)| !undo_row_snapshots_equal(Some(left), Some(right)))
        .count();
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            if keys.len() == 1 {
                format!(
                    "{} link target for {}#{}",
                    if is_link { "Enable" } else { "Disable" },
                    table,
                    keys[0]
                )
            } else {
                format!(
                    "{} link targets for {} keys",
                    if is_link { "Enable" } else { "Disable" },
                    keys.len()
                )
            },
            "link_keys",
            before
                .into_iter()
                .zip(after)
                .map(|(before, after)| undo_row_change(Some(before), Some(after)))
                .collect(),
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(changed)
}

#[tauri::command]
fn update_format_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    new_key: String,
    value: String,
) -> Result<String, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = require_undo_row_snapshot(&ws, &table, &key)?;
    let result = core_update_format_row(&mut ws, &table, &key, &new_key, &value)
        .map_err(|err| err.to_string())?;
    let after = require_undo_row_snapshot(&ws, &table, &new_key)?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Edit {table}#{new_key}"),
            "manual",
            vec![undo_row_change(Some(before), Some(after))],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
}

#[tauri::command]
fn create_translator_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    id: String,
    language: String,
    value: String,
) -> Result<String, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = undo_row_snapshot(&ws, &table, &key)?;
    let result = core_create_translator_row(&mut ws, &table, &key, &id, &language, &value)
        .map_err(|err| err.to_string())?;
    let after = require_undo_row_snapshot(&ws, &table, &key)?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Create {table}#{key}"),
            "manual",
            vec![undo_row_change(before, Some(after))],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
}

#[tauri::command]
fn create_format_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    value: String,
) -> Result<String, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = undo_row_snapshot(&ws, &table, &key)?;
    let result =
        core_create_format_row(&mut ws, &table, &key, &value).map_err(|err| err.to_string())?;
    let after = require_undo_row_snapshot(&ws, &table, &key)?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Create {table}#{key}"),
            "manual",
            vec![undo_row_change(before, Some(after))],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
}

#[tauri::command]
fn delete_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
) -> Result<String, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = require_undo_row_snapshot(&ws, &table, &key)?;
    let result = core_delete_row(&mut ws, &table, &key).map_err(|err| err.to_string())?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Delete {table}#{key}"),
            "manual",
            vec![undo_row_change(Some(before), None)],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
}

#[tauri::command]
fn duplicate_row(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    new_key: String,
) -> Result<String, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let before = undo_row_snapshot(&ws, &table, &new_key)?;
    let result =
        core_duplicate_row(&mut ws, &table, &key, &new_key).map_err(|err| err.to_string())?;
    let after = require_undo_row_snapshot(&ws, &table, &new_key)?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Duplicate {table}#{new_key}"),
            "duplicate",
            vec![undo_row_change(before, Some(after))],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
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

fn configured_external_csv_path(root: &Path, relative_path: &str) -> Result<PathBuf, String> {
    let relative = Path::new(relative_path);
    if relative
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.eq_ignore_ascii_case("csv"))
        != Some(true)
    {
        return Err(format!("{} is not a CSV source file.", relative_path));
    }
    let canonical_root = std::fs::canonicalize(root)
        .map_err(|err| format!("Could not resolve workspace {}: {err}", root.display()))?;
    let full_path = std::fs::canonicalize(root.join(relative))
        .map_err(|err| format!("Could not open {}: {err}", relative_path))?;
    if !full_path.starts_with(&canonical_root) {
        return Err(format!(
            "Refusing to open CSV outside workspace: {}",
            full_path.display()
        ));
    }
    if !full_path.is_file() {
        return Err(format!("CSV source is not a file: {}", full_path.display()));
    }
    Ok(full_path)
}

fn launch_external_csv(root: &Path, edit: &ExternalCsvEditSession) -> Result<(), String> {
    let full_path = configured_external_csv_path(root, &edit.relative_path)?;
    tauri_plugin_opener::open_path(&full_path, None::<&str>)
        .map_err(|err| format!("Could not open {}: {err}", edit.relative_path))
}

#[tauri::command]
fn start_external_csv_edit(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
) -> Result<ExternalCsvEditSession, String> {
    ensure_workspace_writable(&state, &path)?;
    let root = normalize_workspace_root(&path);
    let edit = with_workspace(&state, &path, |session| {
        let summary = session
            .workspace
            .list_tables()
            .into_iter()
            .find(|candidate| candidate.key == table)
            .ok_or_else(|| format!("Table {table} was not found in this workspace."))?;
        if !summary.is_translator && !summary.is_format {
            return Err(format!(
                "Table {table} is not a Translation or Formats source."
            ));
        }
        let relative_path = summary
            .path
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| format!("Table {table} has no configured source CSV."))?;
        let full_path = configured_external_csv_path(&session.root, &relative_path)?;
        Ok(ExternalCsvEditSession {
            table: table.clone(),
            relative_path,
            file_name: full_path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("CSV source")
                .to_string(),
        })
    })?;
    launch_external_csv(&root, &edit)?;
    let mut edits = state
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())?;
    if edits.contains_key(&root) {
        return Err("An external CSV edit is already active for this workspace.".to_string());
    }
    edits.insert(root, edit.clone());
    Ok(edit)
}

#[tauri::command]
fn get_external_csv_edit(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<Option<ExternalCsvEditSession>, String> {
    let root = normalize_workspace_root(&path);
    state
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())
        .map(|edits| edits.get(&root).cloned())
}

#[tauri::command]
fn reopen_external_csv_edit(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<ExternalCsvEditSession, String> {
    let root = normalize_workspace_root(&path);
    let edit = state
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())?
        .get(&root)
        .cloned()
        .ok_or_else(|| "No external CSV edit is active for this workspace.".to_string())?;
    launch_external_csv(&root, &edit)?;
    Ok(edit)
}

#[tauri::command]
fn finish_external_csv_edit(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<ExternalCsvReloadResult, String> {
    finish_external_csv_edit_inner(&state, &path)
}

fn finish_external_csv_edit_inner(
    state: &WorkspaceSessionStore,
    path: &str,
) -> Result<ExternalCsvReloadResult, String> {
    let root = normalize_workspace_root(path);
    let edit = state
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())?
        .get(&root)
        .cloned()
        .ok_or_else(|| "No external CSV edit is active for this workspace.".to_string())?;
    let dependency_snapshot = workspace_dependency_snapshot(&root)?;
    let mut refreshed = load_workspace_session(root.clone(), dependency_snapshot)?;
    let workspace = workspace_result(&mut refreshed)?;
    state
        .sessions
        .lock()
        .map_err(|err| err.to_string())?
        .insert(root.clone(), refreshed);
    state
        .undo_sessions
        .lock()
        .map_err(|err| err.to_string())?
        .remove(&root);
    state
        .external_csv_edits
        .lock()
        .map_err(|err| err.to_string())?
        .remove(&root);
    Ok(ExternalCsvReloadResult {
        workspace,
        session: edit,
    })
}

#[tauri::command]
fn export_translator_package(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    language: String,
    out_dir: String,
) -> Result<ExportResult, String> {
    with_workspace(&state, &path, |session| {
        core_export_package(&session.workspace, &table, &language, out_dir)
            .map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn import_translator_package(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    package_dir: String,
) -> Result<ImportResult, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let result = core_import_package(&mut ws, package_dir).map_err(|err| err.to_string())?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
}

#[derive(Debug, Serialize, Deserialize)]
struct MergePackagesResult {
    imported: Vec<ImportResult>,
    skipped: Vec<String>,
}

#[tauri::command]
fn merge_translator_packages(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    packages_dir: String,
) -> Result<MergePackagesResult, String> {
    ensure_workspace_writable(&state, &path)?;
    let package_dirs =
        discover_package_dirs(Path::new(&packages_dir)).map_err(|err| err.to_string())?;
    let mut imported = Vec::new();
    let mut skipped = Vec::new();
    for package_dir in package_dirs {
        let mut ws = workspace_for_mutation(&state, &path)?;
        match core_import_preview(&ws, &package_dir) {
            Ok(preview)
                if preview.stale_sources.is_empty()
                    && preview.target_conflicts.is_empty()
                    && preview.unknown_keys.is_empty() =>
            {
                match core_import_package(&mut ws, &package_dir) {
                    Ok(result) => {
                        refresh_session(&state, &path, RefreshScope::Tables);
                        imported.push(result);
                    }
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
fn set_workflow(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    workflow: RowWorkflow,
) -> Result<(), String> {
    ensure_workspace_writable(&state, &path)?;
    let db = LokateDb::open(path).map_err(|err| err.to_string())?;
    db.set_row_workflow(&workflow)
        .map_err(|err| err.to_string())
}

#[tauri::command]
fn history_init(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<HistoryInitResult, String> {
    ensure_workspace_writable(&state, &path)?;
    let result = with_workspace(&state, &path, |session| {
        core_init_history(&session.workspace).map_err(|err| err.to_string())
    })?;
    refresh_session(&state, &path, RefreshScope::History);
    Ok(result)
}

#[tauri::command]
fn key_history(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
) -> Result<KeyHistory, String> {
    with_workspace(&state, &path, |session| {
        core_key_history(&session.workspace, &table, &key).map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn list_releases(path: String) -> Result<Vec<ReleaseListItem>, String> {
    core_list_releases(Path::new(&path)).map_err(|err| err.to_string())
}

#[tauri::command]
fn create_release(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    version: String,
    note: Option<String>,
) -> Result<ReleaseCreateResult, String> {
    ensure_workspace_writable(&state, &path)?;
    with_workspace(&state, &path, |session| {
        core_create_release(&session.workspace, &version, note.as_deref())
            .map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn release_diff(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    version: String,
) -> Result<ReleaseDiff, String> {
    with_workspace(&state, &path, |session| {
        core_release_diff(&session.workspace, &version).map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn stale_report(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<StaleReport, String> {
    with_workspace(&state, &path, |session| {
        let start = Instant::now();
        let report = session_stale_report(session)?;
        perf_log("stale.report", start);
        Ok(report)
    })
}

#[tauri::command]
fn changes_summary(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    selected_release: Option<String>,
) -> Result<ChangesSummaryCommandResult, String> {
    with_workspace(&state, &path, |session| {
        let start = Instant::now();
        let releases = core_list_releases(&session.root).map_err(|err| err.to_string())?;
        let current = session_current_content_index(session)?;
        let history_state = read_history_state(&session.root).ok();
        let mut baseline_created = false;
        let mut baseline = session_baseline_content_index(session)?;
        if history_state.is_some() && baseline.is_none() {
            ensure_content_baseline(&session.workspace).map_err(|err| err.to_string())?;
            session.baseline_content_index = None;
            session.baseline_content_snapshot = None;
            baseline = session_baseline_content_index(session)?;
            baseline_created = true;
        }
        let release = selected_release
            .as_deref()
            .filter(|version| !version.trim().is_empty())
            .map(|version| core_read_release(&session.root, version).map_err(|err| err.to_string()))
            .transpose()?;
        let mut summary = build_changes_summary(
            &session.workspace,
            &current,
            baseline.as_ref(),
            history_state.as_ref(),
            release.as_ref(),
        );
        summary.baseline_created = baseline_created;
        perf_log("changes.summary", start);
        Ok(ChangesSummaryCommandResult { summary, releases })
    })
}

#[tauri::command]
fn changes_row_values(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    selected_release: Option<String>,
    rows: Vec<ChangesRowValueRequest>,
) -> Result<ChangesRowValues, String> {
    with_workspace(&state, &path, |session| {
        let start = Instant::now();
        let baseline = session_baseline_content_index(session)?;
        let release = selected_release
            .as_deref()
            .filter(|version| !version.trim().is_empty())
            .map(|version| core_read_release(&session.root, version).map_err(|err| err.to_string()))
            .transpose()?;
        let values = core_hydrate_change_row_values(
            &session.workspace,
            baseline.as_ref(),
            release.as_ref(),
            &rows,
        )
        .map_err(|err| err.to_string())?;
        perf_log("changes.values", start);
        Ok(values)
    })
}

#[tauri::command]
fn changes_reconcile(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    mode: String,
    cells: Vec<ChangesReconcileCell>,
) -> Result<ChangesReconcileResult, String> {
    ensure_workspace_writable(&state, &path)?;
    let result = with_workspace(&state, &path, |session| {
        core_reconcile_changes(&session.workspace, &mode, &cells).map_err(|err| err.to_string())
    })?;
    refresh_session(&state, &path, RefreshScope::History);
    Ok(result)
}

#[tauri::command]
fn ai_context(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    language: String,
) -> Result<AiContextPacket, String> {
    with_workspace(&state, &path, |session| {
        let start = Instant::now();
        let context = core_build_ai_context_with_tokens(
            &session.workspace,
            &mut session.token_cache,
            &table,
            &key,
            &language,
        )
        .map_err(|err| err.to_string())?;
        perf_log("ai.context", start);
        perf_log_token_stats(&session.token_cache);
        Ok(context)
    })
}

#[tauri::command]
fn ai_context_prompt(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    table: String,
    key: String,
    language: String,
) -> Result<String, String> {
    with_workspace(&state, &path, |session| {
        let start = Instant::now();
        let context = core_build_ai_context_with_tokens(
            &session.workspace,
            &mut session.token_cache,
            &table,
            &key,
            &language,
        )
        .map_err(|err| err.to_string())?;
        perf_log("ai.context", start);
        perf_log_token_stats(&session.token_cache);
        Ok(ai_prompt_text(&context))
    })
}

#[tauri::command]
fn ai_suggest(
    state: State<'_, WorkspaceSessionStore>,
    codex: State<'_, CodexAppServerState>,
    path: String,
    table: String,
    key: String,
    language: String,
    model: Option<String>,
) -> Result<AiDraft, String> {
    ensure_workspace_writable(&state, &path)?;
    let (workspace, context) = with_workspace(&state, &path, |session| {
        let start = Instant::now();
        let context = core_build_ai_context_with_tokens(
            &session.workspace,
            &mut session.token_cache,
            &table,
            &key,
            &language,
        )
        .map_err(|err| err.to_string())?;
        perf_log("ai.context", start);
        perf_log_token_stats(&session.token_cache);
        Ok((session.workspace.clone(), context))
    })?;
    if context.source_text.trim().is_empty() {
        return Err(format!(
            "Cannot request AI for {}#{} because the source text for {} is empty.",
            context.table, context.key, context.source_language
        ));
    }
    let settings = read_app_settings(Path::new(&path)).map_err(|err| err.to_string())?;
    let (suggestion, response_model, token_usage, provider) = match settings.ai_provider {
        AiProviderKind::OpenAiApi => {
            let config =
                openai_config_for_settings(settings, model).map_err(|err| err.to_string())?;
            let response =
                lokate_ai::suggest_with_openai(config, &context).map_err(|err| err.to_string())?;
            (
                response.suggestion,
                response.model,
                response.token_usage,
                "openai",
            )
        }
        AiProviderKind::ChatGptSubscription => {
            let selected_model = chatgpt_model_for_settings(&codex, &settings, model)?;
            let request = lokate_ai::suggestion_request(&context).map_err(|err| err.to_string())?;
            let output = codex.generate(&selected_model, &request)?;
            (
                lokate_ai::parse_suggestion_output(&output).map_err(|err| err.to_string())?,
                selected_model,
                None,
                "chatgpt-subscription",
            )
        }
    };
    ensure_workspace_writable(&state, &path)?;
    core_store_ai_draft(
        &workspace,
        context,
        suggestion,
        provider,
        &response_model,
        token_usage,
    )
    .map_err(|err| err.to_string())
}

#[tauri::command]
fn ai_suggest_batch(
    state: State<'_, WorkspaceSessionStore>,
    codex: State<'_, CodexAppServerState>,
    path: String,
    cells: Vec<AiSuggestBatchCell>,
    model: Option<String>,
) -> Result<AiDraftBatchCommandResult, String> {
    ensure_workspace_writable(&state, &path)?;
    if cells.is_empty() {
        return Ok(AiDraftBatchCommandResult {
            drafts: Vec::new(),
            token_usages: Vec::new(),
        });
    }
    let (workspace, contexts) = with_workspace(&state, &path, |session| {
        let start = Instant::now();
        let mut next_request_key = 0usize;
        let contexts = cells
            .iter()
            .map(|cell| {
                let context = core_build_ai_context_with_tokens(
                    &session.workspace,
                    &mut session.token_cache,
                    &cell.table,
                    &cell.key,
                    &cell.language,
                )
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
        perf_log("ai.context", start);
        perf_log_token_stats(&session.token_cache);
        Ok((session.workspace.clone(), contexts))
    })?;
    let settings = read_app_settings(Path::new(&path)).map_err(|err| err.to_string())?;
    let selected_provider = settings.ai_provider;
    let selected_model = match selected_provider {
        AiProviderKind::OpenAiApi => model
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| settings.openai_model.clone()),
        AiProviderKind::ChatGptSubscription => {
            chatgpt_model_for_settings(&codex, &settings, model.clone())?
        }
    };
    let mut suggestions = Vec::new();
    let mut token_usages = Vec::new();
    let mut response_model = selected_model.clone();
    for chunk in contexts.chunks(AI_BATCH_CHUNK_SIZE) {
        let (chunk_suggestions, response_token_usage) = match selected_provider {
            AiProviderKind::OpenAiApi => {
                let config =
                    openai_config_for_settings(settings.clone(), Some(selected_model.clone()))
                        .map_err(|err| err.to_string())?;
                let response = lokate_ai::suggest_batch_with_openai(config, chunk)
                    .map_err(|err| err.to_string())?;
                response_model = response.model;
                (response.suggestions, response.token_usage)
            }
            AiProviderKind::ChatGptSubscription => {
                let request =
                    lokate_ai::batch_suggestion_request(chunk).map_err(|err| err.to_string())?;
                let output = codex.generate(&selected_model, &request)?;
                (
                    lokate_ai::parse_batch_suggestion_output(&output)
                        .map_err(|err| err.to_string())?,
                    None,
                )
            }
        };
        if chunk_suggestions.len() != chunk.len() {
            return Err(format!(
                "AI returned {} draft(s), expected {}",
                chunk_suggestions.len(),
                chunk.len()
            ));
        }
        if let Some(usage) = response_token_usage.clone() {
            token_usages.push(usage);
        }
        suggestions.extend(
            chunk_suggestions
                .into_iter()
                .map(|suggestion| (suggestion, response_token_usage.clone())),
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
    ensure_workspace_writable(&state, &path)?;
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
            &workspace,
            context,
            suggestion.suggestion,
            match selected_provider {
                AiProviderKind::OpenAiApi => "openai",
                AiProviderKind::ChatGptSubscription => "chatgpt-subscription",
            },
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
fn ai_accept(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    draft_id: String,
) -> Result<AiAcceptResult, String> {
    let mut ws = workspace_for_mutation(&state, &path)?;
    let draft_before = core_list_ai_drafts(&ws)
        .map_err(|err| err.to_string())?
        .drafts
        .into_iter()
        .find(|draft| draft.draft_id == draft_id)
        .ok_or_else(|| format!("draft {draft_id} not found"))?;
    let row_before = require_undo_row_snapshot(&ws, &draft_before.table, &draft_before.key)?;
    let draft_path = ws
        .root
        .join(".lokate")
        .join("ai")
        .join("drafts")
        .join(format!("{draft_id}.json"));
    let draft_file_before = read_json_value_at(&draft_path)?;
    let result = core_accept_ai_draft(&mut ws, &draft_id).map_err(|err| err.to_string())?;
    let row_after = require_undo_row_snapshot(&ws, &result.draft.table, &result.draft.key)?;
    let draft_file_after = read_json_value_at(&draft_path)?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            format!("Accept AI draft {}", result.draft.key),
            "ai_accept",
            vec![
                undo_row_change(Some(row_before), Some(row_after)),
                UndoChange::JsonFile {
                    label: format!("AI draft {}", result.draft.key),
                    relative_path: draft_path
                        .strip_prefix(&ws.root)
                        .unwrap_or(&draft_path)
                        .to_string_lossy()
                        .replace('\\', "/"),
                    before: draft_file_before,
                    after: draft_file_after,
                },
            ],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::Tables);
    Ok(result)
}

#[tauri::command]
fn ai_reject(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    draft_id: String,
    note: Option<String>,
) -> Result<AiDraft, String> {
    ensure_workspace_writable(&state, &path)?;
    with_workspace(&state, &path, |session| {
        core_reject_ai_draft(&session.workspace, &draft_id, note.as_deref())
            .map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn ai_drafts(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<AiDraftList, String> {
    with_workspace(&state, &path, |session| {
        core_list_ai_drafts(&session.workspace).map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn get_glossary(state: State<'_, WorkspaceSessionStore>, path: String) -> Result<Glossary, String> {
    with_workspace(&state, &path, |session| {
        core_load_glossary(&session.workspace).map_err(|err| err.to_string())
    })
}

#[tauri::command]
fn save_glossary(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    glossary: Glossary,
) -> Result<(), String> {
    ensure_workspace_writable(&state, &path)?;
    let before = with_workspace(&state, &path, |session| {
        let glossary = core_load_glossary(&session.workspace).map_err(|err| err.to_string())?;
        serde_json::to_value(&glossary).map_err(|err| err.to_string())
    })?;
    let result = with_workspace(&state, &path, |session| {
        core_save_glossary(&session.workspace, &glossary).map_err(|err| err.to_string())
    });
    if result.is_ok() {
        record_undo_transaction(
            &state,
            &path,
            undo_transaction(
                "Save glossary",
                "ai_metadata",
                vec![UndoChange::JsonFile {
                    label: "Glossary".to_string(),
                    relative_path: ".lokate/ai/glossary.json".to_string(),
                    before,
                    after: serde_json::to_value(&glossary).map_err(|err| err.to_string())?,
                }],
            ),
        )?;
        refresh_session(&state, &path, RefreshScope::AiMetadata);
    }
    result
}

#[tauri::command]
fn get_game_context(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
) -> Result<String, String> {
    let root = PathBuf::from(&path);
    let context_path = root.join(".lokate").join("ai").join("game_context.md");
    if !context_path.exists() {
        ensure_workspace_writable(&state, &path)?;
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
fn save_game_context(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    text: String,
) -> Result<(), String> {
    ensure_workspace_writable(&state, &path)?;
    let root = PathBuf::from(&path);
    std::fs::create_dir_all(root.join(".lokate").join("ai")).map_err(|err| err.to_string())?;
    let context_path = root.join(".lokate").join("ai").join("game_context.md");
    let before = std::fs::read_to_string(&context_path).unwrap_or_default();
    atomic_write(&context_path, text.as_bytes()).map_err(|err| err.to_string())?;
    record_undo_transaction(
        &state,
        &path,
        undo_transaction(
            "Save game context",
            "ai_metadata",
            vec![UndoChange::TextFile {
                label: "Game context".to_string(),
                relative_path: ".lokate/ai/game_context.md".to_string(),
                before,
                after: text,
            }],
        ),
    )?;
    refresh_session(&state, &path, RefreshScope::AiMetadata);
    Ok(())
}

#[tauri::command]
fn ai_generate_glossary(
    state: State<'_, WorkspaceSessionStore>,
    codex: State<'_, CodexAppServerState>,
    path: String,
    glossary: Glossary,
    model: Option<String>,
) -> Result<AiGlossaryCommandResult, String> {
    let input = with_workspace(&state, &path, |session| {
        Ok(ai_knowledge_input(&session.workspace, glossary))
    })?;
    let settings = read_app_settings(Path::new(&path)).map_err(|err| err.to_string())?;
    let (glossary, token_usage) = match settings.ai_provider {
        AiProviderKind::OpenAiApi => {
            let config =
                openai_config_for_settings(settings, model).map_err(|err| err.to_string())?;
            let response = lokate_ai::generate_glossary_with_openai(config, &input)
                .map_err(|err| err.to_string())?;
            (response.glossary, response.token_usage)
        }
        AiProviderKind::ChatGptSubscription => {
            let selected_model = chatgpt_model_for_settings(&codex, &settings, model)?;
            let request =
                lokate_ai::glossary_request(&input, false).map_err(|err| err.to_string())?;
            let output = codex.generate(&selected_model, &request)?;
            (
                lokate_ai::parse_glossary_output(&output).map_err(|err| err.to_string())?,
                None,
            )
        }
    };
    Ok(AiGlossaryCommandResult {
        glossary: merge_glossary_fill(input.existing_glossary, glossary),
        token_usage,
    })
}

#[tauri::command]
fn ai_translate_glossary(
    state: State<'_, WorkspaceSessionStore>,
    codex: State<'_, CodexAppServerState>,
    path: String,
    glossary: Glossary,
    model: Option<String>,
) -> Result<AiGlossaryCommandResult, String> {
    let input = with_workspace(&state, &path, |session| {
        Ok(ai_knowledge_input(&session.workspace, glossary))
    })?;
    let settings = read_app_settings(Path::new(&path)).map_err(|err| err.to_string())?;
    let (glossary, token_usage) = match settings.ai_provider {
        AiProviderKind::OpenAiApi => {
            let config =
                openai_config_for_settings(settings, model).map_err(|err| err.to_string())?;
            let response = lokate_ai::translate_glossary_with_openai(config, &input)
                .map_err(|err| err.to_string())?;
            (response.glossary, response.token_usage)
        }
        AiProviderKind::ChatGptSubscription => {
            let selected_model = chatgpt_model_for_settings(&codex, &settings, model)?;
            let request =
                lokate_ai::glossary_request(&input, true).map_err(|err| err.to_string())?;
            let output = codex.generate(&selected_model, &request)?;
            (
                lokate_ai::parse_glossary_output(&output).map_err(|err| err.to_string())?,
                None,
            )
        }
    };
    Ok(AiGlossaryCommandResult {
        glossary: merge_glossary_overlay(input.existing_glossary, glossary),
        token_usage,
    })
}

#[tauri::command]
fn ai_generate_game_context(
    state: State<'_, WorkspaceSessionStore>,
    codex: State<'_, CodexAppServerState>,
    path: String,
    glossary: Glossary,
    current_context: String,
    model: Option<String>,
) -> Result<AiTextCommandResult, String> {
    let mut input = with_workspace(&state, &path, |session| {
        Ok(ai_knowledge_input(&session.workspace, glossary))
    })?;
    input.existing_game_context = current_context;
    let settings = read_app_settings(Path::new(&path)).map_err(|err| err.to_string())?;
    let (text, token_usage) = match settings.ai_provider {
        AiProviderKind::OpenAiApi => {
            let config =
                openai_config_for_settings(settings, model).map_err(|err| err.to_string())?;
            let response = lokate_ai::generate_game_context_with_openai(config, &input)
                .map_err(|err| err.to_string())?;
            (response.text, response.token_usage)
        }
        AiProviderKind::ChatGptSubscription => {
            let model = chatgpt_model_for_settings(&codex, &settings, model)?;
            let request = lokate_ai::game_context_request(&input).map_err(|err| err.to_string())?;
            let output = codex.generate(&model, &request)?;
            (
                lokate_ai::parse_game_context_output(&output).map_err(|err| err.to_string())?,
                None,
            )
        }
    };
    Ok(AiTextCommandResult { text, token_usage })
}

#[tauri::command]
fn chatgpt_account_status(
    codex: State<'_, CodexAppServerState>,
) -> Result<ChatGptAccountStatus, String> {
    codex.account_status()
}

#[tauri::command]
fn chatgpt_login_start(codex: State<'_, CodexAppServerState>) -> Result<ChatGptLoginStart, String> {
    let login = codex.login_start()?;
    tauri_plugin_opener::open_url(&login.auth_url, None::<&str>)
        .map_err(|err| format!("Could not open the ChatGPT sign-in page: {err}"))?;
    Ok(login)
}

#[tauri::command]
fn chatgpt_logout(codex: State<'_, CodexAppServerState>) -> Result<(), String> {
    codex.logout()
}

#[tauri::command]
fn list_ai_models(
    codex: State<'_, CodexAppServerState>,
    path: String,
    provider: Option<AiProviderKind>,
) -> Result<AiModelCatalog, String> {
    let settings = read_app_settings(Path::new(&path)).map_err(|err| err.to_string())?;
    let provider = provider.unwrap_or(settings.ai_provider);
    let models = match provider {
        AiProviderKind::OpenAiApi => default_api_models(),
        AiProviderKind::ChatGptSubscription => codex.list_models()?,
    };
    Ok(AiModelCatalog { provider, models })
}

#[tauri::command]
fn get_app_settings(path: String) -> Result<AppSettings, String> {
    read_app_settings(Path::new(&path)).map_err(|err| err.to_string())
}

#[tauri::command]
fn save_app_settings(
    state: State<'_, WorkspaceSessionStore>,
    path: String,
    settings: AppSettings,
) -> Result<(), String> {
    ensure_workspace_writable(&state, &path)?;
    let root = PathBuf::from(path);
    std::fs::create_dir_all(root.join(".lokate").join("ai")).map_err(|err| err.to_string())?;
    let normalized = AppSettings {
        ai_provider: settings.ai_provider,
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
        chatgpt_model: settings.chatgpt_model.trim().to_string(),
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

#[cfg(test)]
mod starter_workspace_tests {
    use super::*;

    #[test]
    fn command_creates_a_loadable_workspace_and_stable_path_result() {
        let parent = tempfile::tempdir().unwrap();
        let result = create_starter_workspace(
            parent.path().display().to_string(),
            "starter-command-test".to_string(),
        )
        .unwrap();

        let root = PathBuf::from(&result.path);
        assert!(root.join("language.json").is_file());
        assert!(root.join("translator/BasicsTranslator.csv").is_file());
        assert!(Workspace::load(root).is_ok());

        let value = serde_json::to_value(result).unwrap();
        assert!(value["path"].as_str().is_some_and(|path| !path.is_empty()));
    }

    #[test]
    fn workspace_result_uses_stable_gitignore_warning_fields() {
        let result = OpenWorkspaceResult {
            path: "C:/workspace".to_string(),
            languages: Vec::new(),
            source_language: String::new(),
            tables: Vec::new(),
            styles: BTreeMap::new(),
            validation: DiagnosticReport::default(),
            gitignore_warning: Some(LokateGitignoreWarning {
                path: "C:/workspace/.lokate/.gitignore".to_string(),
                reason: lokate_core::LokateGitignoreWarningReason::Incomplete,
                missing_ignores: vec!["cache/".to_string()],
                incorrectly_ignored_tracked_paths: vec!["history/state.json".to_string()],
                suggested_contents: "cache/\n".to_string(),
                detail: None,
            }),
        };

        let value = serde_json::to_value(result).unwrap();
        let warning = &value["gitignore_warning"];
        assert_eq!(warning["reason"], "incomplete");
        assert_eq!(warning["missing_ignores"][0], "cache/");
        assert_eq!(
            warning["incorrectly_ignored_tracked_paths"][0],
            "history/state.json"
        );
        assert!(warning.get("detail").is_none());
    }

    #[test]
    fn cache_dependencies_include_tables_from_canonical_loc_envelope() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            root.path().join("loc.json"),
            br#"{
                "dynamicAnalyzer":"Game.LocalizationGenerator",
                "tables":[
                    {"key":"ui","path":"translator/UI.csv"},
                    {"key":"items","path":"format/Items.csv"}
                ]
            }"#,
        )
        .unwrap();
        std::fs::write(
            root.path().join("ref.json"),
            br#"[{"key":"constants","path":"json/constants.json"}]"#,
        )
        .unwrap();

        let dependencies = workspace_cache_dependencies(root.path())
            .into_iter()
            .map(|dependency| {
                dependency
                    .relative_path
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect::<BTreeSet<_>>();

        assert!(dependencies.contains("translator/UI.csv"));
        assert!(dependencies.contains("format/Items.csv"));
        assert!(dependencies.contains("json/constants.json"));
    }
}

#[cfg(test)]
mod undo_tests {
    use super::*;

    fn write_external_csv_workspace(root: &Path, target: &str) {
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(
            root.join("language.json"),
            b"[\"English(en)\",\"French(fr)\"]",
        )
        .unwrap();
        std::fs::write(
            root.join("loc.json"),
            b"[{\"key\":\"ui\",\"path\":\"ui.csv\",\"istranslator\":true}]",
        )
        .unwrap();
        std::fs::write(root.join("ref.json"), b"[]").unwrap();
        std::fs::write(root.join("style.json"), b"{}").unwrap();
        std::fs::write(
            root.join("ui.csv"),
            format!("Key,Id,English(en),French(fr)\nhello,1,Hello,{target}\n"),
        )
        .unwrap();
    }

    fn test_external_edit(table: &str) -> ExternalCsvEditSession {
        ExternalCsvEditSession {
            table: table.to_string(),
            relative_path: "ui.csv".to_string(),
            file_name: "ui.csv".to_string(),
        }
    }

    #[test]
    fn external_csv_session_uses_stable_wire_fields() {
        let value = serde_json::to_value(ExternalCsvEditSession {
            table: "ui".to_string(),
            relative_path: "translator/UI.csv".to_string(),
            file_name: "UI.csv".to_string(),
        })
        .unwrap();
        assert_eq!(value["table"], "ui");
        assert_eq!(value["relative_path"], "translator/UI.csv");
        assert_eq!(value["file_name"], "UI.csv");
    }

    #[test]
    fn external_csv_lock_rejects_workspace_mutations() {
        let store = WorkspaceSessionStore::default();
        let root = normalize_workspace_root("C:/test/lokate-external-lock");
        store.external_csv_edits.lock().unwrap().insert(
            root,
            ExternalCsvEditSession {
                table: "ui".to_string(),
                relative_path: "ui.csv".to_string(),
                file_name: "ui.csv".to_string(),
            },
        );
        let error = ensure_workspace_writable(&store, "C:/test/lokate-external-lock")
            .expect_err("locked workspace must reject writes");
        assert!(error.contains("read-only"));
    }

    #[test]
    fn configured_external_csv_stays_inside_workspace() {
        let base = std::env::temp_dir().join(format!("lokate-external-csv-{}", new_undo_id()));
        let root = base.join("workspace");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("valid.CSV"), b"Key,English(en)\nhello,Hello\n").unwrap();
        std::fs::write(base.join("outside.csv"), b"Key,English(en)\nnope,Nope\n").unwrap();

        let resolved = configured_external_csv_path(&root, "valid.CSV").unwrap();
        assert!(resolved.ends_with("valid.CSV"));
        let error = configured_external_csv_path(&root, "../outside.csv")
            .expect_err("CSV outside the workspace must be rejected");
        assert!(error.contains("outside workspace"));

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn frozen_workspace_ignores_external_freshness_changes() {
        let root = std::env::temp_dir().join(format!("lokate-frozen-csv-{}", new_undo_id()));
        write_external_csv_workspace(&root, "Bonjour");
        let store = WorkspaceSessionStore::default();
        let path = root.display().to_string();
        let initial = with_workspace(&store, &path, |session| {
            Ok(session.workspace.get_row("ui", "hello").unwrap())
        })
        .unwrap();
        assert_eq!(initial.values["French(fr)"], "Bonjour");

        store
            .external_csv_edits
            .lock()
            .unwrap()
            .insert(normalize_workspace_root(&path), test_external_edit("ui"));
        write_external_csv_workspace(&root, "Salut");

        let frozen = with_workspace(&store, &path, |session| {
            Ok(session.workspace.get_row("ui", "hello").unwrap())
        })
        .unwrap();
        assert_eq!(frozen.values["French(fr)"], "Bonjour");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn successful_external_reload_replaces_workspace_and_clears_lock_and_undo() {
        let root = std::env::temp_dir().join(format!("lokate-reload-csv-{}", new_undo_id()));
        write_external_csv_workspace(&root, "Bonjour");
        let store = WorkspaceSessionStore::default();
        let path = root.display().to_string();
        with_workspace(&store, &path, |_| Ok(())).unwrap();
        let normalized = normalize_workspace_root(&path);
        store
            .external_csv_edits
            .lock()
            .unwrap()
            .insert(normalized.clone(), test_external_edit("ui"));
        store
            .undo_sessions
            .lock()
            .unwrap()
            .insert(normalized.clone(), UndoSession::default());
        write_external_csv_workspace(&root, "Salut");

        let result = finish_external_csv_edit_inner(&store, &path).unwrap();
        assert_eq!(result.session.relative_path, "ui.csv");
        assert!(!store
            .external_csv_edits
            .lock()
            .unwrap()
            .contains_key(&normalized));
        assert!(!store
            .undo_sessions
            .lock()
            .unwrap()
            .contains_key(&normalized));
        let refreshed = with_workspace(&store, &path, |session| {
            Ok(session.workspace.get_row("ui", "hello").unwrap())
        })
        .unwrap();
        assert_eq!(refreshed.values["French(fr)"], "Salut");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_external_reload_keeps_frozen_workspace_and_lock_for_recovery() {
        let root = std::env::temp_dir().join(format!("lokate-recover-csv-{}", new_undo_id()));
        write_external_csv_workspace(&root, "Bonjour");
        let store = WorkspaceSessionStore::default();
        let path = root.display().to_string();
        with_workspace(&store, &path, |_| Ok(())).unwrap();
        let normalized = normalize_workspace_root(&path);
        store
            .external_csv_edits
            .lock()
            .unwrap()
            .insert(normalized.clone(), test_external_edit("ui"));
        std::fs::remove_file(root.join("ui.csv")).unwrap();

        finish_external_csv_edit_inner(&store, &path)
            .expect_err("a missing CSV must not end the external edit session");
        assert!(store
            .external_csv_edits
            .lock()
            .unwrap()
            .contains_key(&normalized));
        let frozen = with_workspace(&store, &path, |session| {
            Ok(session.workspace.get_row("ui", "hello").unwrap())
        })
        .unwrap();
        assert_eq!(frozen.values["French(fr)"], "Bonjour");

        write_external_csv_workspace(&root, "Recovered");
        finish_external_csv_edit_inner(&store, &path).unwrap();
        assert!(!store
            .external_csv_edits
            .lock()
            .unwrap()
            .contains_key(&normalized));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ai_provider_settings_use_stable_wire_names() {
        assert_eq!(
            serde_json::to_string(&AiProviderKind::OpenAiApi).unwrap(),
            "\"openai_api\""
        );
        assert_eq!(
            serde_json::to_string(&AiProviderKind::ChatGptSubscription).unwrap(),
            "\"chatgpt_subscription\""
        );
        let legacy: AppSettings = serde_json::from_value(serde_json::json!({
            "openai_api_key": "secret",
            "openai_model": "gpt-test",
            "openai_base_url": "https://example.test/v1"
        }))
        .unwrap();
        assert_eq!(legacy.ai_provider, AiProviderKind::OpenAiApi);
        assert!(legacy.chatgpt_model.is_empty());
    }

    fn test_workspace() -> Workspace {
        let mut values = BTreeMap::new();
        values.insert("English(en)".to_string(), "Alpha".to_string());
        values.insert("French(fr)".to_string(), "Alpha FR".to_string());
        Workspace {
            root: PathBuf::new(),
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: lokate_core::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            locs: Vec::new(),
            refs: Vec::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::from([(
                "ui".to_string(),
                lokate_core::StringTable {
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
                    entries: BTreeMap::from([(
                        "alpha".to_string(),
                        StringEntry {
                            key: "alpha".to_string(),
                            id: "1".to_string(),
                            is_dynamic: false,
                            is_link: None,
                            values,
                            format: None,
                        },
                    )]),
                    order: vec!["alpha".to_string()],
                },
            )]),
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }

    #[test]
    fn undo_row_change_restores_renamed_row_and_order() {
        let mut workspace = test_workspace();
        let before = require_undo_row_snapshot(&workspace, "ui", "alpha").unwrap();
        {
            let table = workspace.table_mut("ui").unwrap();
            let mut entry = table.entries.remove("alpha").unwrap();
            entry.key = "beta".to_string();
            entry
                .values
                .insert("French(fr)".to_string(), "Beta FR".to_string());
            table.entries.insert("beta".to_string(), entry);
            table.order[0] = "beta".to_string();
        }
        let after = require_undo_row_snapshot(&workspace, "ui", "beta").unwrap();
        apply_undo_row_change(&mut workspace, Some(&after), Some(&before)).unwrap();
        let table = workspace.table("ui").unwrap();
        assert_eq!(table.order, vec!["alpha".to_string()]);
        assert!(table.entries.contains_key("alpha"));
        assert!(!table.entries.contains_key("beta"));
        assert_eq!(
            table.entries["alpha"].values["French(fr)"],
            "Alpha FR".to_string()
        );
    }

    #[test]
    fn compact_undo_changes_merges_repeated_row_edits() {
        let workspace = test_workspace();
        let before = require_undo_row_snapshot(&workspace, "ui", "alpha").unwrap();
        let mut middle = before.clone();
        middle
            .values
            .insert("French(fr)".to_string(), "Middle".to_string());
        let mut after = middle.clone();
        after
            .values
            .insert("French(fr)".to_string(), "After".to_string());
        let compacted = compact_undo_changes(vec![
            undo_row_change(Some(before.clone()), Some(middle.clone())),
            undo_row_change(Some(middle), Some(after.clone())),
        ]);
        assert_eq!(compacted.len(), 1);
        match &compacted[0] {
            UndoChange::Row {
                before: compact_before,
                after: compact_after,
            } => {
                assert!(undo_row_snapshots_equal(
                    compact_before.as_ref(),
                    Some(&before)
                ));
                assert!(undo_row_snapshots_equal(
                    compact_after.as_ref(),
                    Some(&after)
                ));
            }
            _ => panic!("expected compact row change"),
        }
    }

    #[test]
    fn undo_row_change_restores_dynamic_state() {
        let mut workspace = test_workspace();
        let before = require_undo_row_snapshot(&workspace, "ui", "alpha").unwrap();
        workspace
            .table_mut("ui")
            .unwrap()
            .entries
            .get_mut("alpha")
            .unwrap()
            .is_dynamic = true;
        let after = require_undo_row_snapshot(&workspace, "ui", "alpha").unwrap();
        assert!(!undo_row_snapshots_equal(Some(&before), Some(&after)));

        apply_undo_row_change(&mut workspace, Some(&after), Some(&before)).unwrap();
        assert!(!workspace.entry("ui", "alpha").unwrap().is_dynamic);
        apply_undo_row_change(&mut workspace, Some(&before), Some(&after)).unwrap();
        assert!(workspace.entry("ui", "alpha").unwrap().is_dynamic);
    }

    #[test]
    fn undo_row_change_restores_inherited_link_override() {
        let mut workspace = test_workspace();
        let before = require_undo_row_snapshot(&workspace, "ui", "alpha").unwrap();
        workspace
            .table_mut("ui")
            .unwrap()
            .entries
            .get_mut("alpha")
            .unwrap()
            .is_link = Some(false);
        let after = require_undo_row_snapshot(&workspace, "ui", "alpha").unwrap();
        assert!(!undo_row_snapshots_equal(Some(&before), Some(&after)));

        apply_undo_row_change(&mut workspace, Some(&after), Some(&before)).unwrap();
        assert_eq!(workspace.entry("ui", "alpha").unwrap().is_link, None);
        apply_undo_row_change(&mut workspace, Some(&before), Some(&after)).unwrap();
        assert_eq!(workspace.entry("ui", "alpha").unwrap().is_link, Some(false));
    }

    #[test]
    fn undo_affected_items_report_source_edits_and_created_rows() {
        let workspace = test_workspace();
        let before = require_undo_row_snapshot(&workspace, "ui", "alpha").unwrap();
        let mut source_after = before.clone();
        source_after
            .values
            .insert("English(en)".to_string(), "Beta".to_string());
        let mut target_after = source_after.clone();
        target_after
            .values
            .insert("French(fr)".to_string(), "Beta FR".to_string());

        let merged = undo_affected_items(&[
            undo_row_change(Some(before.clone()), Some(source_after.clone())),
            undo_row_change(Some(source_after), Some(target_after)),
        ]);
        assert_eq!(merged.len(), 1);
        assert_eq!(
            merged[0].changed_languages,
            vec!["English(en)".to_string(), "French(fr)".to_string()]
        );
        assert!(!merged[0].created);
        assert!(!merged[0].deleted);

        let mut created = before;
        created.key = "new_key".to_string();
        created.order_index = 1;
        let created_items = undo_affected_items(&[undo_row_change(None, Some(created))]);
        assert_eq!(created_items.len(), 1);
        assert_eq!(created_items[0].key.as_deref(), Some("new_key"));
        assert!(created_items[0].created);
        assert!(!created_items[0].deleted);
    }
}

#[cfg(test)]
mod refresh_tests {
    use super::*;

    fn write_workspace(root: &Path, target: &str) {
        std::fs::write(
            root.join("language.json"),
            b"[\"English(en)\",\"French(fr)\"]",
        )
        .unwrap();
        std::fs::write(
            root.join("loc.json"),
            b"[{\"key\":\"ui\",\"path\":\"ui.csv\",\"istranslator\":true}]",
        )
        .unwrap();
        std::fs::write(root.join("ref.json"), b"[]").unwrap();
        std::fs::write(root.join("style.json"), b"{}").unwrap();
        std::fs::write(
            root.join("ui.csv"),
            format!("Key,Id,English(en),French(fr)\nhello,1,Hello,{target}\n"),
        )
        .unwrap();
    }

    #[test]
    fn explicit_table_refresh_replaces_the_cached_session_and_keeps_undo_history() {
        let root = tempfile::tempdir().unwrap();
        write_workspace(root.path(), "Bonjour");
        let store = WorkspaceSessionStore::default();
        let path = root.path().display().to_string();
        with_workspace(&store, &path, |_| Ok(())).unwrap();
        let normalized = normalize_workspace_root(&path);
        store
            .undo_sessions
            .lock()
            .unwrap()
            .insert(normalized.clone(), UndoSession::default());
        write_workspace(root.path(), "Salut");

        let rows = refresh_table_inner(&store, &path, "ui", Some("French(fr)")).unwrap();

        assert_eq!(rows[0].target.as_deref(), Some("Salut"));
        assert!(store
            .undo_sessions
            .lock()
            .unwrap()
            .contains_key(&normalized));
        let refreshed = with_workspace(&store, &path, |session| {
            session
                .workspace
                .get_row("ui", "hello")
                .map_err(|error| error.to_string())
        })
        .unwrap();
        assert_eq!(refreshed.values["French(fr)"], "Salut");
    }

    #[test]
    fn explicit_workspace_refresh_returns_fresh_workspace_state() {
        let root = tempfile::tempdir().unwrap();
        write_workspace(root.path(), "Bonjour");
        let store = WorkspaceSessionStore::default();
        let path = root.path().display().to_string();
        with_workspace(&store, &path, |_| Ok(())).unwrap();
        std::fs::write(
            root.path().join("style.json"),
            b"{\"warning\":{\"color\":\"#ff0000\"}}",
        )
        .unwrap();

        let result = refresh_workspace_inner(&store, &path).unwrap();

        assert!(result.styles.contains_key("warning"));
    }

    #[test]
    fn explicit_refresh_rejects_a_frozen_external_csv_session() {
        let root = tempfile::tempdir().unwrap();
        write_workspace(root.path(), "Bonjour");
        let store = WorkspaceSessionStore::default();
        let path = root.path().display().to_string();
        with_workspace(&store, &path, |_| Ok(())).unwrap();
        store.external_csv_edits.lock().unwrap().insert(
            normalize_workspace_root(&path),
            ExternalCsvEditSession {
                table: "ui".to_string(),
                relative_path: "ui.csv".to_string(),
                file_name: "ui.csv".to_string(),
            },
        );

        let error = refresh_workspace_inner(&store, &path)
            .expect_err("a frozen workspace must reject explicit refresh");

        assert!(error.contains("external CSV"));
        assert!(store
            .sessions
            .lock()
            .unwrap()
            .contains_key(&normalize_workspace_root(&path)));
    }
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

fn openai_config_for_settings(
    settings: AppSettings,
    model_override: Option<String>,
) -> Result<lokate_ai::OpenAiConfig, lokate_ai::AiError> {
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

fn chatgpt_model_for_settings(
    codex: &CodexAppServerState,
    settings: &AppSettings,
    model_override: Option<String>,
) -> Result<String, String> {
    if let Some(model) = model_override.filter(|value| !value.trim().is_empty()) {
        return Ok(model);
    }
    if !settings.chatgpt_model.trim().is_empty() {
        return Ok(settings.chatgpt_model.trim().to_string());
    }
    let models = codex.list_models()?;
    models
        .iter()
        .find(|model| model.is_default)
        .or_else(|| models.first())
        .map(|model| model.id.clone())
        .ok_or_else(|| "The signed-in ChatGPT account has no available Codex models.".to_string())
}

fn default_api_models() -> Vec<AiModelDescriptor> {
    [
        ("gpt-5.4-mini", "GPT-5.4 Mini"),
        ("gpt-5.4", "GPT-5.4"),
        ("gpt-5.3-codex", "GPT-5.3 Codex"),
        ("gpt-5.2", "GPT-5.2"),
    ]
    .into_iter()
    .map(|(id, display_name)| AiModelDescriptor {
        id: id.to_string(),
        display_name: display_name.to_string(),
        description: "OpenAI Responses API model".to_string(),
        is_default: id == default_openai_model(),
        input_modalities: vec!["text".to_string()],
        reasoning_efforts: Vec::new(),
        default_reasoning_effort: None,
    })
    .collect()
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
        .as_millis();
    let backup = dir.join(format!("{stamp}-{name}.bak"));
    if path.exists() {
        std::fs::copy(path, &backup).map_err(|err| err.to_string())?;
    }
    Ok(backup.display().to_string())
}

fn reference_aliases_path(root: &Path) -> PathBuf {
    root.join("alias.csv")
}

fn normalize_reference_alias(alias: ReferenceAlias) -> ReferenceAlias {
    ReferenceAlias {
        shortcut: alias
            .shortcut
            .trim()
            .trim_start_matches('@')
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
            .collect(),
        value: alias.value.trim().to_string(),
        note: alias.note.trim().to_string(),
    }
}

fn read_reference_aliases(root: &Path) -> Result<Vec<ReferenceAlias>, String> {
    let path = reference_aliases_path(root);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(path)
        .map_err(|err| err.to_string())?;
    let headers = reader.headers().map_err(|err| err.to_string())?.clone();
    let shortcut_idx =
        csv_header_index(&headers, &["Shortcut", "shortcut", "Alias", "alias"]).unwrap_or(0);
    let value_idx =
        csv_header_index(&headers, &["Value", "value", "ExpandsTo", "expand_to"]).unwrap_or(1);
    let note_idx = csv_header_index(&headers, &["Note", "note", "Description", "description"]);
    let mut aliases = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|err| err.to_string())?;
        let alias = normalize_reference_alias(ReferenceAlias {
            shortcut: record.get(shortcut_idx).unwrap_or_default().to_string(),
            value: record.get(value_idx).unwrap_or_default().to_string(),
            note: note_idx
                .and_then(|idx| record.get(idx))
                .unwrap_or_default()
                .to_string(),
        });
        if !alias.shortcut.is_empty() && !alias.value.is_empty() {
            aliases.push(alias);
        }
    }
    Ok(aliases)
}

fn reference_aliases_to_csv(aliases: &[ReferenceAlias]) -> Result<Vec<u8>, String> {
    let mut writer = csv::WriterBuilder::new().from_writer(Cursor::new(Vec::new()));
    writer
        .write_record(["Shortcut", "Value", "Note"])
        .map_err(|err| err.to_string())?;
    for alias in aliases {
        writer
            .write_record([
                alias.shortcut.as_str(),
                alias.value.as_str(),
                alias.note.as_str(),
            ])
            .map_err(|err| err.to_string())?;
    }
    let cursor = writer.into_inner().map_err(|err| err.to_string())?;
    Ok(cursor.into_inner())
}

fn csv_header_index(headers: &csv::StringRecord, names: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| names.iter().any(|name| header.eq_ignore_ascii_case(name)))
}

mod codex_app_server;

use codex_app_server::{
    AiModelDescriptor, ChatGptAccountStatus, ChatGptLoginStart, CodexAppServerState,
};

#[cfg(test)]
mod sprite_catalog_tests {
    use super::*;

    #[test]
    fn catalog_merges_sources_and_prefers_unity_metadata() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites");
        std::fs::create_dir(&sprites_dir).unwrap();
        std::fs::write(
            sprites_dir.join("atlas.tpsheet"),
            ":texture=atlas.png\n:size=32x32\nshared;1;2;3;4\nlegacy_only;2;3;4;5\n",
        )
        .unwrap();
        std::fs::write(
            sprites_dir.join("atlas.png.meta"),
            r#"TextureImporter:
  spriteMode: 2
  spriteSheet:
    sprites:
    - serializedVersion: 2
      name: shared
      rect:
        serializedVersion: 2
        x: 7
        y: 8
        width: 9
        height: 10
    - serializedVersion: 2
      name: unity_only
      rect:
        x: 11
        y: 12
        width: 13
        height: 14
"#,
        )
        .unwrap();
        std::fs::write(sprites_dir.join("atlas.png"), png_header(64, 48)).unwrap();

        let catalog = build_sprite_catalog(root.path()).unwrap();

        assert_eq!(
            catalog
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>(),
            vec!["legacy_only", "shared", "unity_only"]
        );
        let shared = catalog.iter().find(|entry| entry.name == "shared").unwrap();
        assert_eq!(
            (shared.x, shared.y, shared.width, shared.height),
            (7, 8, 9, 10)
        );
        assert_eq!((shared.sheet_width, shared.sheet_height), (64, 48));
        assert_eq!(shared.image_path, "sprites/atlas.png");
        assert_eq!(shared.sheet_path, "sprites/atlas.png.meta");
    }

    #[test]
    fn cache_dependencies_include_nested_sprite_inputs() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites/ui/icons");
        std::fs::create_dir_all(&sprites_dir).unwrap();
        std::fs::write(sprites_dir.join("atlas.png.meta"), "TextureImporter:\n").unwrap();
        std::fs::write(sprites_dir.join("atlas.png"), png_header(64, 48)).unwrap();

        let dependencies = sprite_cache_dependencies(root.path()).unwrap();
        let dependency_paths = dependencies
            .iter()
            .map(|dependency| {
                dependency
                    .relative_path
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect::<Vec<_>>();
        let before = fingerprint_files(root.path(), dependencies.clone()).unwrap();
        std::fs::write(
            sprites_dir.join("atlas.png.meta"),
            "TextureImporter:\n  spriteMode: 2\n",
        )
        .unwrap();
        let after = fingerprint_files(root.path(), dependencies).unwrap();

        assert_eq!(
            dependency_paths,
            vec![
                "sprites/ui/icons/atlas.png",
                "sprites/ui/icons/atlas.png.meta"
            ]
        );
        assert_ne!(before.hash, after.hash);
    }

    #[test]
    fn cache_fingerprint_changes_when_nested_png_changes() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites/ui/icons");
        std::fs::create_dir_all(&sprites_dir).unwrap();
        std::fs::write(sprites_dir.join("atlas.png.meta"), "TextureImporter:\n").unwrap();
        std::fs::write(sprites_dir.join("atlas.png"), png_header(64, 48)).unwrap();

        let dependencies = sprite_cache_dependencies(root.path()).unwrap();
        let before = fingerprint_files(root.path(), dependencies.clone()).unwrap();
        std::fs::write(sprites_dir.join("atlas.png"), png_header(96, 80)).unwrap();
        let after = fingerprint_files(root.path(), dependencies).unwrap();

        assert_ne!(before.hash, after.hash);
    }

    #[test]
    fn cached_catalog_does_not_reuse_empty_cache_when_discovery_fails() {
        let root = tempfile::tempdir().unwrap();
        let sprites_path = root.path().join("sprites");
        std::fs::create_dir(&sprites_path).unwrap();
        assert!(cached_sprite_catalog(root.path()).unwrap().is_empty());

        std::fs::remove_dir(&sprites_path).unwrap();
        std::fs::write(&sprites_path, "not a directory").unwrap();

        assert!(cached_sprite_catalog(root.path()).is_err());
    }

    fn png_header(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![
            0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R',
        ];
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes
    }
}
