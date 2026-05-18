use crate::diagnostics::{Diagnostic, DiagnosticReport, Severity};
use crate::parser::{parse_text, placeholders, Token};
use crate::references::build_reference_report;
use crate::workspace::Workspace;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewResult {
    pub table: String,
    pub key: String,
    pub language: String,
    pub source_value: String,
    pub output_value: String,
    pub mappings: Vec<PlaceholderMapping>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceholderMapping {
    pub placeholder: String,
    pub value: String,
}

pub fn validate_workspace(workspace: &Workspace) -> DiagnosticReport {
    let mut report = workspace.load_report.clone();
    validate_syntax(workspace, &mut report);
    validate_placeholders(workspace, &mut report);
    validate_references(workspace, &mut report);
    report
}

pub fn preview_row(
    workspace: &Workspace,
    table_key: &str,
    row_key: &str,
    language: &str,
    draft_value: Option<&str>,
) -> crate::workspace::Result<PreviewResult> {
    let table = workspace.table(table_key).ok_or_else(|| {
        crate::workspace::WorkspaceError::Message(format!("table {table_key} not found"))
    })?;
    let entry = table.entries.get(row_key).ok_or_else(|| {
        crate::workspace::WorkspaceError::Message(format!("key {row_key} not found"))
    })?;
    let source_value = entry
        .values
        .get(&workspace.source_language)
        .cloned()
        .or_else(|| entry.format.clone())
        .unwrap_or_default();
    let editable = draft_value
        .map(str::to_string)
        .or_else(|| entry.values.get(language).cloned())
        .or_else(|| entry.format.clone())
        .unwrap_or_default();

    let mut diagnostics = Vec::new();
    for token in parse_text(&editable) {
        if let Token::Malformed {
            message, span, raw, ..
        } = token
        {
            diagnostics.push(
                Diagnostic::error("malformed_syntax", format!("{message}: {raw}"))
                    .at_entry(&table.key, row_key, Some(language))
                    .at_span(span),
            );
        }
    }

    let output_value = crate::generation::resolve_value(workspace, &table.key, &editable, language);
    let mappings = placeholder_mappings(&source_value);
    Ok(PreviewResult {
        table: table.key.clone(),
        key: row_key.to_string(),
        language: language.to_string(),
        source_value,
        output_value,
        mappings,
        diagnostics,
    })
}

fn validate_syntax(workspace: &Workspace, report: &mut DiagnosticReport) {
    for table in workspace.tables.values() {
        for entry in table.entries.values() {
            for (language, value) in &entry.values {
                validate_value_syntax(report, &table.key, &entry.key, Some(language), value);
            }
            if let Some(format) = &entry.format {
                validate_value_syntax(report, &table.key, &entry.key, None, format);
            }
        }
    }
}

fn validate_value_syntax(
    report: &mut DiagnosticReport,
    table: &str,
    key: &str,
    language: Option<&str>,
    value: &str,
) {
    for token in parse_text(value) {
        if let Token::Malformed {
            message, raw, span, ..
        } = token
        {
            report.push(
                Diagnostic::error("malformed_syntax", format!("{message}: {raw}"))
                    .at_entry(table, key, language)
                    .at_span(span),
            );
        }
    }
}

fn validate_placeholders(workspace: &Workspace, report: &mut DiagnosticReport) {
    for table in workspace
        .tables
        .values()
        .filter(|table| table.is_translator)
    {
        for entry in table.entries.values() {
            let Some(source) = entry.values.get(&workspace.source_language) else {
                continue;
            };
            let source_set = placeholder_set(source);
            for language in &workspace.languages {
                if language == &workspace.source_language {
                    continue;
                }
                let Some(target) = entry.values.get(language) else {
                    continue;
                };
                if target.trim().is_empty() {
                    report.push(
                        Diagnostic::warning("missing_translation", "Target translation is empty")
                            .at_entry(&table.key, &entry.key, Some(language)),
                    );
                    continue;
                }
                let target_set = placeholder_set(target);
                for missing in source_set.difference(&target_set) {
                    report.push(
                        Diagnostic::error(
                            "missing_placeholder",
                            format!("Translation is missing required placeholder {{{missing}}}"),
                        )
                        .at_entry(&table.key, &entry.key, Some(language)),
                    );
                }
                for extra in target_set.difference(&source_set) {
                    report.push(
                        Diagnostic::warning(
                            "extra_placeholder",
                            format!("Translation contains placeholder {{{extra}}} not present in source"),
                        )
                        .at_entry(&table.key, &entry.key, Some(language)),
                    );
                }
            }
        }
    }
}

fn validate_references(workspace: &Workspace, report: &mut DiagnosticReport) {
    let refs = build_reference_report(workspace);
    for edge in refs.broken {
        let severity = match edge.status.as_str() {
            "malformed" => Severity::Error,
            _ => Severity::Error,
        };
        report.push(Diagnostic {
            severity,
            code: edge.status.clone(),
            message: format!("Broken {} reference {}", edge.kind, edge.raw_text),
            file: None,
            table: Some(edge.from.table),
            key: Some(edge.from.key),
            language: Some(edge.from.language),
            span: Some(edge.span),
        });
    }
    for unused in refs.unused {
        report.push(
            Diagnostic::warning(
                "unused_key",
                format!(
                    "{}#{} is not referenced by another row",
                    unused.table, unused.key
                ),
            )
            .at_entry(&unused.table, &unused.key, None),
        );
    }
}

fn placeholder_set(value: &str) -> BTreeSet<String> {
    placeholders(value).into_iter().collect()
}

fn placeholder_mappings(source: &str) -> Vec<PlaceholderMapping> {
    placeholders(source)
        .into_iter()
        .enumerate()
        .map(|(index, placeholder)| PlaceholderMapping {
            placeholder: format!("{{{index}}}"),
            value: format!("{{{placeholder}}}"),
        })
        .collect()
}
