use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use lokate_core::{
    build_reference_report, export_package, generate_workspace, import_package, import_preview,
    key_reference_report, preview_row, validate_workspace, Workspace,
};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "lokate")]
#[command(about = "Rust localization workspace manager")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Init {
        workspace: PathBuf,
    },
    Validate {
        workspace: PathBuf,
        #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
    },
    Generate {
        workspace: PathBuf,
    },
    Preview {
        workspace: PathBuf,
        #[arg(long)]
        table: String,
        #[arg(long)]
        key: String,
        #[arg(long)]
        lang: String,
        #[arg(long)]
        draft: Option<String>,
    },
    Refs {
        workspace: PathBuf,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        incoming: bool,
        #[arg(long)]
        outgoing: bool,
        #[arg(long)]
        transitive: bool,
        #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
        format: OutputFormat,
    },
    Export {
        workspace: PathBuf,
        #[arg(long)]
        table: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        out: PathBuf,
    },
    ImportPreview {
        workspace: PathBuf,
        package: PathBuf,
    },
    Import {
        workspace: PathBuf,
        package: PathBuf,
    },
    Stats {
        workspace: PathBuf,
    },
    Doctor {
        workspace: PathBuf,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Init { workspace } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            ws.init_metadata_dirs()
                .context("create .lokate directories")?;
            let _db = lokate_db::LokateDb::open(&workspace).context("open lokate db")?;
            println!("Initialized {}", workspace.display());
        }
        Command::Validate { workspace, format } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            print_report(&validate_workspace(&ws), format)?;
        }
        Command::Generate { workspace } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            let result = generate_workspace(&ws).context("generate workspace")?;
            for file in result.generated_files {
                println!("Generated {} -> {}", file.key, file.path);
            }
        }
        Command::Preview {
            workspace,
            table,
            key,
            lang,
            draft,
        } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            let result = preview_row(&ws, &table, &key, &lang, draft.as_deref())?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        Command::Refs {
            workspace,
            key,
            incoming,
            outgoing,
            transitive,
            format,
        } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            if let Some(key) = key {
                let (table, row_key) = key
                    .split_once('#')
                    .context("key must use table#key format")?;
                let report = key_reference_report(&ws, table, row_key);
                if matches!(format, OutputFormat::Json) {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    println!("Key {}", report.key);
                    if incoming || (!outgoing && !transitive) {
                        println!("Incoming: {}", report.incoming.len());
                        for edge in &report.incoming {
                            println!(
                                "  {}#{} [{}] {}",
                                edge.from.table, edge.from.key, edge.from.language, edge.raw_text
                            );
                        }
                    }
                    if outgoing || (!incoming && !transitive) {
                        println!("Outgoing: {}", report.outgoing.len());
                        for edge in &report.outgoing {
                            println!("  {} -> {:?} ({})", edge.raw_text, edge.to, edge.status);
                        }
                    }
                    if transitive {
                        println!("Transitive incoming: {}", report.transitive_incoming.len());
                        println!("Transitive outgoing: {}", report.transitive_outgoing.len());
                    }
                }
            } else {
                let report = build_reference_report(&ws);
                if matches!(format, OutputFormat::Json) {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    println!("References: {}", report.edges.len());
                    println!("Broken: {}", report.broken.len());
                    println!("Unused: {}", report.unused.len());
                    println!("Cycles: {}", report.cycles.len());
                }
            }
        }
        Command::Export {
            workspace,
            table,
            to,
            out,
        } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            let result = export_package(&ws, &table, &to, &out).context("export package")?;
            println!("Exported {} rows", result.rows);
            println!("CSV: {}", result.csv_path);
            println!("Manifest: {}", result.manifest_path);
        }
        Command::ImportPreview { workspace, package } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            let result = import_preview(&ws, &package).context("preview import")?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        Command::Import { workspace, package } => {
            let mut ws = Workspace::load(&workspace).context("load workspace")?;
            let result = import_package(&mut ws, &package).context("import package")?;
            println!("Updated rows: {}", result.updated_rows);
            for backup in result.backups {
                println!("Backup: {backup}");
            }
        }
        Command::Stats { workspace } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            let rows = ws
                .tables
                .values()
                .map(|table| table.entries.len())
                .sum::<usize>();
            println!("Tables: {}", ws.tables.len());
            println!("Rows: {rows}");
            println!("Languages: {}", ws.languages.len());
        }
        Command::Doctor { workspace } => {
            let ws = Workspace::load(&workspace).context("load workspace")?;
            let report = validate_workspace(&ws);
            println!("Workspace: {}", workspace.display());
            println!("Tables: {}", ws.tables.len());
            println!("Errors: {}", report.error_count());
            println!("Warnings: {}", report.warning_count());
            if report.has_errors() {
                anyhow::bail!("doctor found validation errors");
            }
        }
    }
    Ok(())
}

fn print_report(report: &lokate_core::DiagnosticReport, format: OutputFormat) -> Result<()> {
    if matches!(format, OutputFormat::Json) {
        println!("{}", serde_json::to_string_pretty(report)?);
        return Ok(());
    }
    if report.diagnostics.is_empty() {
        println!("Workspace validation passed.");
    } else {
        for diagnostic in &report.diagnostics {
            println!(
                "[{:?}] {}: {}{}{}",
                diagnostic.severity,
                diagnostic.code,
                diagnostic.message,
                diagnostic
                    .table
                    .as_ref()
                    .map(|table| format!(" ({table}"))
                    .unwrap_or_default(),
                diagnostic
                    .key
                    .as_ref()
                    .map(|key| format!("#{key})"))
                    .unwrap_or_default()
            );
        }
    }
    if report.has_errors() {
        anyhow::bail!("validation failed with {} error(s)", report.error_count());
    }
    Ok(())
}
