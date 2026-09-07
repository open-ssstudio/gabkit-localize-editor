use crate::diagnostics::{DiagnosticReport, Severity};
use crate::dynamic_schema::{
    build_dynamic_schema_report, is_known_dynamic_additional_file, serialize_dynamic_schema,
    DYNAMIC_SCHEMA_RELATIVE_PATH,
};
use crate::link_csharp::build_link_csharp_report;
use crate::link_manifest::{build_link_manifest_report, serialize_link_manifest};
use crate::parser::Token;
use crate::references::json_path;
use crate::token_cache::TextTokenCache;
use crate::validation::validate_workspace_with_tokens;
use crate::workspace::{atomic_write, Workspace, WorkspaceError};
use csv::WriterBuilder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use unicode_general_category::{get_general_category, GeneralCategory};

const COMMON_SYMBOLS: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@[\\]^_`{|}~";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedFile {
    pub key: String,
    pub path: String,
    #[serde(default = "default_generated_file_kind")]
    pub kind: String,
}

fn default_generated_file_kind() -> String {
    "localization".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GenerateResult {
    pub generated_files: Vec<GeneratedFile>,
    pub warnings: Vec<String>,
}

pub fn generate_workspace(
    workspace: &Workspace,
    ignore_errors: bool,
) -> crate::workspace::Result<GenerateResult> {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    generate_workspace_with_tokens(workspace, ignore_errors, &mut token_cache)
}

pub fn generate_workspace_with_tokens(
    workspace: &Workspace,
    ignore_errors: bool,
    token_cache: &mut TextTokenCache,
) -> crate::workspace::Result<GenerateResult> {
    let report = validate_workspace_with_tokens(workspace, token_cache);
    generate_workspace_with_validation_report(workspace, ignore_errors, token_cache, &report)
}

pub fn generate_workspace_with_validation_report(
    workspace: &Workspace,
    ignore_errors: bool,
    token_cache: &mut TextTokenCache,
    report: &DiagnosticReport,
) -> crate::workspace::Result<GenerateResult> {
    if report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        if !ignore_errors {
            return Err(WorkspaceError::Message(format!(
                "generation blocked by {} validation error(s)",
                report.error_count()
            )));
        }
    }

    let mut result = GenerateResult::default();
    if ignore_errors {
        result
            .warnings
            .extend(report.diagnostics.iter().map(|diagnostic| {
                let location = match (&diagnostic.table, &diagnostic.key, &diagnostic.language) {
                    (Some(table), Some(key), Some(language)) => {
                        format!(" ({table}#{key} {language})")
                    }
                    (Some(table), Some(key), None) => format!(" ({table}#{key})"),
                    (Some(table), None, _) => format!(" ({table})"),
                    _ => String::new(),
                };
                format!("{}: {}{}", diagnostic.code, diagnostic.message, location)
            }));
    }
    let mut character_sets = workspace
        .languages
        .iter()
        .map(|language| (language.clone(), BTreeSet::new()))
        .collect::<BTreeMap<_, _>>();
    let mut symbol_characters = common_symbol_characters();
    for table in workspace.tables.values().filter(|table| !table.is_resource) {
        let Some(output) = table.output_path() else {
            continue;
        };

        let mut writer = WriterBuilder::new().from_writer(Vec::new());
        let mut header = vec!["Key".to_string(), "Id".to_string()];
        header.extend(workspace.languages.iter().cloned());
        writer.write_record(header)?;

        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let source = entry
                .values
                .get(&workspace.source_language)
                .map(String::as_str)
                .or(entry.format.as_deref())
                .unwrap_or_default();
            let placeholder_map = if table.is_translator {
                source_placeholder_map_with_tokens(source, token_cache)
            } else {
                BTreeMap::new()
            };
            let mut record = vec![entry.key.clone(), entry.id.clone()];
            for language in &workspace.languages {
                let value = entry
                    .values
                    .get(language)
                    .cloned()
                    .or_else(|| entry.format.clone())
                    .unwrap_or_default();
                let value = compile_placeholders(&value, &placeholder_map);
                let value =
                    resolve_value_with_tokens(workspace, token_cache, &table.key, &value, language);
                if let Some(characters) = character_sets.get_mut(language) {
                    collect_visible_characters(&value, characters, &mut symbol_characters);
                }
                record.push(value);
            }
            writer.write_record(record)?;
        }
        let bytes = writer.into_inner().map_err(|err| {
            WorkspaceError::Message(format!("failed to finish csv writer: {}", err.error()))
        })?;
        let full_path = workspace.root.join(output);
        if full_path.exists() {
            snapshot_file(workspace, &full_path)?;
        }
        atomic_write(&full_path, &bytes)?;
        result.generated_files.push(GeneratedFile {
            key: table.key.clone(),
            path: full_path.display().to_string(),
            kind: "localization".to_string(),
        });
    }
    write_character_sets(workspace, character_sets, symbol_characters, &mut result)?;
    write_dynamic_metadata(workspace, token_cache, report, ignore_errors, &mut result)?;

    let link_report = build_link_manifest_report(workspace, token_cache);
    let link_csharp_report = build_link_csharp_report(workspace, &link_report);
    if !ignore_errors {
        result.warnings.extend(
            link_csharp_report
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == Severity::Warning)
                .map(|diagnostic| {
                    let location = diagnostic
                        .table
                        .as_ref()
                        .map(|table| format!(" ({table})"))
                        .unwrap_or_default();
                    format!("{}: {}{}", diagnostic.code, diagnostic.message, location)
                }),
        );
    }
    for artifact in link_report.artifacts {
        if artifact.has_errors || artifact.manifest.is_none() {
            result.warnings.push(format!(
                "link_manifest_skipped: {} ({})",
                artifact.table, artifact.relative_path
            ));
            continue;
        }
        let manifest = artifact
            .manifest
            .as_ref()
            .expect("checked link manifest presence");
        let bytes = serialize_link_manifest(manifest)?;
        let full_path = workspace.root.join(&artifact.relative_path);
        if full_path.exists() {
            snapshot_file(workspace, &full_path)?;
        }
        atomic_write(&full_path, &bytes)?;
        result.generated_files.push(GeneratedFile {
            key: artifact.table,
            path: full_path.display().to_string(),
            kind: "link_manifest".to_string(),
        });
    }
    if let Some(artifact) = link_csharp_report.artifact {
        let Some(bytes) = artifact.bytes.filter(|_| !artifact.has_errors) else {
            result
                .warnings
                .push(format!("link_csharp_skipped: {}", artifact.relative_path));
            return Ok(result);
        };
        let full_path = workspace.root.join(&artifact.relative_path);
        if full_path.exists() {
            snapshot_file(workspace, &full_path)?;
        }
        atomic_write(&full_path, &bytes)?;
        result.generated_files.push(GeneratedFile {
            key: "lokate_links".to_string(),
            path: full_path.display().to_string(),
            kind: "link_csharp".to_string(),
        });
    }
    Ok(result)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharacterSetTarget {
    Language,
    Symbol,
}

fn common_symbol_characters() -> BTreeSet<char> {
    COMMON_SYMBOLS.chars().collect()
}

fn collect_visible_characters(
    value: &str,
    language_characters: &mut BTreeSet<char>,
    symbol_characters: &mut BTreeSet<char>,
) {
    let mut remaining = value;
    let mut previous_target = None;
    while let Some(tag_start) = remaining.find('<') {
        collect_visible_segment(
            &remaining[..tag_start],
            language_characters,
            symbol_characters,
            &mut previous_target,
        );
        let possible_tag = &remaining[tag_start + 1..];
        let Some(tag_end) = possible_tag.find('>') else {
            collect_visible_segment(
                &remaining[tag_start..],
                language_characters,
                symbol_characters,
                &mut previous_target,
            );
            return;
        };
        let tag_body = &possible_tag[..tag_end];
        let is_rich_text_tag = tag_body
            .trim_start_matches('/')
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphabetic());
        if !is_rich_text_tag {
            collect_character(
                '<',
                language_characters,
                symbol_characters,
                &mut previous_target,
            );
            remaining = possible_tag;
            continue;
        }
        remaining = &possible_tag[tag_end + 1..];
    }
    collect_visible_segment(
        remaining,
        language_characters,
        symbol_characters,
        &mut previous_target,
    );
}

fn collect_visible_segment(
    segment: &str,
    language_characters: &mut BTreeSet<char>,
    symbol_characters: &mut BTreeSet<char>,
    previous_target: &mut Option<CharacterSetTarget>,
) {
    for character in segment.chars() {
        collect_character(
            character,
            language_characters,
            symbol_characters,
            previous_target,
        );
    }
}

fn collect_character(
    character: char,
    language_characters: &mut BTreeSet<char>,
    symbol_characters: &mut BTreeSet<char>,
    previous_target: &mut Option<CharacterSetTarget>,
) {
    use GeneralCategory::*;

    let target = match get_general_category(character) {
        UppercaseLetter | LowercaseLetter | TitlecaseLetter | ModifierLetter | OtherLetter => {
            Some(CharacterSetTarget::Language)
        }
        NonspacingMark | SpacingMark | EnclosingMark => {
            Some(previous_target.unwrap_or(CharacterSetTarget::Language))
        }
        Control | Format | LineSeparator | ParagraphSeparator | Surrogate | Unassigned => None,
        _ => Some(CharacterSetTarget::Symbol),
    };

    match target {
        Some(CharacterSetTarget::Language) => {
            language_characters.insert(character);
        }
        Some(CharacterSetTarget::Symbol) => {
            symbol_characters.insert(character);
        }
        None => {
            *previous_target = None;
            return;
        }
    }
    *previous_target = target;
}

fn write_character_sets(
    workspace: &Workspace,
    character_sets: BTreeMap<String, BTreeSet<char>>,
    symbol_characters: BTreeSet<char>,
    result: &mut GenerateResult,
) -> crate::workspace::Result<()> {
    let output_dir = workspace.root.join("character-set");
    let mut used_stems = BTreeSet::from(["symbol".to_string()]);
    for language in &workspace.languages {
        let stem = unique_language_file_stem(language, &mut used_stems);
        let full_path = output_dir.join(format!("{stem}.txt"));
        let content = character_sets
            .get(language)
            .into_iter()
            .flat_map(|characters| characters.iter())
            .collect::<String>();
        if full_path.exists() {
            snapshot_file(workspace, &full_path)?;
        }
        atomic_write(&full_path, content.as_bytes())?;
        result.generated_files.push(GeneratedFile {
            key: language.clone(),
            path: full_path.display().to_string(),
            kind: "character_set".to_string(),
        });
    }

    let full_path = output_dir.join("symbol.txt");
    let content = symbol_characters.into_iter().collect::<String>();
    if full_path.exists() {
        snapshot_file(workspace, &full_path)?;
    }
    atomic_write(&full_path, content.as_bytes())?;
    result.generated_files.push(GeneratedFile {
        key: "symbol".to_string(),
        path: full_path.display().to_string(),
        kind: "character_set".to_string(),
    });
    Ok(())
}

fn unique_language_file_stem(language: &str, used_stems: &mut BTreeSet<String>) -> String {
    let base_stem = language_file_stem(language);
    let mut stem = base_stem.clone();
    let mut suffix = 2;
    while !used_stems.insert(stem.to_ascii_lowercase()) {
        stem = format!("{base_stem}-{suffix}");
        suffix += 1;
    }
    stem
}

fn write_dynamic_metadata(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    validation_report: &DiagnosticReport,
    ignore_errors: bool,
    result: &mut GenerateResult,
) -> crate::workspace::Result<()> {
    let dynamic_report = build_dynamic_schema_report(workspace, token_cache);
    if dynamic_report.schema.is_none() {
        clear_known_dynamic_artifacts(workspace, None)?;
        return Ok(());
    }

    if !ignore_errors {
        result.warnings.extend(
            dynamic_report
                .diagnostics
                .iter()
                .filter(|diagnostic| diagnostic.severity == Severity::Warning)
                .map(format_diagnostic_warning),
        );
    }

    let dynamic_entry_has_errors = validation_report.diagnostics.iter().any(|diagnostic| {
        diagnostic.severity == Severity::Error
            && diagnostic.table.as_ref().is_some_and(|table| {
                diagnostic.key.as_ref().is_some_and(|key| {
                    dynamic_report
                        .dynamic_entries
                        .contains(&(table.to_ascii_lowercase(), key.clone()))
                })
            })
    });
    if dynamic_report.has_errors() || dynamic_entry_has_errors {
        clear_known_dynamic_artifacts(workspace, None)?;
        result.warnings.push(
            "dynamic_metadata_skipped: opted-in dynamic localization has validation errors"
                .to_string(),
        );
        return Ok(());
    }

    let schema = dynamic_report
        .schema
        .as_ref()
        .expect("checked dynamic schema presence");
    let bytes = serialize_dynamic_schema(schema)?;
    let relative_path = schema
        .unity_additional_file
        .as_deref()
        .expect("validated dynamic schema must use the global analyzer filename");
    clear_known_dynamic_artifacts(workspace, Some(relative_path))?;

    let full_path = workspace.root.join(relative_path);
    if full_path.exists() {
        snapshot_file(workspace, &full_path)?;
    }
    atomic_write(&full_path, &bytes)?;
    result.generated_files.push(GeneratedFile {
        key: "lokate_dynamic".to_string(),
        path: full_path.display().to_string(),
        kind: "dynamic_additional_file".to_string(),
    });
    Ok(())
}

fn format_diagnostic_warning(diagnostic: &crate::Diagnostic) -> String {
    let location = match (&diagnostic.table, &diagnostic.key, &diagnostic.language) {
        (Some(table), Some(key), Some(language)) if !key.is_empty() => {
            format!(" ({table}#{key} {language})")
        }
        (Some(table), Some(key), None) if !key.is_empty() => format!(" ({table}#{key})"),
        (Some(table), _, _) => format!(" ({table})"),
        _ => String::new(),
    };
    format!("{}: {}{}", diagnostic.code, diagnostic.message, location)
}

fn clear_known_dynamic_artifacts(
    workspace: &Workspace,
    keep_additional_file: Option<&str>,
) -> crate::workspace::Result<()> {
    let schema_path = workspace.root.join(DYNAMIC_SCHEMA_RELATIVE_PATH);
    remove_dynamic_artifact(workspace, &schema_path)?;

    let final_directory = workspace.root.join("final");
    if !final_directory.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(final_directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let relative_path = format!("final/{}", entry.file_name().to_string_lossy());
        if !is_known_dynamic_additional_file(&relative_path) {
            continue;
        }
        let should_keep = keep_additional_file
            .is_some_and(|keep| keep.replace('\\', "/").eq_ignore_ascii_case(&relative_path));
        if !should_keep {
            remove_dynamic_artifact(workspace, &entry.path())?;
        }
    }
    Ok(())
}

fn remove_dynamic_artifact(
    workspace: &Workspace,
    path: &std::path::Path,
) -> crate::workspace::Result<()> {
    if !path.exists() {
        return Ok(());
    }
    snapshot_file(workspace, path)?;
    fs::remove_file(path)?;
    Ok(())
}

fn language_file_stem(language: &str) -> String {
    let candidate = language
        .strip_suffix(')')
        .and_then(|without_closing| without_closing.rsplit_once('('))
        .map(|(_, code)| code)
        .filter(|code| !code.trim().is_empty())
        .unwrap_or(language);
    let stem = candidate
        .trim()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    if stem.is_empty() {
        "language".to_string()
    } else {
        stem
    }
}

pub fn resolve_value(
    workspace: &Workspace,
    current_table: &str,
    value: &str,
    language: &str,
) -> String {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    resolve_value_with_tokens(workspace, &mut token_cache, current_table, value, language)
}

pub fn resolve_value_with_tokens(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    current_table: &str,
    value: &str,
    language: &str,
) -> String {
    resolve_value_internal(
        workspace,
        token_cache,
        current_table,
        current_table,
        value,
        language,
        0,
    )
}

pub fn resolve_reference_key_with_tokens(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    current_table: &str,
    key: &str,
    language: &str,
) -> String {
    resolve_reference_key_internal(workspace, token_cache, current_table, key, language, 0)
}

fn resolve_value_internal(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    resolving_table: &str,
    style_table: &str,
    value: &str,
    language: &str,
    depth: usize,
) -> String {
    if depth > 32 {
        return value.to_string();
    }

    let mut output = String::new();
    let mut style_stack = Vec::new();
    for token in token_cache.analysis_for_text(value).tokens {
        match token {
            Token::Literal { value, .. } | Token::Placeholder { raw: value, .. } => {
                output.push_str(&value)
            }
            Token::CsvReference {
                table, key, raw, ..
            } => {
                let resolved_key = resolve_reference_key_internal(
                    workspace,
                    token_cache,
                    resolving_table,
                    &key,
                    language,
                    depth + 1,
                );
                if let Some(entry) = workspace.entry(&table, &resolved_key) {
                    let target_table = workspace.table(&table);
                    let replacement = entry
                        .values
                        .get(language)
                        .or_else(|| entry.values.get(&workspace.source_language))
                        .cloned()
                        .or_else(|| entry.format.clone())
                        .unwrap_or_default();
                    let nested = resolve_value_internal(
                        workspace,
                        token_cache,
                        &table,
                        style_table,
                        &replacement,
                        language,
                        depth + 1,
                    );
                    let nested = if target_table.is_some_and(|table| table.stylize) {
                        wrap_auto_style(workspace, style_table, &nested)
                    } else {
                        nested
                    };
                    output.push_str(&nested);
                } else {
                    output.push_str(&format!("<missing {raw}>"));
                }
            }
            Token::JsonReference {
                file,
                path,
                format,
                raw,
                ..
            } => {
                let replacement = workspace
                    .json_sources
                    .get(&file)
                    .and_then(|value| json_path(value, &path))
                    .map(json_to_string)
                    .map(|value| apply_json_format(&value, format.as_deref()))
                    .unwrap_or_else(|| format!("<ERR_JSON#{raw}>"));
                output.push_str(&replacement);
            }
            Token::FormatExpression { format, args, .. } => {
                let template = resolve_value_internal(
                    workspace,
                    token_cache,
                    resolving_table,
                    style_table,
                    &format,
                    language,
                    depth + 1,
                );
                let source_template = if language == workspace.source_language {
                    template.clone()
                } else {
                    resolve_value_internal(
                        workspace,
                        token_cache,
                        resolving_table,
                        style_table,
                        &format,
                        &workspace.source_language,
                        depth + 1,
                    )
                };
                let resolved_args = args
                    .iter()
                    .map(|arg| {
                        resolve_value_internal(
                            workspace,
                            token_cache,
                            resolving_table,
                            style_table,
                            arg,
                            language,
                            depth + 1,
                        )
                    })
                    .collect::<Vec<_>>();
                output.push_str(&apply_format_args_with_source_template(
                    &template,
                    &source_template,
                    &resolved_args,
                    token_cache,
                ));
            }
            Token::StyleOpen { style, raw, .. } => {
                let style = style.or_else(|| {
                    workspace
                        .table(style_table)
                        .and_then(|table| table.style.clone())
                });
                let Some(style) = style else {
                    output.push_str(&raw);
                    continue;
                };
                style_stack.push(style.clone());
                output.push_str(&style_open(workspace, &style));
            }
            Token::StyleClose { raw, .. } => {
                if let Some(style) = style_stack.pop() {
                    output.push_str(&style_close(workspace, &style));
                } else {
                    output.push_str(&raw);
                }
            }
            Token::Malformed { raw, .. } => output.push_str(&raw),
        }
    }
    output
}

fn resolve_reference_key_internal(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    current_table: &str,
    value: &str,
    language: &str,
    depth: usize,
) -> String {
    if depth > 32 {
        return value.to_string();
    }

    let mut output = String::new();
    for token in token_cache.analysis_for_text(value).tokens {
        match token {
            Token::Literal { value, .. } | Token::Placeholder { raw: value, .. } => {
                output.push_str(&value)
            }
            Token::CsvReference {
                table, key, raw, ..
            } => {
                let resolved_key = resolve_reference_key_internal(
                    workspace,
                    token_cache,
                    current_table,
                    &key,
                    language,
                    depth + 1,
                );
                if let Some(entry) = workspace.entry(&table, &resolved_key) {
                    let replacement = entry
                        .values
                        .get(language)
                        .or_else(|| entry.values.get(&workspace.source_language))
                        .cloned()
                        .or_else(|| entry.format.clone())
                        .unwrap_or_default();
                    output.push_str(&resolve_reference_key_internal(
                        workspace,
                        token_cache,
                        &table,
                        &replacement,
                        language,
                        depth + 1,
                    ));
                } else {
                    output.push_str(&raw);
                }
            }
            Token::JsonReference {
                file,
                path,
                format,
                raw,
                ..
            } => {
                let replacement = workspace
                    .json_sources
                    .get(&file)
                    .and_then(|value| json_path(value, &path))
                    .map(json_to_string)
                    .map(|value| apply_json_format(&value, format.as_deref()))
                    .unwrap_or_else(|| format!("<ERR_JSON#{raw}>"));
                output.push_str(&replacement);
            }
            Token::FormatExpression { format, args, .. } => {
                let template = resolve_reference_key_internal(
                    workspace,
                    token_cache,
                    current_table,
                    &format,
                    language,
                    depth + 1,
                );
                let source_template = if language == workspace.source_language {
                    template.clone()
                } else {
                    resolve_reference_key_internal(
                        workspace,
                        token_cache,
                        current_table,
                        &format,
                        &workspace.source_language,
                        depth + 1,
                    )
                };
                let resolved_args = args
                    .iter()
                    .map(|arg| {
                        resolve_reference_key_internal(
                            workspace,
                            token_cache,
                            current_table,
                            arg,
                            language,
                            depth + 1,
                        )
                    })
                    .collect::<Vec<_>>();
                output.push_str(&apply_format_args_with_source_template(
                    &template,
                    &source_template,
                    &resolved_args,
                    token_cache,
                ));
            }
            Token::StyleOpen { raw, .. }
            | Token::StyleClose { raw, .. }
            | Token::Malformed { raw, .. } => output.push_str(&raw),
        }
    }
    output
}

pub(crate) fn source_placeholder_map_with_tokens(
    source: &str,
    token_cache: &mut TextTokenCache,
) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let mut next = 0usize;
    for token in token_cache.analysis_for_text(source).tokens {
        if let Token::Placeholder { raw, .. } = token {
            map.entry(raw).or_insert_with(|| {
                let value = format!("{{{next}}}");
                next += 1;
                value
            });
        }
    }
    map
}

pub(crate) fn compile_placeholders(value: &str, map: &BTreeMap<String, String>) -> String {
    let mut output = value.to_string();
    for (raw, indexed) in map {
        output = output.replace(raw, indexed);
    }
    output
}

#[cfg(test)]
fn apply_format_args(template: &str, args: &[String]) -> String {
    let mut token_cache = TextTokenCache::new();
    apply_format_args_with_tokens(template, args, &mut token_cache)
}

#[cfg(test)]
fn apply_format_args_with_tokens(
    template: &str,
    args: &[String],
    token_cache: &mut TextTokenCache,
) -> String {
    apply_format_args_with_source_template(template, template, args, token_cache)
}

fn apply_format_args_with_source_template(
    template: &str,
    source_template: &str,
    args: &[String],
    token_cache: &mut TextTokenCache,
) -> String {
    let mut output = template.to_string();
    for (index, arg) in args.iter().enumerate() {
        output = output.replace(&format!("{{{index}}}"), arg);
    }

    let mut source_names = ordered_placeholder_names(source_template, token_cache);
    let target_names = ordered_placeholder_names(template, token_cache);
    for name in target_names {
        if !source_names.contains(&name) {
            source_names.push(name);
        }
    }
    for (index, name) in source_names.iter().enumerate() {
        let Some(arg) = args.get(index) else {
            break;
        };
        output = output.replace(&format!("{{{name}}}"), arg);
    }
    output
}

fn ordered_placeholder_names(template: &str, token_cache: &mut TextTokenCache) -> Vec<String> {
    let mut names = Vec::new();
    for token in token_cache.analysis_for_text(template).tokens {
        if let Token::Placeholder { name, .. } = token {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

fn json_to_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(v) => v.to_string(),
        Value::Number(v) => v.to_string(),
        Value::String(v) => v.clone(),
        _ => value.to_string(),
    }
}

fn apply_json_format(value: &str, format: Option<&str>) -> String {
    let Some(format) = format else {
        return value.to_string();
    };
    if format == "P" {
        return value
            .parse::<f64>()
            .map(|number| format!("{}%", trim_float(number * 100.0)))
            .unwrap_or_else(|_| value.to_string());
    }
    if let Some(width) = format
        .strip_prefix('D')
        .and_then(|v| v.parse::<usize>().ok())
    {
        return value
            .parse::<i64>()
            .map(|number| format!("{number:0width$}"))
            .unwrap_or_else(|_| value.to_string());
    }
    if let Some(offset) = format.strip_prefix('O').and_then(|v| v.parse::<i64>().ok()) {
        return value
            .parse::<i64>()
            .map(|number| (number + offset).to_string())
            .unwrap_or_else(|_| value.to_string());
    }
    value.to_string()
}

fn trim_float(value: f64) -> String {
    let mut text = format!("{value:.6}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}

fn wrap_auto_style(workspace: &Workspace, style_table: &str, value: &str) -> String {
    if value.trim().is_empty() || has_outer_rich_text_wrapper(value) {
        return value.to_string();
    }
    let Some(style) = workspace
        .table(style_table)
        .and_then(|table| table.style.as_deref())
    else {
        return value.to_string();
    };
    let open = style_open(workspace, style);
    let close = style_close(workspace, style);
    if open.is_empty() && close.is_empty() {
        return value.to_string();
    }
    format!("{open}{value}{close}")
}

fn has_outer_rich_text_wrapper(value: &str) -> bool {
    let trimmed = value.trim();
    (trimmed.starts_with("<style") && trimmed.ends_with("</style>"))
        || (trimmed.starts_with("<color") && trimmed.ends_with("</color>"))
        || (trimmed.starts_with("<size") && trimmed.ends_with("</size>"))
        || (trimmed.starts_with("<b>") && trimmed.ends_with("</b>"))
        || (trimmed.starts_with("<i>") && trimmed.ends_with("</i>"))
}

fn style_open(workspace: &Workspace, style: &str) -> String {
    let Some(entry) = workspace.styles.get(style) else {
        return String::new();
    };
    if !entry.start.is_empty() {
        return entry.start.clone();
    }
    let mut out = String::new();
    for font_style in entry.style.split(',') {
        match font_style.trim() {
            "bold" => out = format!("<b>{out}"),
            "italic" => out = format!("<i>{out}"),
            _ => {}
        }
    }
    if !entry.color.is_empty() {
        out = format!("<color={}>{out}", entry.color);
    }
    if !entry.size.is_empty() {
        out = format!("<size={}>{out}", entry.size);
    }
    out
}

fn style_close(workspace: &Workspace, style: &str) -> String {
    let Some(entry) = workspace.styles.get(style) else {
        return String::new();
    };
    if !entry.end.is_empty() {
        return entry.end.clone();
    }
    let mut out = String::new();
    for font_style in entry.style.split(',') {
        match font_style.trim() {
            "bold" => out.push_str("</b>"),
            "italic" => out.push_str("</i>"),
            _ => {}
        }
    }
    if !entry.color.is_empty() {
        out.push_str("</color>");
    }
    if !entry.size.is_empty() {
        out.push_str("</size>");
    }
    out
}

fn snapshot_file(workspace: &Workspace, path: &std::path::Path) -> crate::workspace::Result<()> {
    let snapshot_dir = workspace.root.join(".lokate").join("snapshots");
    fs::create_dir_all(&snapshot_dir)?;
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or("output.csv");
    let stamp = chrono::Utc::now().format("%Y%m%d%H%M%S");
    let snapshot = snapshot_dir.join(format!("{stamp}-{name}"));
    fs::copy(path, snapshot)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::DiagnosticReport;
    use crate::workspace::{FileMetadata, StringEntry, StringTable, StyleEntry};
    use std::collections::BTreeMap;

    #[test]
    fn applies_json_format() {
        assert_eq!(apply_json_format("0.25", Some("P")), "25%");
        assert_eq!(apply_json_format("7", Some("D3")), "007");
        assert_eq!(apply_json_format("7", Some("O2")), "9");
    }

    #[test]
    fn applies_named_format_args_by_placeholder_order() {
        let args = vec!["3".to_string(), "Potion".to_string()];
        assert_eq!(
            apply_format_args("Drop {number} {item}", &args),
            "Drop 3 Potion"
        );
    }

    #[test]
    fn character_sets_split_language_glyphs_from_visible_symbols() {
        let mut language_characters = BTreeSet::new();
        let mut symbol_characters = common_symbol_characters();
        let expected_common_symbols = (' '..='~')
            .filter(|character| !character.is_ascii_alphabetic())
            .collect::<BTreeSet<_>>();
        assert_eq!(symbol_characters, expected_common_symbols);

        collect_visible_characters(
            "E\u{301} <zzzz=#40800c>\u{706b}</zzzz>\n\u{2028}< 5 \u{2192} \u{1f600}\u{fe0f} \u{e000}\u{2060}",
            &mut language_characters,
            &mut symbol_characters,
        );
        collect_visible_characters("\u{2192}", &mut language_characters, &mut symbol_characters);

        assert_eq!(
            language_characters,
            BTreeSet::from(['E', '\u{301}', '\u{706b}'])
        );
        assert!(!language_characters.contains(&'z'));
        assert!(COMMON_SYMBOLS
            .chars()
            .all(|character| symbol_characters.contains(&character)));
        for character in ['5', '<', '\u{2192}', '\u{1f600}', '\u{fe0f}', '\u{e000}'] {
            assert!(symbol_characters.contains(&character));
        }
        assert_eq!(
            symbol_characters
                .iter()
                .filter(|character| **character == '\u{2192}')
                .count(),
            1
        );
        assert!(!symbol_characters.contains(&'\n'));
        assert!(!symbol_characters.contains(&'\u{2028}'));
        assert!(!symbol_characters.contains(&'\u{2060}'));
    }

    #[test]
    fn language_file_stems_prefer_final_language_code() {
        assert_eq!(language_file_stem("Vietnamese (Vietnam)(vi-VN)"), "vi-VN");
        assert_eq!(language_file_stem("English(en)"), "en");
        assert_eq!(language_file_stem("Custom language"), "Custom-language");

        let mut used_stems = BTreeSet::from(["symbol".to_string()]);
        assert_eq!(
            unique_language_file_stem("Symbols(symbol)", &mut used_stems),
            "symbol-2"
        );
        assert_eq!(
            unique_language_file_stem("Symbols again(symbol)", &mut used_stems),
            "symbol-3"
        );
    }

    #[test]
    fn localized_format_args_use_source_placeholder_order() {
        let workspace = reordered_format_workspace();
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let english = resolve_value_with_tokens(
            &workspace,
            &mut token_cache,
            "skilllocalize",
            "[:[skill_format#buff]::10%::Burn:]",
            "English(en)",
        );
        let french = resolve_value_with_tokens(
            &workspace,
            &mut token_cache,
            "skilllocalize",
            "[:[skill_format#buff]::10%::Burn:]",
            "French(fr)",
        );

        assert_eq!(english, "Do 10% Burn thing");
        assert_eq!(french, "Do Burn thing 10%");
    }

    #[test]
    fn resolves_nested_json_inside_csv_reference_key() {
        let workspace = nested_json_key_workspace();
        let mut token_cache = TextTokenCache::new();
        let value = "[spell_translator#s_[json.const_minion.M04017.PillID:D5]_name]";

        let rendered = resolve_value_with_tokens(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            value,
            "English(en)",
        );

        assert_eq!(rendered, "Fire Pill");
    }

    #[test]
    fn reported_nested_json_format_arg_regression_renders_final_value() {
        let workspace = nested_json_key_workspace();
        let mut token_cache = TextTokenCache::new();
        let input = "[:[minion_translator#m04017_des_r2]::[keyword_translator#end_turn]::[json.const_minion.M04017.Amount#Get.2]::[spell_translator#s_[json.const_minion.M04017.PillID:D5]_name]:]";

        let rendered = resolve_value_with_tokens(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            input,
            "English(en)",
        );

        assert_eq!(
            rendered,
            "End Turn: Cast 3 Fire Pill on allies on the same row"
        );
        assert!(!rendered.contains("<missing"));
    }

    #[test]
    fn generation_and_preview_resolve_nested_json_inside_csv_reference_key() {
        let workspace = nested_json_key_workspace();
        let mut token_cache = TextTokenCache::new();

        let preview = crate::validation::preview_row_with_tokens(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            "m04017_final",
            "English(en)",
            None,
        )
        .unwrap();
        assert_eq!(
            preview.output_value,
            "End Turn: Cast 3 Fire Pill on allies on the same row"
        );

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "localization"), 1);
        assert_eq!(generated_kind_count(&result, "character_set"), 2);
        let output = fs::read_to_string(workspace.root.join("final/MinionLocalize.csv")).unwrap();
        assert!(output.contains("End Turn: Cast 3 Fire Pill on allies on the same row"));
        let characters = fs::read_to_string(workspace.root.join("character-set/en.txt")).unwrap();
        assert!(characters.contains('F'));
        assert!(!characters.contains('3'));
        let symbols = fs::read_to_string(workspace.root.join("character-set/symbol.txt")).unwrap();
        assert!(symbols.contains('3'));

        generate_workspace(&workspace, false).unwrap();
        let snapshot_dir = workspace.root.join(".lokate/snapshots");
        assert!(fs::read_dir(snapshot_dir).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with("-symbol.txt")
        }));
    }

    #[test]
    fn can_generate_with_validation_errors_when_explicitly_ignored() {
        let root = tempfile::tempdir().unwrap();
        let mut values = BTreeMap::new();
        values.insert("English(en)".to_string(), "Hello {name}".to_string());
        values.insert("French(fr)".to_string(), "Bonjour".to_string());
        let entry = StringEntry {
            key: "hello".to_string(),
            id: "1".to_string(),
            is_dynamic: false,
            is_link: None,
            values,
            format: None,
        };
        let mut entries = BTreeMap::new();
        entries.insert(entry.key.clone(), entry);
        let table = StringTable {
            key: "ui".to_string(),
            path: None,
            output: Some("generated.csv".to_string()),
            keyword: None,
            is_translator: true,
            is_resource: false,
            stylize: false,
            style: None,
            has_dynamic_column: false,
            has_is_link_column: false,
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            entries,
            order: vec!["hello".to_string()],
        };
        let mut tables = BTreeMap::new();
        tables.insert(table.key.clone(), table);
        let workspace = Workspace {
            root: root.path().to_path_buf(),
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        };

        assert!(generate_workspace(&workspace, false).is_err());
        let result = generate_workspace(&workspace, true).unwrap();
        assert_eq!(generated_kind_count(&result, "localization"), 1);
        assert_eq!(generated_kind_count(&result, "character_set"), 3);
        assert!(result
            .warnings
            .iter()
            .any(|warning| warning.contains("missing_placeholder")));
        assert!(root.path().join("generated.csv").exists());
        let english = fs::read_to_string(root.path().join("character-set/en.txt")).unwrap();
        let french = fs::read_to_string(root.path().join("character-set/fr.txt")).unwrap();
        let symbols = fs::read_to_string(root.path().join("character-set/symbol.txt")).unwrap();
        assert!(english.chars().all(char::is_alphabetic));
        assert!(french.chars().all(char::is_alphabetic));
        assert_eq!(symbols.matches('9').count(), 1);
        assert!(COMMON_SYMBOLS
            .chars()
            .all(|character| symbols.contains(character)));
        assert!(result.generated_files.iter().any(|file| {
            file.kind == "character_set"
                && file.key == "symbol"
                && file.path.ends_with("symbol.txt")
        }));
    }

    #[test]
    fn generates_format_tables_with_output_path() {
        let root = tempfile::tempdir().unwrap();
        let mut format_values = BTreeMap::new();
        format_values.insert(
            "English(en)".to_string(),
            "Deal {damage} damage".to_string(),
        );
        format_values.insert(
            "French(fr)".to_string(),
            "Inflige {damage} degats".to_string(),
        );
        let format_entry = StringEntry {
            key: "hit".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: format_values,
            format: None,
        };
        let final_entry = StringEntry {
            key: "item_hit".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: BTreeMap::new(),
            format: Some("[:[item_format#hit]::10:]".to_string()),
        };
        let mut format_entries = BTreeMap::new();
        format_entries.insert(format_entry.key.clone(), format_entry);
        let mut final_entries = BTreeMap::new();
        final_entries.insert(final_entry.key.clone(), final_entry);

        let mut tables = BTreeMap::new();
        tables.insert(
            "item_format".to_string(),
            StringTable {
                key: "item_format".to_string(),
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
                entries: format_entries,
                order: vec!["hit".to_string()],
            },
        );
        tables.insert(
            "itemlocalize".to_string(),
            StringTable {
                key: "itemlocalize".to_string(),
                path: None,
                output: Some("final/ItemLocalize.csv".to_string()),
                keyword: None,
                is_translator: false,
                is_resource: false,
                stylize: false,
                style: None,
                has_dynamic_column: false,
                has_is_link_column: false,
                languages: Vec::new(),
                entries: final_entries,
                order: vec!["item_hit".to_string()],
            },
        );
        let workspace = Workspace {
            root: root.path().to_path_buf(),
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        };

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "localization"), 1);
        assert_eq!(generated_kind_count(&result, "character_set"), 3);
        let output = fs::read_to_string(root.path().join("final/ItemLocalize.csv")).unwrap();
        assert!(output.contains("item_hit,,Deal 10 damage,Inflige 10 degats"));
    }

    #[test]
    fn stylizes_referenced_tables_when_output_table_has_style() {
        let workspace = stylize_workspace(
            Some("info"),
            "Wet Fluffy",
            "[:[item_format#add_item]::[item#1012]:]",
        );

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "localization"), 1);
        assert_eq!(generated_kind_count(&result, "character_set"), 2);
        let output = fs::read_to_string(workspace.root.join("final/ItemLocalize.csv")).unwrap();
        assert!(output.contains("Add <color=#40800c>Wet Fluffy</color>"));
        let characters = fs::read_to_string(workspace.root.join("character-set/en.txt")).unwrap();
        assert!(!characters.contains('#'));
        assert!(!characters.contains('='));
        let symbols = fs::read_to_string(workspace.root.join("character-set/symbol.txt")).unwrap();
        assert!(symbols.contains('#'));
        assert!(symbols.contains('='));
    }

    #[test]
    fn stylize_reference_without_output_style_stays_plain() {
        let workspace = stylize_workspace(
            None,
            "Wet Fluffy",
            "[:[item_format#add_item]::[item#1012]:]",
        );

        generate_workspace(&workspace, false).unwrap();
        let output = fs::read_to_string(workspace.root.join("final/ItemLocalize.csv")).unwrap();
        assert!(output.contains("item_hit,,Add Wet Fluffy"));
        assert!(!output.contains("<color="));
    }

    #[test]
    fn stylize_reference_does_not_double_wrap_outer_rich_text() {
        let workspace = stylize_workspace(
            Some("info"),
            "<color=#ba3f25>Wet Fluffy</color>",
            "[:[item_format#add_item]::[item#1012]:]",
        );

        generate_workspace(&workspace, false).unwrap();
        let output = fs::read_to_string(workspace.root.join("final/ItemLocalize.csv")).unwrap();
        assert!(output.contains("Add <color=#ba3f25>Wet Fluffy</color>"));
        assert!(!output.contains("<color=#40800c><color=#ba3f25>"));
    }

    fn stylize_workspace(
        output_style: Option<&str>,
        item_value: &str,
        final_format: &str,
    ) -> Workspace {
        let root = tempfile::tempdir().unwrap().keep();
        let styles = BTreeMap::from([(
            "info".to_string(),
            StyleEntry {
                color: "#40800c".to_string(),
                style: String::new(),
                size: String::new(),
                start: String::new(),
                end: String::new(),
            },
        )]);

        let mut item_values = BTreeMap::new();
        item_values.insert("English(en)".to_string(), item_value.to_string());
        let item_entry = StringEntry {
            key: "1012".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: item_values,
            format: None,
        };

        let mut format_values = BTreeMap::new();
        format_values.insert("English(en)".to_string(), "Add {item}".to_string());
        let format_entry = StringEntry {
            key: "add_item".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: format_values,
            format: None,
        };

        let final_entry = StringEntry {
            key: "item_hit".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: BTreeMap::new(),
            format: Some(final_format.to_string()),
        };

        let mut item_entries = BTreeMap::new();
        item_entries.insert(item_entry.key.clone(), item_entry);
        let mut format_entries = BTreeMap::new();
        format_entries.insert(format_entry.key.clone(), format_entry);
        let mut final_entries = BTreeMap::new();
        final_entries.insert(final_entry.key.clone(), final_entry);

        let mut tables = BTreeMap::new();
        tables.insert(
            "item".to_string(),
            StringTable {
                key: "item".to_string(),
                path: None,
                output: None,
                keyword: None,
                is_translator: true,
                is_resource: false,
                stylize: true,
                style: None,
                has_dynamic_column: false,
                has_is_link_column: false,
                languages: vec!["English(en)".to_string()],
                entries: item_entries,
                order: vec!["1012".to_string()],
            },
        );
        tables.insert(
            "item_format".to_string(),
            StringTable {
                key: "item_format".to_string(),
                path: None,
                output: None,
                keyword: None,
                is_translator: true,
                is_resource: false,
                stylize: false,
                style: None,
                has_dynamic_column: false,
                has_is_link_column: false,
                languages: vec!["English(en)".to_string()],
                entries: format_entries,
                order: vec!["add_item".to_string()],
            },
        );
        tables.insert(
            "itemlocalize".to_string(),
            StringTable {
                key: "itemlocalize".to_string(),
                path: None,
                output: Some("final/ItemLocalize.csv".to_string()),
                keyword: None,
                is_translator: false,
                is_resource: false,
                stylize: false,
                style: output_style.map(str::to_string),
                has_dynamic_column: false,
                has_is_link_column: false,
                languages: Vec::new(),
                entries: final_entries,
                order: vec!["item_hit".to_string()],
            },
        );

        Workspace {
            root,
            languages: vec!["English(en)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles,
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }

    fn nested_json_key_workspace() -> Workspace {
        let root = tempfile::tempdir().unwrap().keep();
        let languages = vec!["English(en)".to_string()];

        let mut minion_values = BTreeMap::new();
        minion_values.insert(
            "English(en)".to_string(),
            "{action}: Cast {amount} {spell} on allies on the same row".to_string(),
        );
        let minion_entry = StringEntry {
            key: "m04017_des_r2".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: minion_values,
            format: None,
        };

        let mut keyword_values = BTreeMap::new();
        keyword_values.insert("English(en)".to_string(), "End Turn".to_string());
        let keyword_entry = StringEntry {
            key: "end_turn".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: keyword_values,
            format: None,
        };

        let mut spell_values = BTreeMap::new();
        spell_values.insert("English(en)".to_string(), "Fire Pill".to_string());
        let spell_entry = StringEntry {
            key: "s_00017_name".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: spell_values,
            format: None,
        };

        let final_value = "[:[minion_translator#m04017_des_r2]::[keyword_translator#end_turn]::[json.const_minion.M04017.Amount#Get.2]::[spell_translator#s_[json.const_minion.M04017.PillID:D5]_name]:]";
        let final_entry = StringEntry {
            key: "m04017_final".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: BTreeMap::new(),
            format: Some(final_value.to_string()),
        };

        let tables = BTreeMap::from([
            (
                "minion_translator".to_string(),
                StringTable {
                    key: "minion_translator".to_string(),
                    path: None,
                    output: None,
                    keyword: None,
                    is_translator: true,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: languages.clone(),
                    entries: BTreeMap::from([(minion_entry.key.clone(), minion_entry)]),
                    order: vec!["m04017_des_r2".to_string()],
                },
            ),
            (
                "keyword_translator".to_string(),
                StringTable {
                    key: "keyword_translator".to_string(),
                    path: None,
                    output: None,
                    keyword: None,
                    is_translator: true,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: languages.clone(),
                    entries: BTreeMap::from([(keyword_entry.key.clone(), keyword_entry)]),
                    order: vec!["end_turn".to_string()],
                },
            ),
            (
                "spell_translator".to_string(),
                StringTable {
                    key: "spell_translator".to_string(),
                    path: None,
                    output: None,
                    keyword: None,
                    is_translator: true,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: languages.clone(),
                    entries: BTreeMap::from([(spell_entry.key.clone(), spell_entry)]),
                    order: vec!["s_00017_name".to_string()],
                },
            ),
            (
                "minionlocalize".to_string(),
                StringTable {
                    key: "minionlocalize".to_string(),
                    path: None,
                    output: Some("final/MinionLocalize.csv".to_string()),
                    keyword: None,
                    is_translator: false,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: Vec::new(),
                    entries: BTreeMap::from([(final_entry.key.clone(), final_entry)]),
                    order: vec!["m04017_final".to_string()],
                },
            ),
        ]);

        Workspace {
            root,
            languages,
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::from([(
                "const_minion".to_string(),
                serde_json::json!({
                    "M04017": {
                        "Amount#Get": [0, 0, 3],
                        "PillID": 17
                    }
                }),
            )]),
            tables,
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }

    fn reordered_format_workspace() -> Workspace {
        let root = tempfile::tempdir().unwrap().keep();

        let mut format_values = BTreeMap::new();
        format_values.insert(
            "English(en)".to_string(),
            "Do {percent} {effect} thing".to_string(),
        );
        format_values.insert(
            "French(fr)".to_string(),
            "Do {effect} thing {percent}".to_string(),
        );
        let format_entry = StringEntry {
            key: "buff".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: format_values,
            format: None,
        };
        let mut format_entries = BTreeMap::new();
        format_entries.insert(format_entry.key.clone(), format_entry);

        let mut tables = BTreeMap::new();
        tables.insert(
            "skill_format".to_string(),
            StringTable {
                key: "skill_format".to_string(),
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
                entries: format_entries,
                order: vec!["buff".to_string()],
            },
        );
        tables.insert(
            "skilllocalize".to_string(),
            StringTable {
                key: "skilllocalize".to_string(),
                path: None,
                output: Some("final/SkillLocalize.csv".to_string()),
                keyword: None,
                is_translator: false,
                is_resource: false,
                stylize: false,
                style: None,
                has_dynamic_column: false,
                has_is_link_column: false,
                languages: Vec::new(),
                entries: BTreeMap::new(),
                order: Vec::new(),
            },
        );

        Workspace {
            root,
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }

    fn generated_kind_count(result: &GenerateResult, kind: &str) -> usize {
        result
            .generated_files
            .iter()
            .filter(|file| file.kind == kind)
            .count()
    }
}
