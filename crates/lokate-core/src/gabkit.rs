//! GabKit output: rich-text localization tables for GabKit's `gabkit.loc` baker.
//!
//! Generate writes into the output directory (`gabkit` by default, `loc.json` `gabkit.output`):
//! `languages.json`, `<Table>.csv`, `dynamic.json`, `<Table>.links.json` and `styles.json`.
//! Every table cell is GabKit rich text (see `gabkit_text`), and every JSON game-data reference
//! is a runtime argument (`{k:SPEC}`); validation reports each cell GabKit would reject.

use crate::diagnostics::{Diagnostic, DiagnosticReport};
use crate::dynamic_schema::{
    infer_data_type, serialize_dynamic_schema, DynamicDataType, DynamicEntrySchema,
    DynamicLocalizationSchema, DynamicParameterSchema, DynamicTableSchema, DYNAMIC_SCHEMA_VERSION,
};
use crate::gabkit_text::{
    argument_slots, check_gkrt, is_valid_name, is_valid_size, markup_tokens, normalize_color,
    tmp_to_gkrt, GkrtIssue, MarkupTokens,
};
use crate::generation::{
    resolve_value_exporting, resolve_value_with_tokens, snapshot_file,
    source_placeholder_map_with_tokens, GenerateResult, GeneratedFile, JsonArguments,
    PlaceholderMap,
};
use crate::link_manifest::{build_link_manifest_report, serialize_link_manifest};
use crate::number_format::{number_symbols, ArgValue, NumberSpec};
use crate::token_cache::TextTokenCache;
use crate::workspace::{atomic_write, Workspace, WorkspaceError};
use csv::WriterBuilder;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path};

pub const GABKIT_FORMAT_VERSION: u32 = 1;
/// `generator` in `languages.json`.
pub const GABKIT_GENERATOR: &str = "lokate";
/// A cell with this text is an intentionally empty string; a truly empty cell is a missing translation.
pub const GABKIT_EMPTY_CELL: &str = "\\e";

pub const KIND_LANGUAGES: &str = "gabkit_languages";
pub const KIND_LOCALIZATION: &str = "gabkit_localization";
pub const KIND_DYNAMIC: &str = "gabkit_dynamic";
pub const KIND_LINKS: &str = "gabkit_link_manifest";
pub const KIND_STYLES: &str = "gabkit_styles";

const DYNAMIC_FILE: &str = "dynamic.json";

#[derive(Debug, Clone)]
pub struct GabkitFile {
    pub kind: &'static str,
    pub key: String,
    /// Relative to the workspace root, with `/` separators.
    pub relative_path: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct GabkitOutput {
    pub files: Vec<GabkitFile>,
    pub diagnostics: Vec<Diagnostic>,
    /// The `dynamic.json` content. Generate drops the entries that have validation errors.
    pub(crate) dynamic: Option<DynamicLocalizationSchema>,
    /// The validated output directory; None when `gabkit.output` is rejected.
    pub(crate) dir: Option<String>,
    /// The table names in this run's `languages.json`.
    pub(crate) tables: Vec<String>,
}

#[derive(Serialize)]
struct LanguagesFile {
    version: u32,
    /// Marks a file this generator wrote; only such a file is trusted to name files to remove.
    generator: &'static str,
    source: String,
    locales: Vec<Locale>,
    /// Every table file written beside this one, so a baker can tell a stale `*.csv` from a table.
    tables: Vec<String>,
}

#[derive(Serialize)]
struct Locale {
    code: String,
    name: String,
    /// The language's number symbols; absent for a language the built-in table does not know,
    /// which GabKit then formats with its defaults (`.`, `,`, `{}%`).
    #[serde(skip_serializing_if = "Option::is_none")]
    number: Option<NumberOut>,
}

#[derive(Serialize)]
struct NumberOut {
    decimal: &'static str,
    group: &'static str,
    percent: &'static str,
}

#[derive(Serialize)]
struct StylesFile {
    version: u32,
    styles: BTreeMap<String, StyleOut>,
}

#[derive(Serialize, Default)]
struct StyleOut {
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bold: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    italic: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<String>,
}

/// `"Vietnamese (Vietnam)(vi-VN)"` is `("vi-VN", "Vietnamese (Vietnam)")`. A name without a
/// trailing `(code)` is its own name and, sanitised, its code.
pub fn language_code_and_name(language: &str) -> (String, String) {
    let candidate = language
        .strip_suffix(')')
        .and_then(|without_closing| without_closing.rsplit_once('('))
        .map(|(_, code)| code)
        .filter(|code| !code.trim().is_empty())
        .unwrap_or(language);
    let code = candidate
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
    let code = if code.is_empty() {
        "language".to_string()
    } else {
        code
    };
    let name = language
        .strip_suffix(')')
        .and_then(|without_closing| without_closing.rsplit_once('('))
        .filter(|(_, code)| !code.trim().is_empty())
        .map(|(name, _)| name.trim())
        .filter(|name| !name.is_empty())
        .unwrap_or(language.trim());
    (code, name.to_string())
}

/// True for a name `<Table>.csv` can carry: letters, digits, `_` and `-`.
pub fn is_valid_table_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// The table name a legacy Unity `output` path stands for: its stem minus `Localize`, or the
/// text itself when that is not a valid name (so validation can name it).
pub fn legacy_export_name(output: &str) -> String {
    let normalized = output.trim().replace('\\', "/");
    let file = normalized.rsplit('/').next().unwrap_or_default();
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let name = stem
        .strip_suffix("Localize")
        .filter(|name| !name.is_empty())
        .unwrap_or(stem);
    if is_valid_table_name(name) {
        name.to_string()
    } else {
        normalized
    }
}

fn safe_output_dir(output: &str) -> Option<String> {
    let normalized = output.trim().replace('\\', "/");
    let trimmed = normalized.trim_matches('/');
    if trimmed.is_empty() || normalized.starts_with('/') {
        return None;
    }
    Path::new(trimmed)
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
        .then(|| trimmed.to_string())
}

fn json_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, serde_json::Error> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// True when an error diagnostic belongs to the dynamic entry `(table, key)`.
fn entry_has_errors(validation_report: &DiagnosticReport, table: &str, key: &str) -> bool {
    validation_report.diagnostics.iter().any(|diagnostic| {
        diagnostic.severity == crate::diagnostics::Severity::Error
            && diagnostic.key.as_deref() == Some(key)
            && diagnostic
                .table
                .as_ref()
                .is_some_and(|name| name.eq_ignore_ascii_case(table))
    })
}

/// Says how a translation's icon or link counts differ from the source's.
fn describe_name_difference(
    source: &BTreeMap<String, usize>,
    target: &BTreeMap<String, usize>,
) -> String {
    let names = source.keys().chain(target.keys()).collect::<BTreeSet<_>>();
    let (mut missing, mut added, mut changed) = (Vec::new(), Vec::new(), Vec::new());
    for name in names {
        match (source.get(name), target.get(name)) {
            (Some(wanted), Some(found)) if wanted != found => {
                changed.push(format!("{name} {found} time(s), the source {wanted}"));
            }
            (Some(_), None) => missing.push(name.as_str()),
            (None, Some(_)) => added.push(name.as_str()),
            _ => {}
        }
    }
    let mut parts = Vec::new();
    if !missing.is_empty() {
        parts.push(format!("is missing {}", missing.join(", ")));
    }
    if !added.is_empty() {
        parts.push(format!(
            "adds {}, which the source does not use",
            added.join(", ")
        ));
    }
    if !changed.is_empty() {
        parts.push(format!("uses {}", changed.join("; ")));
    }
    parts.join(" and ")
}

/// How many times each JSON argument of `arguments` appears in the finished `text`.
fn json_argument_counts(text: &str, arguments: &JsonArguments) -> BTreeMap<usize, usize> {
    let mut counts = BTreeMap::new();
    for (index, _) in argument_slots(text) {
        if arguments.args.iter().any(|arg| arg.index == index) {
            *counts.entry(index).or_default() += 1;
        }
    }
    counts
}

/// Says how a translation's JSON argument counts differ from the source's.
fn describe_count_difference(
    arguments: &JsonArguments,
    source: &BTreeMap<usize, usize>,
    target: &BTreeMap<usize, usize>,
) -> String {
    let indices = source.keys().chain(target.keys()).collect::<BTreeSet<_>>();
    let (mut missing, mut added, mut changed) = (Vec::new(), Vec::new(), Vec::new());
    for index in indices {
        let (wanted, found) = (source.get(index).copied(), target.get(index).copied());
        let name = arguments.describe([index]);
        match (wanted, found) {
            (Some(wanted), Some(found)) if wanted != found => {
                changed.push(format!("{name} {found} time(s), the source {wanted}"));
            }
            (Some(_), None) => missing.push(name),
            (None, Some(_)) => added.push(name),
            _ => {}
        }
    }
    let mut parts = Vec::new();
    if !missing.is_empty() {
        parts.push(format!("is missing {}", missing.join(", ")));
    }
    if !added.is_empty() {
        parts.push(format!(
            "adds {}, which the source does not use",
            added.join(", ")
        ));
    }
    if !changed.is_empty() {
        parts.push(format!("uses {}", changed.join("; ")));
    }
    parts.join(" and ")
}

/// The highest `{n}` or `{n:SPEC}` argument in `text`, skipping escapes.
fn highest_argument(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut highest = None;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'{' if bytes.get(i + 1).is_some_and(u8::is_ascii_digit)
                && matches!(bytes.get(i + 2), Some(b'}' | b':')) =>
            {
                let index = usize::from(bytes[i + 1] - b'0');
                highest = highest.max(Some(index));
                i += 3;
            }
            _ => i += 1,
        }
    }
    highest
}

/// The type of a runtime argument. A decimal-formatting specifier (`F`, `P`, `N`) makes it a float
/// whatever the value is, so the accessor the game binds does not change when a value goes from
/// 1 to 1.5; `D` and `O` stay integers.
fn data_type_of(value: &ArgValue, spec: Option<&str>) -> DynamicDataType {
    if let Some(NumberSpec::Fixed(_) | NumberSpec::Percent(_) | NumberSpec::Grouped(_)) =
        spec.and_then(|spec| NumberSpec::parse(spec).ok())
    {
        if value.is_number() {
            return DynamicDataType::Float;
        }
    }
    match value {
        ArgValue::Int(_) => DynamicDataType::Int,
        ArgValue::Float(_) => DynamicDataType::Float,
        ArgValue::Bool(_) => DynamicDataType::Bool,
        ArgValue::Text(_) => DynamicDataType::String,
    }
}

fn sample_token(value: &ArgValue) -> String {
    match value {
        ArgValue::Int(number) => number.to_string(),
        ArgValue::Float(number) => number.to_string(),
        ArgValue::Bool(flag) => flag.to_string(),
        ArgValue::Text(text) => text.clone(),
    }
}

/// An error naming `what` when a number specifier cannot apply to an argument of this type.
fn spec_type_problem(spec: NumberSpec, data_type: &DynamicDataType) -> Option<&'static str> {
    match data_type {
        DynamicDataType::Int => None,
        DynamicDataType::Float if !spec.needs_integer() => None,
        DynamicDataType::Float => Some("needs a whole number, but the sample is a decimal"),
        _ => Some("needs a number, but the sample is not one"),
    }
}

/// Builds every GabKit file and the validation diagnostics.
pub fn build_gabkit_output(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
) -> GabkitOutput {
    let config = &workspace.gabkit;
    let mut out = GabkitOutput::default();
    let Some(dir) = safe_output_dir(&config.output) else {
        out.diagnostics.push(
            Diagnostic::error(
                "gabkit_output_invalid",
                format!(
                    "gabkit.output {:?} must be a non-empty relative directory inside the workspace.",
                    config.output
                ),
            )
            .at_file("loc.json"),
        );
        return out;
    };
    if let Some(reason) = reserved_dir_reason(&dir, &workspace_owned_paths(workspace)) {
        out.diagnostics.push(
            Diagnostic::error(
                "gabkit_output_invalid",
                format!(
                    "gabkit.output {dir:?} must be a directory dedicated to the GabKit output, but {reason}."
                ),
            )
            .at_file("loc.json"),
        );
        return out;
    };
    if let Some(link) = symlinked_component(&workspace.root, &dir) {
        out.diagnostics.push(
            Diagnostic::error(
                "gabkit_output_invalid",
                format!(
                    "gabkit.output {dir:?} must be a directory dedicated to the GabKit output, but {link} is a symbolic link."
                ),
            )
            .at_file("loc.json"),
        );
        return out;
    }
    out.dir = Some(dir.clone());
    let known_style = |name: &str| workspace.styles.contains_key(name);

    // languages.json
    let locales = workspace
        .languages
        .iter()
        .map(|language| language_code_and_name(language))
        .collect::<Vec<_>>();
    let mut seen_codes = BTreeSet::new();
    for (code, _) in &locales {
        if !seen_codes.insert(code.to_ascii_lowercase()) {
            out.diagnostics.push(
                Diagnostic::error(
                    "gabkit_duplicate_language",
                    format!("Language code {code} is used by more than one language."),
                )
                .at_file("language.json"),
            );
        }
    }
    // <Table>.csv
    let mut table_names = BTreeMap::<String, String>::new();
    let mut produced_tables = BTreeSet::<String>::new();
    let mut dynamic_tables = BTreeMap::<String, DynamicTableSchema>::new();
    for table in workspace.tables.values().filter(|table| !table.is_resource) {
        let Some(export) = table.export_name() else {
            if table.entries.values().any(|entry| entry.is_dynamic) {
                out.diagnostics.push(
                    Diagnostic::error(
                        "gabkit_dynamic_table_without_output",
                        "Dynamic entries need a table with an \"export\" name for GabKit to find their keys.",
                    )
                    .at_entry(&table.key, "", None),
                );
            }
            continue;
        };
        if !is_valid_table_name(export) {
            out.diagnostics.push(
                Diagnostic::error(
                    "gabkit_invalid_table_name",
                    format!(
                        "Export {export:?} is not a GabKit table name (letters, digits, _ and - only)."
                    ),
                )
                .at_entry(&table.key, "", None),
            );
            continue;
        }
        let name = export.to_string();
        if let Some(other) = table_names.insert(name.to_ascii_lowercase(), table.key.clone()) {
            out.diagnostics.push(
                Diagnostic::error(
                    "gabkit_table_name_collision",
                    format!(
                        "Tables {other} and {} both produce GabKit table {name}.",
                        table.key
                    ),
                )
                .at_entry(&table.key, "", None),
            );
            continue;
        }
        produced_tables.insert(name.clone());

        let mut writer = WriterBuilder::new().from_writer(Vec::new());
        let mut header = vec!["Key".to_string()];
        header.extend(locales.iter().map(|(code, _)| code.clone()));
        writer.write_record(&header).expect("write to memory");
        let mut dynamic_entries = Vec::<DynamicEntrySchema>::new();
        let mut seen_keys = BTreeSet::new();
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            if !seen_keys.insert(key.as_str()) {
                // The baker rejects a key twice in one table. The loader keeps the last row's content at the
                // first row's position, so that is the row written here (last wins).
                out.diagnostics.push(
                    Diagnostic::error(
                        "gabkit_duplicate_key",
                        format!(
                            "Key {key} appears more than once in {}; GabKit needs unique keys per table.",
                            table.key
                        ),
                    )
                    .at_entry(&table.key, key, None),
                );
                continue;
            }
            let source = entry
                .values
                .get(&workspace.source_language)
                .map(String::as_str)
                .or(entry.format.as_deref())
                .unwrap_or_default();
            let placeholder_map = if table.is_translator {
                source_placeholder_map_with_tokens(source, token_cache)
            } else {
                PlaceholderMap::default()
            };
            // JSON arguments follow the row's own arguments.
            let base = if table.is_translator {
                placeholder_map.placeholders.len()
            } else {
                let compiled = placeholder_map.compile(source, token_cache);
                let sample = resolve_value_with_tokens(
                    workspace,
                    token_cache,
                    &table.key,
                    &compiled,
                    &workspace.source_language,
                );
                highest_argument(&sample).map_or(0, |highest| highest + 1)
            };
            let mut arguments = JsonArguments::new(base);
            let mut source_counts = BTreeMap::new();
            let mut source_markup = MarkupTokens::default();
            let mut texts = Vec::with_capacity(workspace.languages.len());
            let mut cell_issues = Vec::new();
            for (index, language) in workspace.languages.iter().enumerate() {
                let value = entry
                    .values
                    .get(language)
                    .cloned()
                    .or_else(|| entry.format.clone())
                    .unwrap_or_default();
                let blank = value.trim().is_empty();
                let value = placeholder_map.compile(&value, token_cache);
                let resolved = resolve_value_exporting(
                    workspace,
                    token_cache,
                    &table.key,
                    &value,
                    language,
                    &mut arguments,
                );
                let mut conversion = tmp_to_gkrt(&resolved, &known_style, &locales[index].0);
                if conversion.issues.is_empty() {
                    if let Err(issue) = check_gkrt(&conversion.text) {
                        conversion.issues.push(issue);
                    }
                }
                // GabKit compares every translation with the source argument by argument, with
                // counts: each JSON reference must appear as often as it does in the source.
                let counts = json_argument_counts(&conversion.text, &arguments);
                if index == 0 {
                    source_counts = counts;
                } else if !blank && counts != source_counts {
                    cell_issues.push((
                        index,
                        GkrtIssue {
                            code: "gabkit_json_argument_mismatch",
                            message: format!(
                                "The translation must use the same JSON references as the source, as often, but it {}",
                                describe_count_difference(&arguments, &source_counts, &counts)
                            ),
                        },
                    ));
                }
                let markup = markup_tokens(&conversion.text);
                if index == 0 {
                    source_markup = markup;
                } else if !blank {
                    for (code, what, wanted, found) in [
                        (
                            "gabkit_icon_mismatch",
                            "icons",
                            &source_markup.icons,
                            &markup.icons,
                        ),
                        (
                            "gabkit_link_mismatch",
                            "links",
                            &source_markup.links,
                            &markup.links,
                        ),
                    ] {
                        if wanted != found {
                            cell_issues.push((
                                index,
                                GkrtIssue {
                                    code,
                                    message: format!(
                                        "The translation must use the same {what} as the source, as often, but it {}",
                                        describe_name_difference(wanted, found)
                                    ),
                                },
                            ));
                        }
                    }
                }
                cell_issues.extend(conversion.issues.into_iter().map(|issue| (index, issue)));
                texts.push(conversion.text);
            }
            for (code, message) in std::mem::take(&mut arguments.issues) {
                out.diagnostics
                    .push(Diagnostic::error(code, message).at_entry(&table.key, &entry.key, None));
            }
            if table.is_translator {
                for (index, issue) in cell_issues {
                    out.diagnostics
                        .push(Diagnostic::error(issue.code, issue.message).at_entry(
                            &table.key,
                            &entry.key,
                            Some(&workspace.languages[index]),
                        ));
                }
            } else {
                // A format row is one text for every language: report an issue it has everywhere
                // once, without a language, and one it has only through a reference per language.
                let mut grouped: Vec<(GkrtIssue, BTreeSet<usize>)> = Vec::new();
                for (index, issue) in cell_issues {
                    match grouped.iter_mut().find(|(known, _)| *known == issue) {
                        Some((_, languages)) => {
                            languages.insert(index);
                        }
                        None => grouped.push((issue, BTreeSet::from([index]))),
                    }
                }
                for (issue, languages) in grouped {
                    if languages.len() == workspace.languages.len() {
                        out.diagnostics.push(
                            Diagnostic::error(issue.code, issue.message)
                                .at_entry(&table.key, &entry.key, None),
                        );
                    } else {
                        // An issue that only some languages have is reported for each of them.
                        for index in languages {
                            out.diagnostics.push(
                                Diagnostic::error(issue.code, issue.message.clone()).at_entry(
                                    &table.key,
                                    &entry.key,
                                    Some(&workspace.languages[index]),
                                ),
                            );
                        }
                    }
                }
            }

            // The row's runtime arguments: its own placeholders, then the JSON data.
            let mut params = Vec::new();
            for placeholder in &placeholder_map.placeholders {
                let data_type = infer_data_type(&placeholder.token);
                if data_type == DynamicDataType::Unknown {
                    out.diagnostics.push(
                        Diagnostic::error(
                            "gabkit_dynamic_parameter_type",
                            format!(
                                "Placeholder {{{}}} has no int, float, bool or string type GabKit can use.",
                                placeholder.token
                            ),
                        )
                        .at_entry(&table.key, &entry.key, Some(&workspace.source_language)),
                    );
                }
                let inferred = data_type.clone();
                if let Some(spec) = placeholder
                    .spec
                    .as_deref()
                    .and_then(|spec| NumberSpec::parse(spec).ok())
                {
                    if let Some(problem) = spec_type_problem(spec, &inferred) {
                        out.diagnostics.push(
                            Diagnostic::error(
                                "gabkit_argument_spec_type",
                                format!(
                                    "{} {problem}; write a number such as {{10.5}} or {{3}} as the sample.",
                                    placeholder.raw
                                ),
                            )
                            .at_entry(&table.key, &entry.key, Some(&workspace.source_language)),
                        );
                    }
                }
                let data_type = match (&inferred, placeholder.spec.as_deref()) {
                    (DynamicDataType::Int | DynamicDataType::Float, Some(spec)) => {
                        match NumberSpec::parse(spec) {
                            Ok(
                                NumberSpec::Fixed(_)
                                | NumberSpec::Percent(_)
                                | NumberSpec::Grouped(_),
                            ) => DynamicDataType::Float,
                            _ => inferred.clone(),
                        }
                    }
                    _ => inferred.clone(),
                };
                params.push(DynamicParameterSchema {
                    index: placeholder.index,
                    source_token: placeholder.token.clone(),
                    data_type,
                    source: None,
                });
            }
            for argument in &arguments.args {
                params.push(DynamicParameterSchema {
                    index: argument.index,
                    source_token: sample_token(&argument.value),
                    data_type: data_type_of(&argument.value, argument.spec.as_deref()),
                    source: Some(argument.source.clone()),
                });
            }
            let is_dynamic = entry.is_dynamic || !arguments.args.is_empty();
            if is_dynamic {
                // The text and the parameters must name the same arguments: a slot with no
                // parameter cannot be typed, and a parameter with no slot is rejected by the baker.
                let known = params
                    .iter()
                    .map(|param| param.index)
                    .collect::<BTreeSet<_>>();
                let used = argument_slots(&texts[0])
                    .into_iter()
                    .map(|(index, _)| index)
                    .collect::<BTreeSet<_>>();
                for index in used.difference(&known) {
                    out.diagnostics.push(
                        Diagnostic::error(
                            "gabkit_dynamic_parameter_gap",
                            format!(
                                "The text uses argument {{{index}}}, but the dynamic entry has no parameter {index}; every argument of a dynamic row must be a placeholder like {{10.0}} or a JSON reference."
                            ),
                        )
                        .at_entry(&table.key, &entry.key, Some(&workspace.source_language)),
                    );
                }
                for index in known.difference(&used) {
                    out.diagnostics.push(
                        Diagnostic::error(
                            "gabkit_dynamic_parameter_unused",
                            format!(
                                "The dynamic entry has a parameter {index}, but the source text has no {{{index}}} for it."
                            ),
                        )
                        .at_entry(&table.key, &entry.key, Some(&workspace.source_language)),
                    );
                }
                if table.is_translator && !entry.values.contains_key(&workspace.source_language) {
                    out.diagnostics.push(
                        Diagnostic::error(
                            "dynamic_source_value_missing",
                            format!(
                                "Dynamic entry is missing source language {}.",
                                workspace.source_language
                            ),
                        )
                        .at_entry(
                            &table.key,
                            &entry.key,
                            Some(&workspace.source_language),
                        ),
                    );
                } else {
                    dynamic_entries.push(DynamicEntrySchema {
                        key: entry.key.clone(),
                        value: texts[0].clone(),
                        params,
                    });
                }
            }
            // Lokate has no explicit "empty on purpose": an empty source is the intended text, and
            // so is an empty translation of it. Any other empty cell is a missing translation.
            let source_is_empty = texts[0].is_empty();
            let mut record = vec![entry.key.clone()];
            record.extend(texts.into_iter().map(|text| {
                if !text.is_empty() {
                    text
                } else if source_is_empty {
                    GABKIT_EMPTY_CELL.to_string()
                } else {
                    String::new()
                }
            }));
            writer.write_record(&record).expect("write to memory");
        }
        if !dynamic_entries.is_empty() {
            dynamic_entries.sort_by(|left, right| left.key.cmp(&right.key));
            dynamic_tables.insert(
                table.key.to_ascii_lowercase(),
                DynamicTableSchema {
                    key: table.key.clone(),
                    source: table.path.clone().unwrap_or_default(),
                    output: format!("{name}.csv"),
                    entries: dynamic_entries,
                },
            );
        }
        out.files.push(GabkitFile {
            kind: KIND_LOCALIZATION,
            key: table.key.clone(),
            relative_path: format!("{dir}/{name}.csv"),
            bytes: writer.into_inner().expect("flush to memory"),
        });
    }

    // dynamic.json: written by Generate, which leaves out the entries that have errors.
    if !dynamic_tables.is_empty() {
        out.dynamic = Some(DynamicLocalizationSchema {
            schema_version: DYNAMIC_SCHEMA_VERSION,
            // The GabKit file names languages by code, as languages.json does.
            source_language: locales[0].0.clone(),
            tables: dynamic_tables.into_values().collect(),
        });
    }

    // <Table>.links.json
    let link_report = build_link_manifest_report(workspace, token_cache);
    for artifact in link_report.artifacts {
        let (Some(manifest), false) = (&artifact.manifest, artifact.has_errors) else {
            continue;
        };
        if let Ok(bytes) = serialize_link_manifest(manifest) {
            out.files.push(GabkitFile {
                kind: KIND_LINKS,
                key: artifact.table.clone(),
                relative_path: format!("{dir}/{}.links.json", artifact.export),
                bytes,
            });
        }
    }

    // styles.json
    let mut styles = BTreeMap::new();
    for (name, entry) in &workspace.styles {
        if !is_valid_name(name) {
            out.diagnostics.push(
                Diagnostic::error(
                    "gabkit_invalid_style_name",
                    format!("Style name {name:?} must use letters, digits and ._-: for GabKit."),
                )
                .at_file("style.json"),
            );
            continue;
        }
        let warn = |out: &mut GabkitOutput, code: &str, message: String| {
            out.diagnostics
                .push(Diagnostic::warning(code, message).at_file("style.json"));
        };
        if !entry.start.is_empty() || !entry.end.is_empty() {
            warn(
                &mut out,
                "gabkit_style_custom_markup",
                format!("Style {name} has custom start/end markup, which styles.json cannot carry; GabKit uses its color, style and size only."),
            );
        }
        let mut style = StyleOut::default();
        let color = entry.color.trim();
        if !color.is_empty() {
            match normalize_color(color).filter(|color| color.starts_with('#')) {
                Some(color) => style.color = Some(color),
                None => warn(
                    &mut out,
                    "gabkit_style_invalid_color",
                    format!("Style {name} color {color:?} is not #RRGGBB."),
                ),
            }
        }
        for property in entry
            .style
            .split(',')
            .map(|part| part.trim().to_ascii_lowercase())
        {
            match property.as_str() {
                "" => {}
                "bold" => style.bold = Some(true),
                "italic" => style.italic = Some(true),
                other => warn(
                    &mut out,
                    "gabkit_style_unsupported_property",
                    format!(
                        "Style {name} property {other:?} is not supported; use bold or italic."
                    ),
                ),
            }
        }
        let size = entry.size.trim();
        if !size.is_empty() {
            if is_valid_size(size) {
                style.size = Some(size.to_string());
            } else {
                warn(
                    &mut out,
                    "gabkit_style_invalid_size",
                    format!("Style {name} size {size:?} is not N% or Nem."),
                );
            }
        }
        styles.insert(name.clone(), style);
    }
    push_json(
        &mut out,
        KIND_STYLES,
        "styles",
        format!("{dir}/styles.json"),
        &StylesFile {
            version: GABKIT_FORMAT_VERSION,
            styles,
        },
    );

    // languages.json comes last because it lists the tables.
    push_json(
        &mut out,
        KIND_LANGUAGES,
        "languages",
        format!("{dir}/languages.json"),
        &LanguagesFile {
            version: GABKIT_FORMAT_VERSION,
            generator: GABKIT_GENERATOR,
            source: locales[0].0.clone(),
            locales: locales
                .iter()
                .map(|(code, name)| Locale {
                    code: code.clone(),
                    name: name.clone(),
                    number: number_symbols(code).map(|symbols| NumberOut {
                        decimal: symbols.decimal,
                        group: symbols.group,
                        percent: symbols.percent,
                    }),
                })
                .collect(),
            tables: produced_tables.iter().cloned().collect(),
        },
    );
    out.tables = produced_tables.into_iter().collect();
    out
}

fn normalize_path(path: &str) -> String {
    let path = path.trim().replace('\\', "/").to_lowercase();
    path.strip_prefix("./").unwrap_or(&path).to_string()
}

/// Everything under the workspace that its sources or tooling own.
/// Keys are lowercase; values are the path as written and a description.
fn workspace_owned_paths(workspace: &Workspace) -> BTreeMap<String, (String, String)> {
    let mut owned = BTreeMap::new();
    let mut add = |path: &str, what: String| {
        if !path.trim().is_empty() {
            owned
                .entry(normalize_path(path))
                .or_insert((path.trim().replace('\\', "/"), what));
        }
    };
    for name in ["language.json", "loc.json", "ref.json", "style.json"] {
        add(name, format!("the workspace file {name}"));
    }
    for metadata in &workspace.locs {
        add(
            &metadata.path,
            format!("the source of table {}", metadata.key),
        );
        // A legacy Unity output may still sit in the workspace; never write over it.
        add(
            &metadata.output,
            format!("the legacy output of table {}", metadata.key),
        );
        add(
            &metadata.keyword,
            format!("the keyword source of table {}", metadata.key),
        );
    }
    for table in workspace.tables.values().filter(|table| table.is_resource) {
        if let Some(path) = &table.path {
            add(path, format!("the resource table {}", table.key));
        }
    }
    for metadata in &workspace.refs {
        add(&metadata.path, format!("the JSON source {}", metadata.key));
    }
    owned
}

/// The first existing component of `dir` under `root` that is a symbolic link.
fn symlinked_component(root: &Path, dir: &str) -> Option<String> {
    let mut path = root.to_path_buf();
    let mut relative = String::new();
    for component in dir.split('/') {
        path.push(component);
        if !relative.is_empty() {
            relative.push('/');
        }
        relative.push_str(component);
        match fs::symlink_metadata(&path) {
            Ok(meta) if meta.file_type().is_symlink() => return Some(relative),
            Ok(_) => {}
            Err(_) => return None,
        }
    }
    None
}

/// Why a directory cannot hold GabKit output. Generate removes files there that it wrote on an
/// earlier run, so the directory must hold nothing else the workspace uses: not a table source, a
/// resource table, a JSON source or a snapshot.
fn reserved_dir_reason(dir: &str, owned: &BTreeMap<String, (String, String)>) -> Option<String> {
    let dir = normalize_path(dir);
    let first = dir.split('/').next().unwrap_or_default();
    if matches!(first, ".lokate" | "resource") {
        return Some(format!("{first} is managed by Lokate"));
    }
    owned
        .iter()
        .find(|(path, _)| {
            path.rsplit_once('/')
                .is_some_and(|(parent, _)| parent == dir)
        })
        .map(|(path, (_, what))| format!("it already holds {path}, {what}"))
}

fn push_json<T: Serialize>(
    out: &mut GabkitOutput,
    kind: &'static str,
    key: &str,
    relative_path: String,
    value: &T,
) {
    match json_bytes(value) {
        Ok(bytes) => out.files.push(GabkitFile {
            kind,
            key: key.to_string(),
            relative_path,
            bytes,
        }),
        Err(error) => out
            .diagnostics
            .push(Diagnostic::error("gabkit_serialize", error.to_string())),
    }
}

/// Validation diagnostics for the GabKit output of a workspace.
pub fn validate_gabkit(workspace: &Workspace, token_cache: &mut TextTokenCache) -> Vec<Diagnostic> {
    build_gabkit_output(workspace, token_cache).diagnostics
}

/// The `tables` of the `languages.json` that an earlier run of this generator wrote, or None when
/// the file is missing, is a symlink, lacks `"generator": "lokate"` and a numeric `version`, or is
/// not JSON. Only such a file is trusted to say what Lokate wrote.
fn listed_tables(directory: &Path) -> Option<Vec<String>> {
    let path = directory.join("languages.json");
    if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.file_type().is_file()) {
        return None;
    }
    let value = serde_json::from_slice::<serde_json::Value>(&fs::read(&path).ok()?).ok()?;
    if !value
        .get("version")
        .is_some_and(serde_json::Value::is_number)
        || value.get("generator").and_then(|marker| marker.as_str()) != Some(GABKIT_GENERATOR)
    {
        return None;
    }
    let tables = value.get("tables")?.as_array()?;
    Some(
        tables
            .iter()
            .filter_map(|name| name.as_str())
            .filter(|name| is_valid_table_name(name))
            .map(str::to_string)
            .collect(),
    )
}

fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file())
}

/// The files of tables that the workspace's marked `languages.json` lists and this run no longer
/// writes, as workspace-relative paths: `<T>.csv` and `<T>.links.json` for a listed `T` that left
/// the tables, and `<T>.links.json` for a listed `T` that stays but has no link manifest this run.
/// Only these exact names are ever stale: nothing unlisted, no symlink, no other entry. A name
/// that differs from a new table only in case is never stale, whatever the filesystem.
fn stale_table_files(
    workspace_root: &Path,
    dir: &str,
    previous: &[String],
    new_tables: &[String],
    linked_tables: &BTreeSet<String>,
) -> Vec<String> {
    let directory = workspace_root.join(dir);
    if !fs::symlink_metadata(&directory).is_ok_and(|meta| meta.file_type().is_dir()) {
        return Vec::new();
    }
    let mut stale = Vec::new();
    for name in previous {
        let renamed = new_tables.iter().any(|new| new.eq_ignore_ascii_case(name));
        let extensions: &[&str] = if new_tables.contains(name) {
            if linked_tables.contains(name) {
                &[]
            } else {
                &[".links.json"]
            }
        } else if renamed {
            &[]
        } else {
            &[".csv", ".links.json"]
        };
        for extension in extensions {
            let file = format!("{name}{extension}");
            if is_regular_file(&directory.join(&file)) {
                stale.push(format!("{dir}/{file}"));
            }
        }
    }
    stale
}

/// Writes the GabKit files beneath `destination_root`. Unchanged files are left alone.
///
/// Generate removes only what an earlier run wrote, found through the workspace's previous
/// `languages.json` when it carries the Lokate marker (see `stale_table_files`). Into another
/// destination (`generate --check`) it reports them in `result.stale_files` instead.
pub(crate) fn write_gabkit_outputs(
    workspace: &Workspace,
    destination_root: &Path,
    token_cache: &mut TextTokenCache,
    validation_report: &DiagnosticReport,
    result: &mut GenerateResult,
    snapshot_existing: bool,
) -> crate::workspace::Result<()> {
    let output = build_gabkit_output(workspace, token_cache);
    let Some(dir) = output.dir.clone() else {
        return Ok(());
    };
    // Read before languages.json is rewritten.
    let previous = listed_tables(&workspace.root.join(&dir));
    let linked_tables = output
        .files
        .iter()
        .filter(|file| file.kind == KIND_LINKS)
        .filter_map(|file| {
            file.relative_path
                .strip_prefix(&format!("{dir}/"))?
                .strip_suffix(".links.json")
        })
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    let stale = previous
        .as_deref()
        .map(|previous| {
            stale_table_files(
                &workspace.root,
                &dir,
                previous,
                &output.tables,
                &linked_tables,
            )
        })
        .unwrap_or_default();
    let owned = canonical_owned_files(workspace, destination_root);
    let mut files = output.files.iter().collect::<Vec<_>>();
    let dynamic_file;
    if let Some(mut schema) = output.dynamic.clone() {
        for table in &mut schema.tables {
            table.entries.retain(|entry| {
                let failing = entry_has_errors(validation_report, &table.key, &entry.key);
                if failing {
                    result.warnings.push(format!(
                        "gabkit_dynamic_skipped: {}#{} has validation errors and is left out of {DYNAMIC_FILE}",
                        table.key, entry.key
                    ));
                }
                !failing
            });
        }
        schema.tables.retain(|table| !table.entries.is_empty());
        if !schema.tables.is_empty() {
            let bytes = serialize_dynamic_schema(&schema)
                .map_err(|error| WorkspaceError::Message(error.to_string()))?;
            dynamic_file = GabkitFile {
                kind: KIND_DYNAMIC,
                key: "lokate_dynamic".to_string(),
                relative_path: format!("{dir}/{DYNAMIC_FILE}"),
                bytes,
            };
            files.push(&dynamic_file);
        }
    }
    let wrote_dynamic = files.iter().any(|file| file.kind == KIND_DYNAMIC);
    for file in files {
        let full_path = destination_root.join(&file.relative_path);
        // Defence in depth: a symlink must never lead a GabKit file onto a workspace-owned file.
        if let Some(target) = resolves_to_owned(&full_path, &owned) {
            result.warnings.push(format!(
                "gabkit_output_invalid: {} resolves to {target}, which the workspace owns; not written",
                file.relative_path
            ));
            continue;
        }
        write_if_changed(workspace, &full_path, &file.bytes, snapshot_existing)?;
        result.generated_files.push(GeneratedFile {
            key: file.key.clone(),
            path: full_path.display().to_string(),
            kind: file.kind.to_string(),
        });
    }
    if !wrote_dynamic {
        let stale_dynamic = destination_root.join(format!("{dir}/{DYNAMIC_FILE}"));
        if is_regular_file(&stale_dynamic) {
            if previous.is_some() {
                remove_stale(workspace, &stale_dynamic, snapshot_existing)?;
            } else {
                result.warnings.push(format!(
                    "gabkit_stale_kept: {dir}/{DYNAMIC_FILE} is not described by a Lokate languages.json and was not removed"
                ));
            }
        }
    }
    if destination_root != workspace.root {
        result.stale_files.extend(stale);
        return Ok(());
    }
    for relative in stale {
        remove_stale(
            workspace,
            &workspace.root.join(&relative),
            snapshot_existing,
        )?;
        result
            .warnings
            .push(format!("gabkit_stale_removed: {relative}"));
    }
    Ok(())
}

/// Canonical paths of the workspace-owned files that exist beneath `root`.
fn canonical_owned_files(workspace: &Workspace, root: &Path) -> BTreeSet<std::path::PathBuf> {
    workspace_owned_paths(workspace)
        .into_values()
        .filter_map(|(path, _)| fs::canonicalize(root.join(path)).ok())
        .collect()
}

/// The owned file `path` really is, when it is one, through symlinks in the path or the file.
fn resolves_to_owned(path: &Path, owned: &BTreeSet<std::path::PathBuf>) -> Option<String> {
    let resolved = match fs::canonicalize(path) {
        Ok(resolved) => resolved,
        Err(_) => fs::canonicalize(path.parent()?)
            .ok()?
            .join(path.file_name()?),
    };
    owned
        .contains(&resolved)
        .then(|| resolved.display().to_string())
}

fn remove_stale(
    workspace: &Workspace,
    path: &Path,
    snapshot_existing: bool,
) -> Result<(), WorkspaceError> {
    if snapshot_existing {
        snapshot_file(workspace, path)?;
    }
    fs::remove_file(path)?;
    Ok(())
}

fn write_if_changed(
    workspace: &Workspace,
    path: &Path,
    bytes: &[u8],
    snapshot_existing: bool,
) -> Result<(), WorkspaceError> {
    match fs::read(path) {
        Ok(existing) if existing == bytes => return Ok(()),
        Ok(_) if snapshot_existing => snapshot_file(workspace, path)?,
        _ => {}
    }
    atomic_write(path, bytes)
}
