//! Generate: resolves references and writes the GabKit output (see `gabkit`), and the text
//! resolver that the preview, validation and export share.

use crate::diagnostics::{DiagnosticReport, Severity};
use crate::gabkit::language_code_and_name;
use crate::number_format::{
    format_argument, split_spec, symbols_for, ArgValue, NumberSpec, NumberSymbols, DEFAULT_SYMBOLS,
};
use crate::parser::Token;
use crate::references::json_path;
use crate::token_cache::TextTokenCache;
use crate::validation::validate_workspace_with_tokens;
use crate::workspace::{Workspace, WorkspaceError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedFile {
    pub key: String,
    pub path: String,
    #[serde(default = "default_generated_file_kind")]
    pub kind: String,
}

fn default_generated_file_kind() -> String {
    "gabkit_localization".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GenerateResult {
    pub generated_files: Vec<GeneratedFile>,
    pub warnings: Vec<String>,
    /// GabKit files of tables that no longer exist, relative to the workspace. Generate removes
    /// them in place; into another destination it only reports them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stale_files: Vec<String>,
}

pub fn generate_workspace(
    workspace: &Workspace,
    ignore_errors: bool,
) -> crate::workspace::Result<GenerateResult> {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    generate_workspace_with_tokens(workspace, ignore_errors, &mut token_cache)
}

/// Generates workspace artifacts beneath `destination_root` without modifying the source workspace.
///
/// References and JSON sources are still read from `workspace.root`. Existing files in the
/// destination are overwritten without creating workspace snapshots.
pub fn generate_workspace_to(
    workspace: &Workspace,
    destination_root: &Path,
    ignore_errors: bool,
) -> crate::workspace::Result<GenerateResult> {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    let report = validate_workspace_with_tokens(workspace, &mut token_cache);
    generate_workspace_to_with_validation_report(
        workspace,
        destination_root,
        ignore_errors,
        &mut token_cache,
        &report,
        false,
    )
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
    generate_workspace_to_with_validation_report(
        workspace,
        &workspace.root,
        ignore_errors,
        token_cache,
        report,
        true,
    )
}

fn generate_workspace_to_with_validation_report(
    workspace: &Workspace,
    destination_root: &Path,
    ignore_errors: bool,
    token_cache: &mut TextTokenCache,
    report: &DiagnosticReport,
    snapshot_existing: bool,
) -> crate::workspace::Result<GenerateResult> {
    if !ignore_errors
        && report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    {
        return Err(WorkspaceError::Message(format!(
            "generation blocked by {} validation error(s)",
            report.error_count()
        )));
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
    crate::gabkit::write_gabkit_outputs(
        workspace,
        destination_root,
        token_cache,
        report,
        &mut result,
        snapshot_existing,
    )?;
    Ok(result)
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

/// The final text with the current value of every JSON reference: what the preview shows.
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
        &mut JsonMode::Sample,
        0,
    )
}

/// The exported text: every JSON reference becomes a runtime argument registered in `arguments`.
pub(crate) fn resolve_value_exporting(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    current_table: &str,
    value: &str,
    language: &str,
    arguments: &mut JsonArguments,
) -> String {
    resolve_value_internal(
        workspace,
        token_cache,
        current_table,
        current_table,
        value,
        language,
        &mut JsonMode::Arguments(arguments),
        0,
    )
}

/// How a JSON reference in visible text is rendered.
enum JsonMode<'a> {
    /// Leaves each reference as written, for a format template whose JSON references are
    /// resolved once, after its arguments are in (see `finish_json_references`).
    Keep,
    /// The formatted current value (preview).
    Sample,
    /// A runtime argument `{k}` or `{k:SPEC}` (export).
    Arguments(&'a mut JsonArguments),
}

/// One JSON game-data value that the game passes at runtime.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct JsonArgument {
    pub index: usize,
    /// `json.file.path`, as the author wrote it.
    pub source: String,
    pub spec: Option<String>,
    /// The current value in the JSON file: the sample and the type source.
    pub value: ArgValue,
}

/// The JSON arguments of one row, numbered after the row's own placeholders. The same
/// reference with the same specifier is one argument, whatever the language.
#[derive(Debug, Default)]
pub(crate) struct JsonArguments {
    base: usize,
    pub args: Vec<JsonArgument>,
    /// Problems found while rendering, as `(code, message)`.
    pub issues: Vec<(&'static str, String)>,
}

impl JsonArguments {
    pub fn new(base: usize) -> Self {
        Self {
            base,
            ..Self::default()
        }
    }

    fn register(&mut self, source: String, spec: Option<String>, value: ArgValue) -> usize {
        match self
            .args
            .iter()
            .position(|arg| arg.source == source && arg.spec == spec)
        {
            Some(position) => self.args[position].index,
            None => {
                let index = self.base + self.args.len();
                self.args.push(JsonArgument {
                    index,
                    source,
                    spec,
                    value,
                });
                index
            }
        }
    }

    fn issue(&mut self, code: &'static str, message: String) {
        if !self.issues.iter().any(|(_, known)| *known == message) {
            self.issues.push((code, message));
        }
    }

    pub fn describe<'a>(&self, indices: impl IntoIterator<Item = &'a usize>) -> String {
        indices
            .into_iter()
            .filter_map(|index| self.args.iter().find(|arg| arg.index == *index))
            .map(|arg| match &arg.spec {
                Some(spec) => format!("[{}:{spec}]", arg.source),
                None => format!("[{}]", arg.source),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

pub const CODE_JSON_ARGUMENT_TYPE: &str = "gabkit_json_argument_type";
pub const CODE_JSON_ARGUMENT_SPEC: &str = "gabkit_json_argument_spec";

/// The value as a typed argument, or why it cannot be one. Numbers are `i64`, or `f64` for a
/// decimal; a whole number outside `i64` has no GabKit type.
fn argument_value(value: &Value) -> Result<ArgValue, &'static str> {
    match value {
        Value::Bool(flag) => Ok(ArgValue::Bool(*flag)),
        Value::String(text) => Ok(ArgValue::Text(text.clone())),
        Value::Number(number) if number.is_u64() && !number.is_i64() => {
            Err("a whole number outside the 64-bit signed range")
        }
        Value::Number(number) => number
            .as_i64()
            .map(ArgValue::Int)
            .or_else(|| number.as_f64().map(ArgValue::Float))
            .ok_or("a number that is not finite"),
        Value::Null => Err("null"),
        Value::Array(_) => Err("an array"),
        Value::Object(_) => Err("an object"),
    }
}

fn render_json_reference(
    workspace: &Workspace,
    json: &mut JsonMode<'_>,
    file: &str,
    path: &[String],
    format: Option<&str>,
    raw: &str,
    language: &str,
) -> String {
    if matches!(json, JsonMode::Keep) {
        return raw.to_string();
    }
    let Some(value) = workspace
        .json_sources
        .get(file)
        .and_then(|value| json_path(value, path))
    else {
        if let JsonMode::Arguments(arguments) = json {
            let code = if workspace.json_sources.contains_key(file) {
                "missing_json_path"
            } else {
                "missing_json_file"
            };
            arguments.issue(code, format!("Broken json reference {raw}"));
        }
        return format!("<ERR_JSON#{raw}>");
    };
    match json {
        JsonMode::Keep => unreachable!("a kept reference returns before it is looked up"),
        JsonMode::Sample => {
            let symbols = symbols_for(&language_code_and_name(language).0);
            sample_text(value, format, &symbols)
        }
        JsonMode::Arguments(arguments) => {
            let source = format!("json.{file}.{}", path.join("."));
            let fallback = json_to_string(value);
            let argument = match argument_value(value) {
                Ok(argument) => argument,
                Err(why) => {
                    arguments.issue(
                        CODE_JSON_ARGUMENT_TYPE,
                        format!("{raw} is {why}, not an int, float, bool or string, so it cannot be a runtime argument"),
                    );
                    return fallback;
                }
            };
            let spec = match format.map(NumberSpec::parse) {
                None => None,
                Some(Ok(spec)) => Some(spec),
                Some(Err(why)) => {
                    arguments.issue(CODE_JSON_ARGUMENT_SPEC, format!("{raw}: {why}"));
                    return fallback;
                }
            };
            if let Some(spec) = spec {
                if !argument.is_number() {
                    arguments.issue(
                        CODE_JSON_ARGUMENT_SPEC,
                        format!(
                            "{raw}: a number format needs a number, but the value is {}",
                            json_kind(value)
                        ),
                    );
                    return fallback;
                }
                if spec.needs_integer() && !matches!(argument, ArgValue::Int(_)) {
                    arguments.issue(
                        CODE_JSON_ARGUMENT_SPEC,
                        format!(
                            "{raw}: this format needs a whole number, but the value is {fallback}"
                        ),
                    );
                    return fallback;
                }
            }
            let index = arguments.register(source, format.map(str::to_string), argument);
            match format {
                Some(spec) => format!("{{{index}:{spec}}}"),
                None => format!("{{{index}}}"),
            }
        }
    }
}

fn json_kind(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a bool",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// A value for the preview, printed the way the runtime prints the argument: a number with no
/// format as GabKit does (`1.0` is `1`), a number with a format formatted with the language's
/// symbols. Anything that cannot be formatted stays as it is.
fn sample_text(value: &Value, format: Option<&str>, symbols: &NumberSymbols) -> String {
    let plain = json_to_string(value);
    let spec = match format.map(NumberSpec::parse) {
        None => None,
        Some(Ok(spec)) => Some(spec),
        Some(Err(_)) => return plain,
    };
    let argument = match value {
        Value::Number(number) => number
            .as_i64()
            .map(ArgValue::Int)
            .or_else(|| number.as_f64().map(ArgValue::Float)),
        // A string that holds a number formats like the number, as it always did.
        Value::String(_) if spec.is_some() => plain
            .parse::<i64>()
            .map(ArgValue::Int)
            .or_else(|_| plain.parse::<f64>().map(ArgValue::Float))
            .ok(),
        _ => None,
    };
    argument
        .and_then(|argument| format_argument(&argument, spec, symbols).ok())
        .unwrap_or(plain)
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
    json: &mut JsonMode<'_>,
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
                        json,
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
            } => output.push_str(&render_json_reference(
                workspace,
                json,
                &file,
                &path,
                format.as_deref(),
                &raw,
                language,
            )),
            Token::FormatExpression { format, args, .. } => {
                // The template's own JSON references stay as written until its arguments are in:
                // resolving them first would put `{k}` slots into it that the argument pass
                // would take for its own numbered slots.
                let template = resolve_value_internal(
                    workspace,
                    token_cache,
                    resolving_table,
                    style_table,
                    &format,
                    language,
                    &mut JsonMode::Keep,
                    depth + 1,
                );
                // Only the order of the template's named placeholders is read from the source
                // language, so it never registers an argument.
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
                        &mut JsonMode::Sample,
                        depth + 1,
                    )
                };
                // A template placeholder with a specifier (`{0:F1}`) formats its argument, so a JSON
                // reference that is the whole argument takes it as its own format.
                let hints = template_specs(&template, &source_template, args.len(), token_cache);
                let mut resolved_args = Vec::with_capacity(args.len());
                for (position, arg) in args.iter().enumerate() {
                    let hint = hints.get(position).and_then(Option::as_deref);
                    let analysis = token_cache.analysis_for_text(arg);
                    let resolved = match (hint, analysis.tokens.as_slice()) {
                        (
                            Some(hint),
                            [Token::JsonReference {
                                file,
                                path,
                                format: None,
                                raw,
                                ..
                            }],
                        ) => render_json_reference(
                            workspace,
                            json,
                            file,
                            path,
                            Some(hint),
                            raw,
                            language,
                        ),
                        _ => resolve_value_internal(
                            workspace,
                            token_cache,
                            resolving_table,
                            style_table,
                            arg,
                            language,
                            json,
                            depth + 1,
                        ),
                    };
                    resolved_args.push(resolved);
                }
                let filled = apply_format_args_with_source_template(
                    &template,
                    &source_template,
                    &resolved_args,
                    token_cache,
                );
                output.push_str(&finish_json_references(
                    workspace,
                    token_cache,
                    &filled,
                    language,
                    json,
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
                style_stack.push(());
                output.push_str(&format!("<style={style}>"));
            }
            Token::StyleClose { raw, .. } => {
                if style_stack.pop().is_some() {
                    output.push_str("</style>");
                } else {
                    output.push_str(&raw);
                }
            }
            Token::Malformed { raw, .. } => output.push_str(&raw),
        }
    }
    output
}

/// Resolves the JSON references left in `text` and copies everything else as it is.
fn finish_json_references(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    text: &str,
    language: &str,
    json: &mut JsonMode<'_>,
) -> String {
    if !text.contains("[json.") {
        return text.to_string();
    }
    let mut output = String::with_capacity(text.len());
    for token in token_cache.analysis_for_text(text).tokens {
        match token {
            // The marker an unresolved argument left (`<ERR_JSON#[json.x]>`) is final text.
            Token::JsonReference { raw, .. } if output.ends_with("<ERR_JSON#") => {
                output.push_str(&raw)
            }
            Token::JsonReference {
                file,
                path,
                format,
                raw,
                ..
            } => output.push_str(&render_json_reference(
                workspace,
                json,
                &file,
                &path,
                format.as_deref(),
                &raw,
                language,
            )),
            other => output.push_str(other.raw()),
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
                // A key is the same in every language, so its JSON parts use no locale symbols.
                let replacement = workspace
                    .json_sources
                    .get(&file)
                    .and_then(|value| json_path(value, &path))
                    .map(|value| sample_text(value, format.as_deref(), &DEFAULT_SYMBOLS))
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

/// One placeholder of a translator row's source text and the argument it becomes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnPlaceholder {
    pub raw: String,
    pub index: usize,
    /// The name without its specifier: the sample value, such as `10.0`.
    pub token: String,
    pub spec: Option<String>,
}

impl OwnPlaceholder {
    fn replacement(&self) -> String {
        self.replacement_with(self.spec.as_deref())
    }

    fn replacement_with(&self, spec: Option<&str>) -> String {
        match spec {
            Some(spec) => format!("{{{}:{spec}}}", self.index),
            None => format!("{{{}}}", self.index),
        }
    }
}

/// The placeholders of a source text in order of first use: `{10.0}` is argument 0, `{3}` is 1.
#[derive(Debug, Default)]
pub(crate) struct PlaceholderMap {
    pub placeholders: Vec<OwnPlaceholder>,
}

impl PlaceholderMap {
    /// Rewrites each placeholder of `value` to its indexed argument, in one pass so that a
    /// placeholder named `{1}` that becomes `{0}` is never rewritten again. A translation that
    /// writes another specifier for a source placeholder (`{12.5:F2}` for `{12.5:F1}`) is mapped
    /// to the source's index and keeps its own specifier; validation reports the difference.
    pub fn compile(&self, value: &str, token_cache: &mut TextTokenCache) -> String {
        if self.placeholders.is_empty() {
            return value.to_string();
        }
        let mut output = String::with_capacity(value.len());
        for token in token_cache.analysis_for_text(value).tokens {
            let Token::Placeholder { raw, name, .. } = &token else {
                output.push_str(token.raw());
                continue;
            };
            if let Some(known) = self.placeholders.iter().find(|known| known.raw == *raw) {
                output.push_str(&known.replacement());
                continue;
            }
            let (base, spec) = split_spec(name.trim());
            match self.placeholders.iter().find(|known| known.token == base) {
                Some(known) => output.push_str(&known.replacement_with(spec)),
                None => output.push_str(raw),
            }
        }
        output
    }
}

pub(crate) fn source_placeholder_map_with_tokens(
    source: &str,
    token_cache: &mut TextTokenCache,
) -> PlaceholderMap {
    let mut map = PlaceholderMap::default();
    for token in token_cache.analysis_for_text(source).tokens {
        if let Token::Placeholder { name, raw, .. } = token {
            if map.placeholders.iter().any(|known| known.raw == raw) {
                continue;
            }
            let (token, spec) = split_spec(name.trim());
            let (token, spec) = (token.to_string(), spec.map(str::to_string));
            map.placeholders.push(OwnPlaceholder {
                raw,
                index: map.placeholders.len(),
                token,
                spec,
            });
        }
    }
    map
}

#[cfg(test)]
fn apply_format_args(template: &str, args: &[String]) -> String {
    let mut token_cache = TextTokenCache::new();
    apply_format_args_with_source_template(template, template, args, &mut token_cache)
}

/// Substitutes the format arguments into `template` in one pass, so an argument that itself
/// reads `{0}` (a runtime argument) is never substituted again. A placeholder is found by its
/// name without the specifier (`{0:F1}` is argument 0); a bare runtime argument `{k}` that
/// fills it takes the specifier (`{k:F1}`).
fn apply_format_args_with_source_template(
    template: &str,
    source_template: &str,
    args: &[String],
    token_cache: &mut TextTokenCache,
) -> String {
    let names = format_names(template, source_template, token_cache);
    let mut output = String::with_capacity(template.len());
    for token in token_cache.analysis_for_text(template).tokens {
        let Token::Placeholder { name, raw, .. } = &token else {
            output.push_str(token.raw());
            continue;
        };
        let (base, spec) = split_spec(name);
        match template_argument(base, &names, args.len()).and_then(|position| args.get(position)) {
            Some(arg) => match (spec, bare_slot_index(arg)) {
                (Some(spec), Some(index)) => output.push_str(&format!("{{{index}:{spec}}}")),
                _ => output.push_str(arg),
            },
            None => output.push_str(raw),
        }
    }
    output
}

/// The digit of `{k}` when `text` is exactly that one runtime argument.
fn bare_slot_index(text: &str) -> Option<char> {
    match text.as_bytes() {
        [b'{', digit, b'}'] if digit.is_ascii_digit() => Some(char::from(*digit)),
        _ => None,
    }
}

/// The argument a template placeholder (without its specifier) names: its own number, else its
/// position among the template's named placeholders.
fn template_argument(base: &str, names: &[String], arg_count: usize) -> Option<usize> {
    base.parse::<usize>()
        .ok()
        .filter(|index| *index < arg_count)
        .or_else(|| names.iter().position(|known| known == base))
}

/// The specifier each template placeholder puts on its argument, by argument position.
fn template_specs(
    template: &str,
    source_template: &str,
    arg_count: usize,
    token_cache: &mut TextTokenCache,
) -> Vec<Option<String>> {
    let names = format_names(template, source_template, token_cache);
    let mut specs = vec![None; arg_count];
    for token in token_cache.analysis_for_text(template).tokens {
        let Token::Placeholder { name, .. } = &token else {
            continue;
        };
        let (base, spec) = split_spec(name);
        let slot =
            template_argument(base, &names, arg_count).and_then(|index| specs.get_mut(index));
        if let (Some(slot), Some(spec)) = (slot, spec) {
            slot.get_or_insert_with(|| spec.to_string());
        }
    }
    specs
}

/// The named placeholders of a format template, in order: the source language's first.
fn format_names(
    template: &str,
    source_template: &str,
    token_cache: &mut TextTokenCache,
) -> Vec<String> {
    let mut names = ordered_placeholder_names(source_template, token_cache);
    for name in ordered_placeholder_names(template, token_cache) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The placeholder names of a template without their specifiers, each once, in order.
fn ordered_placeholder_names(template: &str, token_cache: &mut TextTokenCache) -> Vec<String> {
    let mut names = Vec::new();
    for token in token_cache.analysis_for_text(template).tokens {
        if let Token::Placeholder { name, .. } = token {
            let base = split_spec(&name).0.to_string();
            if !names.contains(&base) {
                names.push(base);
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
    // An undefined style is kept so validation can name it.
    format!("<style={style}>{value}</style>")
}

fn has_outer_rich_text_wrapper(value: &str) -> bool {
    let trimmed = value.trim();
    (trimmed.starts_with("<style") && trimmed.ends_with("</style>"))
        || (trimmed.starts_with("<color") && trimmed.ends_with("</color>"))
        || (trimmed.starts_with("<size") && trimmed.ends_with("</size>"))
        || (trimmed.starts_with("<b>") && trimmed.ends_with("</b>"))
        || (trimmed.starts_with("<i>") && trimmed.ends_with("</i>"))
}

pub(crate) fn snapshot_file(
    workspace: &Workspace,
    path: &std::path::Path,
) -> crate::workspace::Result<()> {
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
    use crate::workspace::{FileMetadata, StringEntry, StringTable};
    use std::collections::BTreeMap;

    #[test]
    fn preview_formats_json_values_like_the_runtime() {
        let symbols = symbols_for("en");
        let value = serde_json::json!(0.25);
        assert_eq!(sample_text(&value, Some("P"), &symbols), "25%");
        assert_eq!(
            sample_text(&serde_json::json!(7), Some("D3"), &symbols),
            "007"
        );
        assert_eq!(
            sample_text(&serde_json::json!(7), Some("O2"), &symbols),
            "9"
        );
        assert_eq!(
            sample_text(&serde_json::json!(12345.6), Some("N1"), &symbols),
            "12,345.6"
        );
        // An unusable format leaves the value as it is.
        assert_eq!(sample_text(&serde_json::json!(7), Some("Z"), &symbols), "7");
        assert_eq!(
            sample_text(&serde_json::json!("x"), Some("D3"), &symbols),
            "x"
        );
        assert_eq!(
            sample_text(&serde_json::json!("0.5"), Some("P"), &symbols),
            "50%"
        );
        // The preview language picks the symbols.
        let vi = symbols_for("vi-VN");
        assert_eq!(
            sample_text(&serde_json::json!(0.255), Some("P"), &vi),
            "25,5%"
        );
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
    fn format_args_are_substituted_once() {
        // An argument that reads {1} must not be substituted by the second argument.
        let args = vec!["{1}".to_string(), "{0}".to_string()];
        assert_eq!(apply_format_args("{0} then {1}", &args), "{1} then {0}");
    }

    #[test]
    fn compiling_placeholders_does_not_rewrite_twice() {
        let mut cache = TextTokenCache::new();
        let map = source_placeholder_map_with_tokens("{1} before {0:F1} and {1}", &mut cache);
        assert_eq!(
            map.placeholders
                .iter()
                .map(|p| (p.raw.as_str(), p.index, p.token.as_str(), p.spec.as_deref()))
                .collect::<Vec<_>>(),
            vec![("{1}", 0, "1", None), ("{0:F1}", 1, "0", Some("F1"))]
        );
        assert_eq!(
            map.compile("{1} before {0:F1} and {1}", &mut cache),
            "{0} before {1:F1} and {0}"
        );
    }

    #[test]
    fn language_file_stems_prefer_final_language_code() {
        assert_eq!(
            language_code_and_name("Vietnamese (Vietnam)(vi-VN)").0,
            "vi-VN"
        );
        assert_eq!(language_code_and_name("English(en)").0, "en");
        assert_eq!(
            language_code_and_name("Custom language").0,
            "Custom-language"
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
    fn preview_renders_the_final_value_with_json_samples() {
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

        let preview = crate::validation::preview_row_with_tokens(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            "m04017_final",
            "English(en)",
            None,
        )
        .unwrap();
        assert_eq!(preview.output_value, rendered);
    }

    #[test]
    fn export_turns_json_references_into_numbered_arguments() {
        let workspace = nested_json_key_workspace();
        let mut token_cache = TextTokenCache::new();
        let mut arguments = JsonArguments::new(1);
        let input = "[:[minion_translator#m04017_des_r2]::[keyword_translator#end_turn]::[json.const_minion.M04017.Amount#Get.2:O1]::[spell_translator#s_[json.const_minion.M04017.PillID:D5]_name]:] / [json.const_minion.M04017.PillID:D3] [json.const_minion.M04017.PillID:D3]";

        let rendered = resolve_value_exporting(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            input,
            "English(en)",
            &mut arguments,
        );

        // The key part still resolves; the amount and the pill are arguments from index 1.
        assert_eq!(
            rendered,
            "End Turn: Cast {1:O1} Fire Pill on allies on the same row / {2:D3} {2:D3}"
        );
        assert_eq!(arguments.args.len(), 2);
        assert_eq!(arguments.args[1].source, "json.const_minion.M04017.PillID");
        assert_eq!(arguments.args[1].value, ArgValue::Int(17));
        assert!(arguments.issues.is_empty());
    }

    #[test]
    fn export_reports_unusable_json_arguments() {
        let mut workspace = nested_json_key_workspace();
        workspace.json_sources.insert(
            "data".to_string(),
            serde_json::json!({"name": "Ann", "list": [1], "ratio": 0.5, "none": null}),
        );
        let mut token_cache = TextTokenCache::new();
        let mut arguments = JsonArguments::new(0);
        let rendered = resolve_value_exporting(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            "[json.data.name:P] [json.data.list] [json.data.ratio:D2] [json.data.ratio:Q] [json.data.name] [json.data.gone]",
            "English(en)",
            &mut arguments,
        );
        assert_eq!(arguments.issues.len(), 5);
        assert!(arguments
            .issues
            .iter()
            .any(|(code, _)| *code == CODE_JSON_ARGUMENT_TYPE));
        assert!(arguments
            .issues
            .iter()
            .any(|(code, message)| *code == "missing_json_path" && message.contains("data.gone")));
        // Only the plain string became an argument; a missing path stays an error marker.
        assert!(rendered.contains("{0}"));
        assert!(rendered.contains("<ERR_JSON#[json.data.gone]>"));
        assert_eq!(arguments.args.len(), 1);
    }

    #[test]
    fn export_rejects_a_whole_number_outside_i64() {
        let mut workspace = nested_json_key_workspace();
        workspace.json_sources.insert(
            "data".to_string(),
            serde_json::json!({"huge": 18446744073709551615u64, "big": 9223372036854775807i64, "f": 1.0}),
        );
        let mut token_cache = TextTokenCache::new();
        let mut arguments = JsonArguments::new(0);
        resolve_value_exporting(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            "[json.data.huge] [json.data.big] [json.data.f]",
            "English(en)",
            &mut arguments,
        );
        assert_eq!(arguments.issues.len(), 1);
        assert_eq!(arguments.issues[0].0, CODE_JSON_ARGUMENT_TYPE);
        assert!(arguments.issues[0].1.contains("64-bit"));
        assert_eq!(arguments.args.len(), 2);
    }

    #[test]
    fn a_template_placeholder_with_a_specifier_formats_its_argument() {
        let mut workspace = nested_json_key_workspace();
        workspace.json_sources.insert(
            "data".to_string(),
            serde_json::json!({"ratio": 0.256, "n": 5}),
        );
        let mut token_cache = TextTokenCache::new();
        let input = "[:{1} then {0:P}::[json.data.ratio]::[json.data.n]:]";
        // Preview: the value is formatted by the template's specifier.
        let sample = resolve_value_with_tokens(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            input,
            "English(en)",
        );
        assert_eq!(sample, "5 then 25.6%");
        // Export: the specifier lands on the argument.
        let mut arguments = JsonArguments::new(0);
        let rendered = resolve_value_exporting(
            &workspace,
            &mut token_cache,
            "minionlocalize",
            input,
            "English(en)",
            &mut arguments,
        );
        assert_eq!(rendered, "{1} then {0:P}");
        assert_eq!(arguments.args[0].spec.as_deref(), Some("P"));
        // A bare runtime argument takes the specifier too.
        assert_eq!(apply_format_args("{0:F1}", &["{3}".to_string()]), "{3:F1}");
    }

    #[test]
    fn a_translation_with_another_specifier_maps_to_the_sources_index() {
        let mut token_cache = TextTokenCache::new();
        let map = source_placeholder_map_with_tokens("Heal {12.5:F1} and {3}", &mut token_cache);
        assert_eq!(
            map.compile("Hồi {12.5:F2} và {3}", &mut token_cache),
            "Hồi {0:F2} và {1}"
        );
        assert_eq!(map.compile("Hồi {12.5}", &mut token_cache), "Hồi {0}");
        assert_eq!(map.compile("Hồi {9}", &mut token_cache), "Hồi {9}");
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
                    export: None,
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
                    export: None,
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
                    export: None,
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
                    export: Some("Minion".to_string()),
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
            gabkit: Default::default(),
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
                export: None,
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
                export: Some("Skill".to_string()),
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
            gabkit: Default::default(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }
}
