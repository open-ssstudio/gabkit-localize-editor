use crate::diagnostics::Diagnostic;
use crate::glossary::{glossary_diagnostics, load_glossary, relevant_glossary_terms, GlossaryTerm};
use crate::history::{
    ai_dir, append_history_event, ensure_ai_seed_files, entry_uid_for_table, hash_text,
    source_revision_for_entry, source_text, HistoryEvent,
};
use crate::parser::{parse_text, placeholders, Token};
use crate::references::{analyze_value_references_from_analysis, ReferenceTarget};
use crate::token_cache::{TextTokenCache, TokenAnalysis, TokenLocation};
use crate::workspace::{update_translator_cell_with_origin, Result, Workspace, WorkspaceError};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiContextPacket {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub source_language: String,
    pub target_language: String,
    pub source_text: String,
    pub current_target: String,
    pub source_revision: String,
    pub syntax_tokens: Vec<Token>,
    pub placeholders: Vec<String>,
    pub glossary: Vec<AiGlossaryContext>,
    pub game_context: String,
    pub context_files: Vec<AiContextFile>,
    pub references: Vec<AiReferenceContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiGlossaryContext {
    pub source: String,
    pub target: String,
    pub meaning: String,
    pub notes: String,
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiContextFile {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiReferenceContext {
    pub table: String,
    pub key: String,
    pub source_text: String,
    pub target_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSuggestion {
    pub translated_text: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub glossary_terms_used: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub confidence: f64,
    #[serde(default)]
    pub preserved_syntax: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AiTokenUsage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub total_tokens: u64,
    #[serde(default)]
    pub cached_tokens: u64,
    #[serde(default)]
    pub reasoning_tokens: u64,
    #[serde(default = "default_request_items")]
    pub request_items: usize,
}

fn default_request_items() -> usize {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiDraft {
    pub draft_id: String,
    pub status: String,
    pub provider: String,
    pub model: String,
    pub created_at: String,
    pub updated_at: String,
    pub table: String,
    pub key: String,
    pub language: String,
    pub entry_uid: String,
    pub source_revision: String,
    pub current_target_hash: String,
    pub context: AiContextPacket,
    pub suggestion: AiSuggestion,
    pub diagnostics: Vec<Diagnostic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_usage: Option<AiTokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiDraftList {
    pub drafts: Vec<AiDraft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiAcceptResult {
    pub draft: AiDraft,
    pub backup: String,
}

pub fn build_ai_context(
    workspace: &Workspace,
    table_key: &str,
    row_key: &str,
    target_language: &str,
) -> Result<AiContextPacket> {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    build_ai_context_with_tokens(
        workspace,
        &mut token_cache,
        table_key,
        row_key,
        target_language,
    )
}

pub fn build_ai_context_with_tokens(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    table_key: &str,
    row_key: &str,
    target_language: &str,
) -> Result<AiContextPacket> {
    ensure_ai_seed_files(&workspace.root)?;
    let table = workspace
        .table(table_key)
        .ok_or_else(|| WorkspaceError::Message(format!("table {table_key} not found")))?;
    if !table.is_translator {
        return Err(WorkspaceError::Message(format!(
            "table {} is not a translator table",
            table.key
        )));
    }
    let entry = table
        .entries
        .get(row_key)
        .ok_or_else(|| WorkspaceError::Message(format!("key {table_key}#{row_key} not found")))?;
    let source = source_text(workspace, entry);
    let source_analysis = if entry.values.contains_key(&workspace.source_language) {
        token_cache.analysis_for_location_or_text(
            &TokenLocation::language(&table.key, &entry.key, &workspace.source_language),
            &source,
        )
    } else if entry.format.is_some() {
        token_cache
            .analysis_for_location_or_text(&TokenLocation::format(&table.key, &entry.key), &source)
    } else {
        token_cache.analysis_for_text(&source)
    };
    let glossary = load_glossary(workspace)?;
    let glossary = relevant_glossary_terms(&glossary, &source, target_language)
        .into_iter()
        .map(|term: &GlossaryTerm| AiGlossaryContext {
            source: term.source.clone(),
            target: term
                .translations
                .get(target_language)
                .cloned()
                .unwrap_or_default(),
            meaning: term.meaning.clone(),
            notes: term.notes.clone(),
            locked: term.locked,
        })
        .collect();
    Ok(AiContextPacket {
        table: table.key.clone(),
        key: entry.key.clone(),
        id: entry.id.clone(),
        entry_uid: entry_uid_for_table(table, entry),
        source_language: workspace.source_language.clone(),
        target_language: target_language.to_string(),
        source_revision: source_revision_for_entry(workspace, table, entry),
        current_target: entry
            .values
            .get(target_language)
            .cloned()
            .unwrap_or_default(),
        syntax_tokens: source_analysis.tokens.clone(),
        placeholders: source_analysis.placeholders.clone(),
        game_context: read_game_context(workspace)?,
        context_files: read_context_files(workspace)?,
        references: reference_context_with_tokens(
            workspace,
            &table.key,
            &entry.key,
            target_language,
            &source_analysis,
        ),
        source_text: source,
        glossary,
    })
}

pub fn ai_prompt_text(packet: &AiContextPacket) -> String {
    let mut text = String::new();
    text.push_str(
        "You are localizing a game. Translate the source text into the target language.\n",
    );
    text.push_str("Preserve placeholders, CSV references, JSON references, style tags, sprite tags, and format expressions exactly unless grammar requires moving placeholders.\n");
    text.push_str("Return JSON matching the requested schema only.\n\n");
    text.push_str("Game context:\n");
    text.push_str(&packet.game_context);
    text.push_str("\n\nGlossary:\n");
    for term in &packet.glossary {
        text.push_str(&format!(
            "- {} => {}{}; {}\n",
            term.source,
            term.target,
            if term.locked { " (locked)" } else { "" },
            term.notes
        ));
    }
    text.push_str("\nReferenced strings:\n");
    for reference in &packet.references {
        text.push_str(&format!(
            "- {}#{}: {} / {}\n",
            reference.table, reference.key, reference.source_text, reference.target_text
        ));
    }
    text.push_str("\nRow:\n");
    text.push_str(&format!(
        "Table: {}\nKey: {}\nSource language: {}\nTarget language: {}\nSource text: {}\nCurrent target: {}\nPlaceholders: {}\n",
        packet.table,
        packet.key,
        packet.source_language,
        packet.target_language,
        packet.source_text,
        packet.current_target,
        packet.placeholders.join(", ")
    ));
    text
}

pub fn store_ai_draft(
    workspace: &Workspace,
    context: AiContextPacket,
    suggestion: AiSuggestion,
    provider: &str,
    model: &str,
    token_usage: Option<AiTokenUsage>,
) -> Result<AiDraft> {
    ensure_ai_seed_files(&workspace.root)?;
    let diagnostics = validate_ai_suggestion(workspace, &context, &suggestion)?;
    let draft_id = draft_id(&context, &suggestion);
    let now = Utc::now().to_rfc3339();
    let draft = AiDraft {
        draft_id: draft_id.clone(),
        status: "pending".to_string(),
        provider: provider.to_string(),
        model: model.to_string(),
        created_at: now.clone(),
        updated_at: now,
        table: context.table.clone(),
        key: context.key.clone(),
        language: context.target_language.clone(),
        entry_uid: context.entry_uid.clone(),
        source_revision: context.source_revision.clone(),
        current_target_hash: hash_text(&context.current_target),
        context,
        suggestion,
        diagnostics,
        token_usage,
    };
    write_ai_draft(workspace, &draft)?;
    append_history_event(
        &workspace.root,
        HistoryEvent::new("ai_draft")
            .with_table_key(&draft.table, &draft.key)
            .with_language(&draft.language)
            .with_uid(&draft.entry_uid)
            .with_draft(Some(draft.draft_id.clone()))
            .with_value_hashes(
                &draft.current_target_hash,
                &hash_text(&draft.suggestion.translated_text),
            ),
    )?;
    Ok(draft)
}

pub fn list_ai_drafts(workspace: &Workspace) -> Result<AiDraftList> {
    let dir = ai_dir(&workspace.root).join("drafts");
    if !dir.exists() {
        return Ok(AiDraftList { drafts: Vec::new() });
    }
    let mut drafts = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let data = fs::read(path)?;
        drafts.push(serde_json::from_slice(&data)?);
    }
    drafts.sort_by(|a: &AiDraft, b| b.created_at.cmp(&a.created_at));
    Ok(AiDraftList { drafts })
}

pub fn load_ai_draft(workspace: &Workspace, draft_id: &str) -> Result<AiDraft> {
    let path = ai_dir(&workspace.root)
        .join("drafts")
        .join(format!("{draft_id}.json"));
    let data = fs::read(path)?;
    Ok(serde_json::from_slice(&data)?)
}

pub fn accept_ai_draft(workspace: &mut Workspace, draft_id: &str) -> Result<AiAcceptResult> {
    let mut draft = load_ai_draft(workspace, draft_id)?;
    if draft.status != "pending" {
        return Err(WorkspaceError::Message(format!(
            "draft {draft_id} is already {}",
            draft.status
        )));
    }
    let table = workspace
        .table(&draft.table)
        .ok_or_else(|| WorkspaceError::Message(format!("table {} not found", draft.table)))?;
    let entry = table
        .entries
        .get(&draft.key)
        .ok_or_else(|| {
            WorkspaceError::Message(format!(
                "cannot accept AI draft {} for {}#{} ({}): the key no longer exists; discard this draft or regenerate it for the current key",
                draft.draft_id, draft.table, draft.key, draft.language
            ))
        })?;
    let current_source_revision = source_revision_for_entry(workspace, table, entry);
    if current_source_revision != draft.source_revision {
        return Err(WorkspaceError::Message(
            "draft source is stale; regenerate before accepting".to_string(),
        ));
    }
    let diagnostics = validate_ai_suggestion(workspace, &draft.context, &draft.suggestion)?;
    if diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == crate::diagnostics::Severity::Error)
    {
        return Err(WorkspaceError::Message(
            "draft has blocking validation errors".to_string(),
        ));
    }
    let backup = update_translator_cell_with_origin(
        workspace,
        &draft.table,
        &draft.key,
        &draft.key,
        &entry.id.clone(),
        &draft.language,
        &draft.suggestion.translated_text,
        "ai_accept",
        Some(draft.draft_id.clone()),
    )?;
    draft.status = "accepted".to_string();
    draft.updated_at = Utc::now().to_rfc3339();
    draft.diagnostics = diagnostics;
    write_ai_draft(workspace, &draft)?;
    append_history_event(
        &workspace.root,
        HistoryEvent::new("ai_accept")
            .with_table_key(&draft.table, &draft.key)
            .with_language(&draft.language)
            .with_uid(&draft.entry_uid)
            .with_draft(Some(draft.draft_id.clone())),
    )?;
    Ok(AiAcceptResult { draft, backup })
}

pub fn reject_ai_draft(
    workspace: &Workspace,
    draft_id: &str,
    note: Option<&str>,
) -> Result<AiDraft> {
    let mut draft = load_ai_draft(workspace, draft_id)?;
    draft.status = "rejected".to_string();
    draft.updated_at = Utc::now().to_rfc3339();
    write_ai_draft(workspace, &draft)?;
    append_history_event(
        &workspace.root,
        HistoryEvent::new("ai_reject")
            .with_table_key(&draft.table, &draft.key)
            .with_language(&draft.language)
            .with_uid(&draft.entry_uid)
            .with_draft(Some(draft.draft_id.clone()))
            .with_note(note.unwrap_or_default()),
    )?;
    Ok(draft)
}

pub fn validate_ai_suggestion(
    workspace: &Workspace,
    context: &AiContextPacket,
    suggestion: &AiSuggestion,
) -> Result<Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();
    if suggestion.translated_text.trim().is_empty() {
        diagnostics.push(
            Diagnostic::error("ai_empty_translation", "AI draft is empty").at_entry(
                &context.table,
                &context.key,
                Some(&context.target_language),
            ),
        );
    }
    for token in parse_text(&suggestion.translated_text) {
        if let Token::Malformed { message, raw, span } = token {
            diagnostics.push(
                Diagnostic::error("ai_malformed_syntax", format!("{message}: {raw}"))
                    .at_entry(&context.table, &context.key, Some(&context.target_language))
                    .at_span(span),
            );
        }
    }
    let source_placeholders = placeholders(&context.source_text)
        .into_iter()
        .collect::<BTreeSet<_>>();
    let target_placeholders = placeholders(&suggestion.translated_text)
        .into_iter()
        .collect::<BTreeSet<_>>();
    for missing in source_placeholders.difference(&target_placeholders) {
        diagnostics.push(
            Diagnostic::error(
                "ai_missing_placeholder",
                format!("AI draft is missing placeholder {{{missing}}}"),
            )
            .at_entry(&context.table, &context.key, Some(&context.target_language)),
        );
    }
    for extra in target_placeholders.difference(&source_placeholders) {
        diagnostics.push(
            Diagnostic::warning(
                "ai_extra_placeholder",
                format!("AI draft contains extra placeholder {{{extra}}}"),
            )
            .at_entry(&context.table, &context.key, Some(&context.target_language)),
        );
    }
    let glossary = load_glossary(workspace)?;
    diagnostics.extend(glossary_diagnostics(
        workspace,
        &glossary,
        &context.table,
        &context.key,
        &context.source_text,
        &context.target_language,
        &suggestion.translated_text,
    ));
    Ok(diagnostics)
}

fn write_ai_draft(workspace: &Workspace, draft: &AiDraft) -> Result<()> {
    let path = ai_dir(&workspace.root)
        .join("drafts")
        .join(format!("{}.json", draft.draft_id));
    crate::workspace::atomic_write(&path, serde_json::to_string_pretty(draft)?.as_bytes())
}

fn draft_id(context: &AiContextPacket, suggestion: &AiSuggestion) -> String {
    let raw = format!(
        "{}\0{}\0{}\0{}\0{}",
        context.table,
        context.key,
        context.target_language,
        context.source_revision,
        suggestion.translated_text
    );
    hash_text(&raw)[..24].to_string()
}

fn read_game_context(workspace: &Workspace) -> Result<String> {
    let path = ai_dir(&workspace.root).join("game_context.md");
    Ok(fs::read_to_string(path).unwrap_or_default())
}

fn read_context_files(workspace: &Workspace) -> Result<Vec<AiContextFile>> {
    let dir = ai_dir(&workspace.root).join("context");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
            continue;
        };
        files.push(AiContextFile {
            name: name.to_string(),
            text: fs::read_to_string(path).unwrap_or_default(),
        });
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(files)
}

fn reference_context_with_tokens(
    workspace: &Workspace,
    table: &str,
    key: &str,
    language: &str,
    source_analysis: &TokenAnalysis,
) -> Vec<AiReferenceContext> {
    analyze_value_references_from_analysis(
        workspace,
        table,
        key,
        &workspace.source_language,
        source_analysis,
    )
    .into_iter()
    .filter_map(|edge| reference_context_edge(workspace, language, edge))
    .collect()
}

fn reference_context_edge(
    workspace: &Workspace,
    language: &str,
    edge: crate::references::ReferenceEdge,
) -> Option<AiReferenceContext> {
    match edge.to {
        ReferenceTarget::Csv { table, key } if edge.status == "ok" => {
            let entry = workspace.entry(&table, &key)?;
            Some(AiReferenceContext {
                table,
                key,
                source_text: entry
                    .values
                    .get(&workspace.source_language)
                    .cloned()
                    .or_else(|| entry.format.clone())
                    .unwrap_or_default(),
                target_text: entry.values.get(language).cloned().unwrap_or_default(),
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::{StringEntry, StringTable};
    use std::collections::BTreeMap;

    fn test_workspace(root: std::path::PathBuf) -> Workspace {
        let mut values = BTreeMap::new();
        values.insert("English(en)".to_string(), "Gain {count} mana".to_string());
        values.insert("French(fr)".to_string(), String::new());
        let entry = StringEntry {
            key: "gain".to_string(),
            id: "1".to_string(),
            is_dynamic: false,
            is_link: None,
            values,
            format: None,
        };
        let mut entries = BTreeMap::new();
        entries.insert("gain".to_string(), entry);
        let mut tables = BTreeMap::new();
        tables.insert(
            "ui".to_string(),
            StringTable {
                key: "ui".to_string(),
                path: None,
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
                order: vec!["gain".to_string()],
            },
        );
        Workspace {
            root,
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            gabkit: None,
            locs: vec![],
            refs: vec![],
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: Default::default(),
        }
    }

    #[test]
    fn ai_validation_catches_missing_placeholder() {
        let dir = tempfile::tempdir().unwrap();
        let ws = test_workspace(dir.path().to_path_buf());
        ensure_ai_seed_files(&ws.root).unwrap();
        let context = build_ai_context(&ws, "ui", "gain", "French(fr)").unwrap();
        let diagnostics = validate_ai_suggestion(
            &ws,
            &context,
            &AiSuggestion {
                translated_text: "Gagne du mana".to_string(),
                notes: String::new(),
                glossary_terms_used: vec![],
                warnings: vec![],
                confidence: 0.8,
                preserved_syntax: vec![],
            },
        )
        .unwrap();
        assert!(diagnostics
            .iter()
            .any(|item| item.code == "ai_missing_placeholder"));
    }

    #[test]
    fn accepting_orphaned_draft_identifies_full_row_and_recovery() {
        let dir = tempfile::tempdir().unwrap();
        let mut ws = test_workspace(dir.path().to_path_buf());
        let context = build_ai_context(&ws, "ui", "gain", "French(fr)").unwrap();
        let draft = store_ai_draft(
            &ws,
            context,
            AiSuggestion {
                translated_text: "Gagnez {count} mana".to_string(),
                notes: String::new(),
                glossary_terms_used: vec![],
                warnings: vec![],
                confidence: 0.9,
                preserved_syntax: vec!["{count}".to_string()],
            },
            "test",
            "test-model",
            None,
        )
        .unwrap();
        ws.table_mut("ui").unwrap().entries.remove("gain");

        let error = accept_ai_draft(&mut ws, &draft.draft_id).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("ui#gain"));
        assert!(message.contains("French(fr)"));
        assert!(message.contains("discard this draft or regenerate"));
    }
}
