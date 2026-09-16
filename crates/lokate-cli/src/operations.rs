use super::{outcome, Outcome};
use clap::{Args, Subcommand};
use lokate_app::{self as app, CodexAppServerState, WorkspaceSessionStore};
use serde::{de::DeserializeOwned, Deserialize};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Subcommand)]
pub enum Operations {
    /// Create, update, duplicate, and delete canonical rows.
    Row {
        #[command(subcommand)]
        command: RowCommand,
    },
    /// Inspect references and manage reference aliases.
    Refs {
        #[command(subcommand)]
        command: RefsCommand,
    },
    /// Inspect and save configured JSON reference files.
    Json {
        #[command(subcommand)]
        command: JsonCommand,
    },
    /// Read or replace rich-text style definitions.
    Style {
        #[command(subcommand)]
        command: DataCommand,
    },
    /// Read or update local row workflow metadata.
    Workflow {
        #[command(subcommand)]
        command: WorkflowCommand,
    },
    /// Initialize tracked history or inspect a key's history.
    History {
        #[command(subcommand)]
        command: HistoryCommand,
    },
    /// Create and compare localization releases.
    Release {
        #[command(subcommand)]
        command: ReleaseCommand,
    },
    /// Inspect and reconcile localization changes.
    Changes {
        #[command(subcommand)]
        command: ChangesCommand,
    },
    /// Build AI context and manage reviewed translation drafts.
    Ai {
        #[command(subcommand)]
        command: AiCommand,
    },
    /// Read, save, generate, and translate glossary terms.
    Glossary {
        #[command(subcommand)]
        command: KnowledgeCommand,
    },
    /// Read, save, or generate the game context.
    GameContext {
        #[command(subcommand)]
        command: GameContextCommand,
    },
}

#[derive(Args)]
pub struct Input {
    /// JSON literal, or @path to a UTF-8 JSON file.
    #[arg(long, value_name = "JSON_OR_@FILE")]
    input_json: String,
}
impl Input {
    fn parse<T: DeserializeOwned>(&self) -> Result<T, String> {
        let text = match self.input_json.strip_prefix('@') {
            Some(path) => fs::read_to_string(path)
                .map_err(|error| format!("Cannot read JSON input {path}: {error}"))?,
            None => self.input_json.clone(),
        };
        serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|error| format!("Invalid --input-json: {error}"))
    }
}

#[derive(Args)]
pub struct Cell {
    table: String,
    key: String,
    language: String,
}
#[derive(Args)]
pub struct Key {
    table: String,
    key: String,
}

#[derive(Subcommand)]
pub enum RowCommand {
    /// Update a translator cell: {table,key,language,value,new_key?,id?}.
    Set(Input),
    /// Create a translator row: {table,key,language,value,id?}.
    Create(Input),
    /// Update a format row: {table,key,value,new_key?}.
    SetFormat(Input),
    /// Create a format row: {table,key,value}.
    CreateFormat(Input),
    Delete(Key),
    Duplicate {
        table: String,
        key: String,
        new_key: String,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TranslatorInput {
    table: String,
    key: String,
    language: String,
    value: String,
    #[serde(default)]
    new_key: Option<String>,
    #[serde(default)]
    id: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FormatInput {
    table: String,
    key: String,
    value: String,
    #[serde(default)]
    new_key: Option<String>,
}

#[derive(Subcommand)]
pub enum RefsCommand {
    Report,
    /// Find completion candidates for inline references.
    Complete {
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        limit: Option<usize>,
    },
    /// List configured sprites.
    Sprites,
    Key(Key),
    Aliases,
    SaveAliases(Input),
}
#[derive(Subcommand)]
pub enum JsonCommand {
    List,
    Save {
        key: String,
        #[command(flatten)]
        input: Input,
    },
}
#[derive(Subcommand)]
pub enum DataCommand {
    Get,
    Save(Input),
}
#[derive(Subcommand)]
pub enum WorkflowCommand {
    Get(Cell),
    Set(Input),
}
#[derive(Subcommand)]
pub enum HistoryCommand {
    Init,
    Key(Key),
}
#[derive(Subcommand)]
pub enum ReleaseCommand {
    List,
    Create {
        version: String,
        #[arg(long)]
        note: Option<String>,
    },
    Diff {
        version: String,
    },
}
#[derive(Subcommand)]
pub enum ChangesCommand {
    Summary {
        #[arg(long)]
        release: Option<String>,
    },
    /// Hydrate values for [{table,key,entry_uid?}, ...].
    Rows {
        #[arg(long)]
        release: Option<String>,
        #[command(flatten)]
        input: Input,
    },
    /// Reconcile [{table,key,language}, ...] with mode mark_current or all_current.
    Reconcile {
        #[arg(long, value_parser = ["mark_current", "all_current"])]
        mode: String,
        #[command(flatten)]
        input: Input,
    },
}
#[derive(Subcommand)]
pub enum AiCommand {
    /// List built-in OpenAI API models without starting browser sign-in.
    Models,
    Context(Cell),
    Prompt(Cell),
    Suggest {
        #[command(flatten)]
        cell: Cell,
        #[arg(long)]
        model: Option<String>,
    },
    /// Suggest translations for [{table,key,language}, ...].
    #[command(alias = "suggest-batch")]
    Batch {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        model: Option<String>,
    },
    Drafts,
    Accept {
        draft_id: String,
    },
    Reject {
        draft_id: String,
        #[arg(long)]
        note: Option<String>,
    },
}
#[derive(Subcommand)]
pub enum KnowledgeCommand {
    Get,
    /// Save a glossary object containing terms.
    Save(Input),
    Generate {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        model: Option<String>,
    },
    Translate {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        model: Option<String>,
    },
}
#[derive(Subcommand)]
pub enum GameContextCommand {
    Get,
    /// Save a JSON string as game context.
    Save(Input),
    /// Generate from {glossary?:{terms:[]},current_context?:"..."}.
    Generate {
        #[command(flatten)]
        input: Input,
        #[arg(long)]
        model: Option<String>,
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GameContextInput {
    #[serde(default)]
    glossary: GlossaryInput,
    #[serde(default)]
    current_context: String,
}

// Core deserialization is compatibility-oriented. CLI replacement inputs must
// reject misspelled fields before an app operation can overwrite saved data.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct GlossaryInput {
    terms: Vec<GlossaryTermInput>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GlossaryTermInput {
    source: String,
    #[serde(default)]
    meaning: String,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    locked: bool,
    #[serde(default)]
    translations: BTreeMap<String, String>,
}

impl From<GlossaryInput> for lokate_core::Glossary {
    fn from(input: GlossaryInput) -> Self {
        Self {
            terms: input
                .terms
                .into_iter()
                .map(|term| lokate_core::GlossaryTerm {
                    source: term.source,
                    meaning: term.meaning,
                    notes: term.notes,
                    locked: term.locked,
                    translations: term.translations,
                })
                .collect(),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StyleInput {
    #[serde(default)]
    color: String,
    #[serde(default)]
    style: String,
    #[serde(default)]
    size: String,
    #[serde(default)]
    start: String,
    #[serde(default)]
    end: String,
}

impl From<StyleInput> for lokate_core::StyleEntry {
    fn from(input: StyleInput) -> Self {
        Self {
            color: input.color,
            style: input.style,
            size: input.size,
            start: input.start,
            end: input.end,
        }
    }
}

pub fn execute(
    command: &Operations,
    state: &WorkspaceSessionStore,
    root: &Path,
) -> Result<Outcome, String> {
    let path = root.display().to_string();
    // Constructing this state does not launch a process; CLI AI uses OPENAI_API_KEY.
    let codex = CodexAppServerState::default();
    macro_rules! done {
        ($call:expr, $summary:expr) => {
            outcome($call?, 0, $summary)
        };
    }
    match command {
        Operations::Row { command } => match command {
            RowCommand::Set(input) => {
                let input: TranslatorInput = input.parse()?;
                let current =
                    app::get_row(state, path.clone(), input.table.clone(), input.key.clone())?;
                done!(
                    app::update_translator_cell(
                        state,
                        path,
                        input.table,
                        input.key.clone(),
                        input.new_key.unwrap_or(input.key),
                        input.id.unwrap_or(current.id),
                        input.language,
                        input.value
                    ),
                    "Updated translator cell"
                )
            }
            RowCommand::Create(input) => {
                let input: TranslatorInput = input.parse()?;
                if input.new_key.is_some() {
                    return Err("new_key is only supported by row set".into());
                }
                done!(
                    app::create_translator_row(
                        state,
                        path,
                        input.table,
                        input.key,
                        input.id.unwrap_or_default(),
                        input.language,
                        input.value
                    ),
                    "Created translator row"
                )
            }
            RowCommand::SetFormat(input) => {
                let input: FormatInput = input.parse()?;
                done!(
                    app::update_format_row(
                        state,
                        path,
                        input.table,
                        input.key.clone(),
                        input.new_key.unwrap_or(input.key),
                        input.value
                    ),
                    "Updated format row"
                )
            }
            RowCommand::CreateFormat(input) => {
                let input: FormatInput = input.parse()?;
                if input.new_key.is_some() {
                    return Err("new_key is only supported by row set-format".into());
                }
                done!(
                    app::create_format_row(state, path, input.table, input.key, input.value),
                    "Created format row"
                )
            }
            RowCommand::Delete(key) => done!(
                app::delete_row(state, path, key.table.clone(), key.key.clone()),
                "Deleted row"
            ),
            RowCommand::Duplicate {
                table,
                key,
                new_key,
            } => done!(
                app::duplicate_row(state, path, table.clone(), key.clone(), new_key.clone()),
                "Duplicated row"
            ),
        },
        Operations::Refs { command } => match command {
            RefsCommand::Complete { query, limit } => done!(
                app::completion_items(state, path, query.clone(), *limit),
                "Reference completions loaded"
            ),
            RefsCommand::Sprites => done!(app::sprite_catalog(path), "Sprite catalog loaded"),
            RefsCommand::Report => done!(
                app::analyze_refs(state, path),
                "Reference analysis complete"
            ),
            RefsCommand::Key(key) => done!(
                app::key_refs(state, path, key.table.clone(), key.key.clone()),
                "Key references loaded"
            ),
            RefsCommand::Aliases => done!(app::reference_aliases(path), "Reference aliases loaded"),
            RefsCommand::SaveAliases(input) => done!(
                app::save_reference_aliases(state, path, input.parse()?),
                "Saved reference aliases"
            ),
        },
        Operations::Json { command } => match command {
            JsonCommand::List => done!(app::json_files(state, path), "JSON reference files loaded"),
            JsonCommand::Save { key, input } => done!(
                app::save_json_file(state, path, key.clone(), input.parse()?),
                "Saved JSON reference file"
            ),
        },
        Operations::Style { command } => match command {
            DataCommand::Get => outcome(
                lokate_core::Workspace::load(root)
                    .map_err(|e| e.to_string())?
                    .styles,
                0,
                "Style definitions loaded",
            ),
            DataCommand::Save(input) => {
                let styles: BTreeMap<String, StyleInput> = input.parse()?;
                done!(
                    app::save_styles(
                        state,
                        path,
                        styles
                            .into_iter()
                            .map(|(key, style)| (key, style.into()))
                            .collect()
                    ),
                    "Saved style definitions"
                )
            }
        },
        Operations::Workflow { command } => match command {
            WorkflowCommand::Get(cell) => done!(
                app::get_workflow(
                    path,
                    cell.table.clone(),
                    cell.key.clone(),
                    cell.language.clone()
                ),
                "Workflow metadata loaded"
            ),
            WorkflowCommand::Set(input) => done!(
                app::set_workflow(state, path, input.parse()?),
                "Saved workflow metadata"
            ),
        },
        Operations::History { command } => match command {
            HistoryCommand::Init => done!(
                app::history_init(state, path),
                "Localization history initialized"
            ),
            HistoryCommand::Key(key) => done!(
                app::key_history(state, path, key.table.clone(), key.key.clone()),
                "Key history loaded"
            ),
        },
        Operations::Release { command } => match command {
            ReleaseCommand::List => done!(app::list_releases(path), "Releases loaded"),
            ReleaseCommand::Create { version, note } => done!(
                app::create_release(state, path, version.clone(), note.clone()),
                format!("Created release {version}")
            ),
            ReleaseCommand::Diff { version } => done!(
                app::release_diff(state, path, version.clone()),
                format!("Compared release {version}")
            ),
        },
        Operations::Changes { command } => match command {
            ChangesCommand::Summary { release } => done!(
                app::changes_summary(state, path, release.clone()),
                "Changes summary loaded"
            ),
            ChangesCommand::Rows { release, input } => done!(
                app::changes_row_values(state, path, release.clone(), input.parse()?),
                "Changed row values loaded"
            ),
            ChangesCommand::Reconcile { mode, input } => done!(
                app::changes_reconcile(state, path, mode.clone(), input.parse()?),
                "Changes reconciled"
            ),
        },
        Operations::Ai { command } => match command {
            AiCommand::Models => done!(
                app::list_ai_models(&codex, path, Some(app::AiProviderKind::OpenAiApi)),
                "OpenAI API models loaded"
            ),
            AiCommand::Context(cell) => done!(
                app::ai_context(
                    state,
                    path,
                    cell.table.clone(),
                    cell.key.clone(),
                    cell.language.clone()
                ),
                "AI context prepared"
            ),
            AiCommand::Prompt(cell) => {
                let prompt = app::ai_context_prompt(
                    state,
                    path,
                    cell.table.clone(),
                    cell.key.clone(),
                    cell.language.clone(),
                )?;
                outcome(&prompt, 0, &prompt)
            }
            AiCommand::Suggest { cell, model } => done!(
                app::ai_suggest(
                    state,
                    &codex,
                    path,
                    cell.table.clone(),
                    cell.key.clone(),
                    cell.language.clone(),
                    model.clone()
                ),
                "Created AI draft for review"
            ),
            AiCommand::Batch { input, model } => done!(
                app::ai_suggest_batch(state, &codex, path, input.parse()?, model.clone()),
                "Created AI drafts for review"
            ),
            AiCommand::Drafts => done!(app::ai_drafts(state, path), "AI drafts loaded"),
            AiCommand::Accept { draft_id } => done!(
                app::ai_accept(state, path, draft_id.clone()),
                "Accepted AI draft"
            ),
            AiCommand::Reject { draft_id, note } => done!(
                app::ai_reject(state, path, draft_id.clone(), note.clone()),
                "Rejected AI draft"
            ),
        },
        Operations::Glossary { command } => match command {
            KnowledgeCommand::Get => done!(app::get_glossary(state, path), "Glossary loaded"),
            KnowledgeCommand::Save(input) => done!(
                app::save_glossary(state, path, input.parse::<GlossaryInput>()?.into()),
                "Saved glossary"
            ),
            KnowledgeCommand::Generate { input, model } => done!(
                app::ai_generate_glossary(
                    state,
                    &codex,
                    path,
                    input.parse::<GlossaryInput>()?.into(),
                    model.clone()
                ),
                "Generated glossary proposal"
            ),
            KnowledgeCommand::Translate { input, model } => done!(
                app::ai_translate_glossary(
                    state,
                    &codex,
                    path,
                    input.parse::<GlossaryInput>()?.into(),
                    model.clone()
                ),
                "Translated glossary proposal"
            ),
        },
        Operations::GameContext { command } => match command {
            GameContextCommand::Get => {
                let context = app::get_game_context(state, path)?;
                outcome(&context, 0, &context)
            }
            GameContextCommand::Save(input) => done!(
                app::save_game_context(state, path, input.parse()?),
                "Saved game context"
            ),
            GameContextCommand::Generate { input, model } => {
                let input: GameContextInput = input.parse()?;
                done!(
                    app::ai_generate_game_context(
                        state,
                        &codex,
                        path,
                        input.glossary.into(),
                        input.current_context,
                        model.clone()
                    ),
                    "Generated game context proposal"
                )
            }
        },
    }
}
