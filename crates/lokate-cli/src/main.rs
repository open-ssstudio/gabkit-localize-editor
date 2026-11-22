use clap::{Parser, Subcommand};
mod operations;
use lokate_app::WorkspaceSessionStore;
use lokate_core::{ImportPreview, Workspace};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

/// Headless localization workspace tools.
/// Exit codes: 0 success, 1 validation/drift/conflicts, 2 usage or operational error.
#[derive(Parser)]
#[command(name = "lokate", version, about)]
struct Cli {
    /// Workspace directory, defaulting to the current directory.
    #[arg(long, short = 'w', global = true, default_value = ".")]
    workspace: PathBuf,
    /// Write one structured JSON result to stdout.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(flatten)]
    Operations(operations::Operations),
    /// Report errors and warnings in canonical workspace files.
    Validate,
    /// Generate the GabKit localization files (tables, dynamic.json, links, styles).
    Generate {
        /// Generate despite validation errors (cannot be combined with --check).
        #[arg(long, conflicts_with = "check")]
        ignore_errors: bool,
        /// Compare temporary generated files with workspace outputs without writing.
        #[arg(long)]
        check: bool,
    },
    /// Print the canonical CSV source path for a table or alias.
    Path { table: String },
    /// List a table's rows.
    Rows {
        table: String,
        #[arg(long)]
        language: Option<String>,
    },
    /// Read a row's canonical values.
    Get { table: String, key: String },
    /// Resolve a row for a language, optionally previewing replacement text.
    Preview {
        table: String,
        key: String,
        language: String,
        #[arg(long)]
        draft: Option<String>,
    },
    /// Report translations that are stale against current source text.
    Stale,
    /// Clear a stale write lock, or explicitly override a current lock.
    Unlock {
        #[arg(long)]
        force: bool,
    },
    /// Undo the latest edit, or inspect persisted undo and redo history.
    Undo {
        #[arg(long)]
        history: bool,
    },
    /// Reapply the latest undone edit.
    Redo,
    /// Exchange translator packages.
    Package {
        #[command(subcommand)]
        command: PackageCommand,
    },
}

#[derive(Subcommand)]
enum PackageCommand {
    Export {
        table: String,
        language: String,
        output: PathBuf,
    },
    Preview {
        package: PathBuf,
    },
    Import {
        package: PathBuf,
    },
    Merge {
        directory: PathBuf,
    },
}

struct Outcome {
    value: Value,
    code: u8,
    summary: String,
}
fn outcome(value: impl Serialize, code: u8, summary: impl Into<String>) -> Result<Outcome, String> {
    Ok(Outcome {
        value: serde_json::to_value(value).map_err(|e| e.to_string())?,
        code,
        summary: summary.into(),
    })
}
fn load(root: &Path) -> Result<Workspace, String> {
    Workspace::load(root).map_err(|e| e.to_string())
}
fn conflicts(preview: &ImportPreview) -> bool {
    !preview.stale_sources.is_empty()
        || !preview.target_conflicts.is_empty()
        || !preview.unknown_keys.is_empty()
}
fn diagnostic_summary(report: &lokate_core::DiagnosticReport) -> String {
    let mut summary = format!(
        "{} error(s), {} warning(s)",
        report.error_count(),
        report.warning_count()
    );
    for diagnostic in &report.diagnostics {
        summary.push_str(&format!(
            "\n{:?} {}: {}",
            diagnostic.severity, diagnostic.code, diagnostic.message
        ));
        if let Some(table) = &diagnostic.table {
            summary.push_str(&format!(" [{table}"));
            if let Some(key) = &diagnostic.key {
                summary.push_str(&format!("#{key}"));
            }
            if let Some(language) = &diagnostic.language {
                summary.push_str(&format!(" {language}"));
            }
            summary.push(']');
        }
    }
    summary
}

fn execute(cli: &Cli) -> Result<Outcome, String> {
    let root = fs::canonicalize(&cli.workspace)
        .map_err(|e| format!("{}: {e}", cli.workspace.display()))?;
    let path = root.to_string_lossy().into_owned();
    let state = WorkspaceSessionStore::with_frontend("cli");
    match &cli.command {
        Command::Operations(command) => operations::execute(command, &state, &root),
        Command::Unlock { force } => {
            let removed = lokate_app::unlock_workspace(&root, *force)?;
            let summary = match &removed {
                Some(holder) => format!(
                    "Removed {} lock held by {} (pid {}, since {})",
                    if holder.stale { "stale" } else { "workspace" },
                    holder.frontend,
                    holder.pid,
                    holder.timestamp
                ),
                None => "No workspace lock exists".into(),
            };
            outcome(removed, 0, summary)
        }
        Command::Undo { history: true } => {
            let result = serde_json::to_value(lokate_app::undo_history(&state, path, None)?)
                .map_err(|e| e.to_string())?;
            let items = result["items"]
                .as_array()
                .ok_or("Invalid undo history result")?;
            let summary = if items.is_empty() {
                "No undo or redo history".into()
            } else {
                items
                    .iter()
                    .map(|item| {
                        format!(
                            "{}: {} ({})",
                            item["state"].as_str().unwrap_or_default(),
                            item["transaction"]["label"].as_str().unwrap_or_default(),
                            item["transaction"]["origin"].as_str().unwrap_or_default()
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            outcome(result, 0, summary)
        }
        Command::Undo { history: false } => outcome(
            lokate_app::undo_last(&state, path)?,
            0,
            "Undid the latest edit",
        ),
        Command::Redo => outcome(
            lokate_app::redo_last(&state, path)?,
            0,
            "Redid the latest edit",
        ),
        Command::Validate => {
            let report = lokate_core::validate_workspace(&load(&root)?);
            let summary = diagnostic_summary(&report);
            outcome(&report, u8::from(report.has_errors()), summary)
        }
        Command::Generate {
            ignore_errors,
            check,
        } => {
            let workspace = load(&root)?;
            let report = lokate_core::validate_workspace(&workspace);
            if report.has_errors() && (*check || !ignore_errors) {
                return outcome(
                    &report,
                    1,
                    format!("Generation blocked: {}", diagnostic_summary(&report)),
                );
            }
            if *check {
                return check_outputs(&workspace);
            }
            let result = lokate_app::generate_workspace(&state, path, Some(*ignore_errors))?;
            let mut summary = format!("Generated {} file(s)", result.generated_files.len());
            for warning in &result.warnings {
                summary.push_str(&format!("\n{warning}"));
            }
            outcome(result, 0, summary)
        }
        Command::Path { table } => {
            let workspace = load(&root)?;
            let table = workspace
                .table(table)
                .ok_or_else(|| format!("Table {table} not found"))?;
            let source = table
                .path
                .as_ref()
                .ok_or_else(|| format!("Table {} has no source path", table.key))?;
            let source = root.join(source).display().to_string();
            outcome(&source, 0, &source)
        }
        Command::Rows { table, language } => {
            let rows = lokate_app::list_rows(&state, path, table.clone(), language.clone())?;
            let summary = format!(
                "{} row(s)\n{}",
                rows.len(),
                rows.iter()
                    .map(|r| format!("{}\t{}", r.key, r.source))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            outcome(rows, 0, summary)
        }
        Command::Get { table, key } => {
            let row = lokate_app::get_row(&state, path, table.clone(), key.clone())?;
            let summary = format!(
                "{}#{}\n{}",
                table,
                key,
                row.values
                    .iter()
                    .map(|(lang, value)| format!("{lang}: {value}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            outcome(row, 0, summary)
        }
        Command::Preview {
            table,
            key,
            language,
            draft,
        } => {
            let result = lokate_app::preview_row(
                &state,
                path,
                table.clone(),
                key.clone(),
                language.clone(),
                draft.clone(),
            )?;
            let summary = result.output_value.clone();
            outcome(result, 0, summary)
        }
        Command::Stale => {
            let result = lokate_app::stale_report(&state, path)?;
            let summary = format!(
                "{} stale, {} missing, {} up to date",
                result.stale.len(),
                result.missing.len(),
                result.up_to_date
            );
            outcome(result, 0, summary)
        }
        Command::Package { command } => {
            match command {
                PackageCommand::Export {
                    table,
                    language,
                    output,
                } => {
                    let result = lokate_app::export_translator_package(
                        &state,
                        path,
                        table.clone(),
                        language.clone(),
                        output.to_string_lossy().into_owned(),
                    )?;
                    let summary =
                        format!("Exported {} row(s) to {}", result.rows, result.package_dir);
                    outcome(result, 0, summary)
                }
                PackageCommand::Preview { package } | PackageCommand::Import { package } => {
                    let preview = lokate_core::import_preview(&load(&root)?, package)
                        .map_err(|e| e.to_string())?;
                    let blocked = conflicts(&preview);
                    if matches!(command, PackageCommand::Preview { .. }) || blocked {
                        let summary = format!("{} changed, {} stale source(s), {} target conflict(s), {} unknown key(s)", preview.changed_rows, preview.stale_sources.len(), preview.target_conflicts.len(), preview.unknown_keys.len());
                        return outcome(preview, u8::from(blocked), summary);
                    }
                    let result = lokate_app::import_translator_package(
                        &state,
                        path,
                        package.to_string_lossy().into_owned(),
                    )?;
                    let summary = format!("Imported {} row(s)", result.updated_rows);
                    outcome(result, 0, summary)
                }
                PackageCommand::Merge { directory } => {
                    let result = lokate_app::merge_translator_packages(
                        &state,
                        path,
                        directory.to_string_lossy().into_owned(),
                    )?;
                    let result = serde_json::to_value(result).map_err(|error| error.to_string())?;
                    let imported = result["imported"]
                        .as_array()
                        .ok_or("Invalid package merge result")?
                        .len();
                    let skipped = result["skipped"]
                        .as_array()
                        .ok_or("Invalid package merge result")?
                        .len();
                    let summary = format!("Imported {} package(s), skipped {}", imported, skipped);
                    let code = u8::from(skipped != 0);
                    outcome(result, code, summary)
                }
            }
        }
    }
}

fn check_outputs(workspace: &Workspace) -> Result<Outcome, String> {
    let temporary = tempfile::tempdir().map_err(|e| e.to_string())?;
    let mut generated = lokate_core::generate_workspace_to(workspace, temporary.path(), false)
        .map_err(|e| e.to_string())?;
    let mut differing = Vec::new();
    let mut missing = Vec::new();
    for file in &mut generated.generated_files {
        let generated_path = Path::new(&file.path);
        let relative = generated_path
            .strip_prefix(temporary.path())
            .map_err(|e| e.to_string())?;
        let expected = fs::read(generated_path).map_err(|e| e.to_string())?;
        let relative_string = relative.display().to_string();
        match fs::read(workspace.root.join(relative)) {
            Ok(actual) if actual != expected => differing.push(relative_string),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => missing.push(relative_string),
            Err(e) => return Err(format!("{}: {e}", workspace.root.join(relative).display())),
        }
        file.path = workspace.root.join(relative).display().to_string();
    }
    differing.sort();
    differing.dedup();
    missing.sort();
    missing.dedup();
    // GabKit files of tables that no longer exist; Generate would remove them.
    let mut stale = generated.stale_files.clone();
    stale.sort();
    stale.dedup();
    let current = differing.is_empty() && missing.is_empty() && stale.is_empty();
    let summary = if current {
        format!(
            "All {} generated file(s) are current",
            generated.generated_files.len()
        )
    } else {
        format!(
            "Generated outputs differ:\n{}",
            differing
                .iter()
                .map(|p| format!("changed: {p}"))
                .chain(missing.iter().map(|p| format!("missing: {p}")))
                .chain(stale.iter().map(|p| format!("stale: {p}")))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    let mut json = json!({"generated_files": generated.generated_files, "warnings": generated.warnings, "differing_files": differing, "missing_files": missing, "current": current});
    if !stale.is_empty() {
        // Files of tables that no longer exist; Generate would remove them.
        json["stale_files"] = json!(stale);
    }
    outcome(json, u8::from(!current), summary)
}

fn print_json(value: &Value) -> io::Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value)?;
    writeln!(out)
}

fn main() -> ExitCode {
    let json_requested = std::env::args_os()
        .skip(1)
        .take_while(|arg| arg != "--")
        .any(|arg| arg == "--json");
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            let code = if error.use_stderr() { 2 } else { 0 };
            if json_requested {
                let value = if code == 0 {
                    json!({"help": error.to_string()})
                } else {
                    json!({"error": error.to_string()})
                };
                if let Err(e) = print_json(&value) {
                    eprintln!("{e}");
                    return ExitCode::from(2);
                }
            } else {
                let _ = error.print();
            }
            return ExitCode::from(code);
        }
    };
    match execute(&cli) {
        Ok(result) => {
            if cli.json {
                if let Err(error) = print_json(&result.value) {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            } else {
                println!("{}", result.summary);
            }
            ExitCode::from(result.code)
        }
        Err(error) => {
            if cli.json {
                let _ = print_json(&json!({"error": error}));
            }
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
