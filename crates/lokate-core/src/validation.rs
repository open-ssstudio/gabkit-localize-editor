use crate::diagnostics::{Diagnostic, DiagnosticReport, Severity};
use crate::glossary::{glossary_diagnostics, load_glossary};
use crate::history::{ai_dir, source_text};
use crate::link_manifest::build_link_manifest_report;
use crate::references::{build_reference_report_with_tokens, ReferenceReport};
use crate::sprites::load_sprite_catalog;
use crate::token_cache::{
    placeholder_counts_from_analysis, TextTokenCache, TokenAnalysis, TokenLocation,
};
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
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    validate_workspace_with_tokens(workspace, &mut token_cache)
}

pub fn validate_workspace_with_tokens(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
) -> DiagnosticReport {
    let refs = build_reference_report_with_tokens(workspace, token_cache);
    validate_workspace_with_reference_report(workspace, token_cache, &refs)
}

pub fn validate_workspace_with_reference_report(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    refs: &ReferenceReport,
) -> DiagnosticReport {
    let mut report = workspace.load_report.clone();
    validate_syntax(workspace, &mut report, token_cache);
    validate_sprites(workspace, &mut report);
    validate_placeholders(workspace, &mut report, token_cache);
    validate_references_from_report(refs, &mut report);
    let link_report = build_link_manifest_report(workspace, token_cache);
    report.diagnostics.extend(link_report.diagnostics);
    validate_glossary_terms(workspace, &mut report);
    report
        .diagnostics
        .extend(crate::gabkit::validate_gabkit(workspace, token_cache));
    report
}

pub fn preview_row(
    workspace: &Workspace,
    table_key: &str,
    row_key: &str,
    language: &str,
    draft_value: Option<&str>,
) -> crate::workspace::Result<PreviewResult> {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    preview_row_with_tokens(
        workspace,
        &mut token_cache,
        table_key,
        row_key,
        language,
        draft_value,
    )
}

pub fn preview_row_with_tokens(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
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
    let editable_analysis = if draft_value.is_some() {
        token_cache.analysis_for_text(&editable)
    } else if entry.values.contains_key(language) {
        token_cache.analysis_for_location_or_text(
            &TokenLocation::language(&table.key, row_key, language),
            &editable,
        )
    } else if entry.format.is_some() {
        token_cache
            .analysis_for_location_or_text(&TokenLocation::format(&table.key, row_key), &editable)
    } else {
        token_cache.analysis_for_text(&editable)
    };
    for malformed in editable_analysis.malformed {
        diagnostics.push(
            Diagnostic::error(
                "malformed_syntax",
                format!("{}: {}", malformed.message, malformed.raw),
            )
            .at_entry(&table.key, row_key, Some(language))
            .at_span(malformed.span),
        );
    }

    let output_value = crate::generation::resolve_value_with_tokens(
        workspace,
        token_cache,
        &table.key,
        &editable,
        language,
    );
    let source_analysis = if entry.values.contains_key(&workspace.source_language) {
        token_cache.analysis_for_location_or_text(
            &TokenLocation::language(&table.key, row_key, &workspace.source_language),
            &source_value,
        )
    } else if entry.format.is_some() {
        token_cache.analysis_for_location_or_text(
            &TokenLocation::format(&table.key, row_key),
            &source_value,
        )
    } else {
        token_cache.analysis_for_text(&source_value)
    };
    let mappings = placeholder_mappings(&source_analysis);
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

fn validate_syntax(
    workspace: &Workspace,
    report: &mut DiagnosticReport,
    token_cache: &mut TextTokenCache,
) {
    for table in workspace.tables.values() {
        for entry in table.entries.values() {
            for (language, value) in &entry.values {
                let analysis = token_cache.analysis_for_location_or_text(
                    &TokenLocation::language(&table.key, &entry.key, language),
                    value,
                );
                validate_value_syntax(report, &table.key, &entry.key, Some(language), &analysis);
            }
            if let Some(format) = &entry.format {
                let analysis = token_cache.analysis_for_location_or_text(
                    &TokenLocation::format(&table.key, &entry.key),
                    format,
                );
                validate_value_syntax(report, &table.key, &entry.key, None, &analysis);
            }
        }
    }
}

fn validate_value_syntax(
    report: &mut DiagnosticReport,
    table: &str,
    key: &str,
    language: Option<&str>,
    analysis: &TokenAnalysis,
) {
    for malformed in &analysis.malformed {
        report.push(
            Diagnostic::error(
                "malformed_syntax",
                format!("{}: {}", malformed.message, malformed.raw),
            )
            .at_entry(table, key, language)
            .at_span(malformed.span),
        );
    }
}

fn validate_placeholders(
    workspace: &Workspace,
    report: &mut DiagnosticReport,
    token_cache: &mut TextTokenCache,
) {
    let dynamic_entries = workspace
        .tables
        .values()
        .filter(|table| table.is_translator)
        .flat_map(|table| {
            table
                .entries
                .values()
                .filter(|entry| entry.is_dynamic)
                .map(|entry| (table.key.as_str(), entry.key.as_str()))
        })
        .collect::<BTreeSet<_>>();
    for table in workspace
        .tables
        .values()
        .filter(|table| table.is_translator)
    {
        for entry in table.entries.values() {
            let Some(source) = entry.values.get(&workspace.source_language) else {
                continue;
            };
            let source_analysis = token_cache.analysis_for_location_or_text(
                &TokenLocation::language(&table.key, &entry.key, &workspace.source_language),
                source,
            );
            let source_counts = placeholder_counts_from_analysis(&source_analysis);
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
                let target_analysis = token_cache.analysis_for_location_or_text(
                    &TokenLocation::language(&table.key, &entry.key, language),
                    target,
                );
                let target_counts = placeholder_counts_from_analysis(&target_analysis);
                // A translation uses each placeholder as often as the source does.
                let mut missing_set = Vec::<(String, usize, usize)>::new();
                let mut extra_set = Vec::<(String, usize, usize)>::new();
                let names = source_counts
                    .keys()
                    .chain(target_counts.keys())
                    .collect::<BTreeSet<_>>();
                for name in names {
                    let wanted = source_counts.get(name).copied().unwrap_or(0);
                    let found = target_counts.get(name).copied().unwrap_or(0);
                    match found.cmp(&wanted) {
                        std::cmp::Ordering::Less => missing_set.push((name.clone(), wanted, found)),
                        std::cmp::Ordering::Greater => {
                            extra_set.push((name.clone(), wanted, found))
                        }
                        std::cmp::Ordering::Equal => {}
                    }
                }
                // A translation keeps the source's number format per argument: the same sample
                // with another specifier is one mistake, not a missing and an extra placeholder.
                for missing in std::mem::take(&mut missing_set) {
                    let base = crate::number_format::split_spec(&missing.0).0;
                    let pair = (missing.2 == 0)
                        .then(|| {
                            extra_set.iter().position(|extra| {
                                extra.1 == 0 && crate::number_format::split_spec(&extra.0).0 == base
                            })
                        })
                        .flatten();
                    match pair {
                        Some(position) => {
                            let extra = extra_set.remove(position).0;
                            report.push(
                                Diagnostic::error(
                                    "gabkit_argument_spec_mismatch",
                                    format!(
                                        "Translation writes {{{extra}}} but the source has {{{}}}; keep the source's number format.",
                                        missing.0
                                    ),
                                )
                                .at_entry(&table.key, &entry.key, Some(language)),
                            );
                        }
                        None => missing_set.push(missing),
                    }
                }
                for (missing, wanted, found) in &missing_set {
                    let message = if *found == 0 {
                        format!("Translation is missing required placeholder {{{missing}}}")
                    } else {
                        format!(
                            "Translation uses placeholder {{{missing}}} {found} time(s), but the source uses it {wanted}"
                        )
                    };
                    report.push(Diagnostic::error("missing_placeholder", message).at_entry(
                        &table.key,
                        &entry.key,
                        Some(language),
                    ));
                }
                for (extra, wanted, found) in &extra_set {
                    let message = if *wanted == 0 {
                        format!(
                            "Translation contains placeholder {{{extra}}} not present in source"
                        )
                    } else {
                        format!(
                            "Translation uses placeholder {{{extra}}} {found} time(s), but the source uses it {wanted}"
                        )
                    };
                    let diagnostic =
                        if dynamic_entries.contains(&(table.key.as_str(), entry.key.as_str())) {
                            Diagnostic::error("extra_placeholder", message)
                        } else {
                            Diagnostic::warning("extra_placeholder", message)
                        };
                    report.push(diagnostic.at_entry(&table.key, &entry.key, Some(language)));
                }
            }
        }
    }
}

fn validate_sprites(workspace: &Workspace, report: &mut DiagnosticReport) {
    let sprites = sprite_names(workspace);
    if sprites.is_empty() {
        return;
    }
    for table in workspace.tables.values() {
        for entry in table.entries.values() {
            for (language, value) in &entry.values {
                validate_value_sprites(
                    report,
                    &table.key,
                    &entry.key,
                    Some(language),
                    value,
                    &sprites,
                );
            }
            if let Some(format) = &entry.format {
                validate_value_sprites(report, &table.key, &entry.key, None, format, &sprites);
            }
        }
    }
}

fn validate_value_sprites(
    report: &mut DiagnosticReport,
    table: &str,
    key: &str,
    language: Option<&str>,
    value: &str,
    sprites: &BTreeSet<String>,
) {
    for (name, span) in sprite_references(value) {
        if sprites.contains(&name) {
            continue;
        }
        let suggestion = closest_sprite_name(&name, sprites);
        let message = suggestion
            .as_deref()
            .map(|item| format!("Sprite \"{name}\" does not exist. Did you mean \"{item}\"?"))
            .unwrap_or_else(|| format!("Sprite \"{name}\" does not exist."));
        report.push(
            Diagnostic::error("missing_sprite", message)
                .at_entry(table, key, language)
                .at_span(span),
        );
    }
}

fn sprite_names(workspace: &Workspace) -> BTreeSet<String> {
    load_sprite_catalog(&workspace.root)
        .unwrap_or_default()
        .into_iter()
        .map(|entry| entry.name)
        .collect()
}

fn sprite_references(value: &str) -> Vec<(String, (usize, usize))> {
    let mut refs = Vec::new();
    let mut search_from = 0;
    while let Some(offset) = value[search_from..].find("<sprite") {
        let start = search_from + offset;
        let Some(end_offset) = value[start..].find('>') else {
            break;
        };
        let end = start + end_offset + 1;
        let tag = &value[start..end];
        if let Some(name) = sprite_name_from_tag(tag) {
            refs.push((name, (start, end)));
        }
        search_from = end;
    }
    refs
}

fn sprite_name_from_tag(tag: &str) -> Option<String> {
    let attrs = tag.strip_prefix("<sprite")?.trim_end_matches('>').trim();
    let name_at = attrs.find("name")?;
    let after_name = attrs[name_at + 4..].trim_start();
    let value = after_name.strip_prefix('=')?.trim_start();
    if let Some(rest) = value.strip_prefix('"') {
        return rest
            .split('"')
            .next()
            .filter(|name| !name.is_empty())
            .map(str::to_string);
    }
    if let Some(rest) = value.strip_prefix('\'') {
        return rest
            .split('\'')
            .next()
            .filter(|name| !name.is_empty())
            .map(str::to_string);
    }
    value
        .split_whitespace()
        .next()
        .map(|name| name.trim_end_matches('/'))
        .filter(|name| !name.is_empty())
        .map(str::to_string)
}

fn closest_sprite_name(name: &str, sprites: &BTreeSet<String>) -> Option<String> {
    let mut best = None::<(usize, String)>;
    let lower = name.to_lowercase();
    for sprite in sprites {
        let score = levenshtein(&lower, &sprite.to_lowercase());
        if score <= 3 || lower == sprite.to_lowercase() {
            match &best {
                Some((best_score, _)) if score >= *best_score => {}
                _ => best = Some((score, sprite.clone())),
            }
        }
    }
    best.map(|(_, sprite)| sprite)
}

fn levenshtein(a: &str, b: &str) -> usize {
    let mut costs = (0..=b.chars().count()).collect::<Vec<_>>();
    for (i, ca) in a.chars().enumerate() {
        let mut last = i;
        costs[0] = i + 1;
        for (j, cb) in b.chars().enumerate() {
            let old = costs[j + 1];
            costs[j + 1] = if ca == cb {
                last
            } else {
                1 + last.min(costs[j]).min(costs[j + 1])
            };
            last = old;
        }
    }
    costs[b.chars().count()]
}

fn validate_references_from_report(refs: &ReferenceReport, report: &mut DiagnosticReport) {
    for edge in &refs.broken {
        let severity = match edge.status.as_str() {
            "malformed" => Severity::Error,
            _ => Severity::Error,
        };
        report.push(Diagnostic {
            severity,
            code: edge.status.clone(),
            message: format!("Broken {} reference {}", edge.kind, edge.raw_text),
            file: None,
            table: Some(edge.from.table.clone()),
            key: Some(edge.from.key.clone()),
            language: Some(edge.from.language.clone()),
            span: Some(edge.span),
        });
    }
}

fn validate_glossary_terms(workspace: &Workspace, report: &mut DiagnosticReport) {
    if !ai_dir(&workspace.root).join("glossary.json").exists() {
        return;
    }
    let Ok(glossary) = load_glossary(workspace) else {
        return;
    };
    for table in workspace
        .tables
        .values()
        .filter(|table| table.is_translator)
    {
        for entry in table.entries.values() {
            let source = source_text(workspace, entry);
            for language in &workspace.languages {
                if language == &workspace.source_language {
                    continue;
                }
                let target = entry.values.get(language).cloned().unwrap_or_default();
                for diagnostic in glossary_diagnostics(
                    workspace, &glossary, &table.key, &entry.key, &source, language, &target,
                ) {
                    report.push(diagnostic);
                }
            }
        }
    }
}

fn placeholder_mappings(source: &TokenAnalysis) -> Vec<PlaceholderMapping> {
    source
        .placeholders
        .iter()
        .enumerate()
        .map(|(index, placeholder)| PlaceholderMapping {
            placeholder: format!("{{{index}}}"),
            value: format!("{{{placeholder}}}"),
        })
        .collect()
}

#[cfg(test)]
mod sprite_validation_tests {
    use super::*;
    use crate::workspace::{StringEntry, StringTable};
    use std::collections::BTreeMap;

    #[test]
    fn validation_recognizes_unity_only_names_and_rejects_unknown_names() {
        let root = tempfile::tempdir().unwrap();
        let sprites_dir = root.path().join("sprites/ui/icons");
        std::fs::create_dir_all(&sprites_dir).unwrap();
        std::fs::write(
            sprites_dir.join("atlas.png.meta"),
            r#"TextureImporter:
  spriteMode: 2
  spriteSheet:
    sprites:
    - serializedVersion: 2
      name: unity_only
      rect:
        x: 1
        y: 2
        width: 3
        height: 4
"#,
        )
        .unwrap();

        let values = BTreeMap::from([(
            "English(en)".to_string(),
            "<sprite name=unity_only> <sprite name=missing>".to_string(),
        )]);
        let workspace = Workspace {
            root: root.path().to_path_buf(),
            languages: vec!["English(en)".to_string()],
            source_language: "English(en)".to_string(),
            gabkit: Default::default(),
            locs: Vec::new(),
            refs: Vec::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::from([(
                "ui".to_string(),
                StringTable {
                    key: "ui".to_string(),
                    path: None,
                    export: None,
                    keyword: None,
                    is_translator: true,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: vec!["English(en)".to_string()],
                    entries: BTreeMap::from([(
                        "row".to_string(),
                        StringEntry {
                            key: "row".to_string(),
                            id: String::new(),
                            is_dynamic: false,
                            is_link: None,
                            values,
                            format: None,
                        },
                    )]),
                    order: vec!["row".to_string()],
                },
            )]),
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        };

        let missing = validate_workspace(&workspace)
            .diagnostics
            .into_iter()
            .filter(|diagnostic| diagnostic.code == "missing_sprite")
            .collect::<Vec<_>>();

        assert_eq!(missing.len(), 1);
        assert!(missing[0].message.contains("missing"));
    }
}
