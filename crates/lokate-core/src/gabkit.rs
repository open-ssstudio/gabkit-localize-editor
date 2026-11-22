//! GabKit output mode: rich-text localization tables for GabKit's `gabkit.loc` baker.
//!
//! Opt-in per workspace through `loc.json` (`"gabkit": { "output": "gabkit" }`). Beside the
//! Unity outputs, which are not affected, Generate writes into the output directory:
//! `languages.json`, `<Table>.csv`, `dynamic.json`, `<Table>.links.json` and `styles.json`.
//! Every table cell is GabKit rich text (see `gabkit_text`); validation reports each cell GabKit
//! would reject.

use crate::diagnostics::{Diagnostic, DiagnosticReport};
use crate::dynamic_schema::{
    build_dynamic_schema_report_for_mode, dynamic_additional_file_relative_path,
    serialize_dynamic_schema, DynamicDataType, DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH,
    DYNAMIC_SCHEMA_RELATIVE_PATH,
};
use crate::gabkit_text::{
    check_gkrt, is_valid_name, is_valid_size, normalize_color, tmp_to_gkrt, GkrtIssue,
};
use crate::generation::{
    compile_placeholders, dynamic_entries_have_errors, language_file_stem, resolve_value_for_mode,
    snapshot_file, source_placeholder_map_with_tokens, GenerateResult, GeneratedFile, RenderMode,
};
use crate::link_csharp::LINK_CSHARP_RELATIVE_PATH;
use crate::link_manifest::{build_link_manifest_report, serialize_link_manifest};
use crate::token_cache::TextTokenCache;
use crate::workspace::{atomic_write, Workspace, WorkspaceError};
use csv::WriterBuilder;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path};

pub const GABKIT_FORMAT_VERSION: u32 = 1;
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
    /// `(table key, entry key)` of every dynamic entry, for the "skip on errors" rule.
    pub dynamic_entries: BTreeSet<(String, String)>,
    /// The validated output directory; None when `gabkit.output` is rejected.
    pub(crate) dir: Option<String>,
    /// The table names in this run's `languages.json`.
    pub(crate) tables: Vec<String>,
}

#[derive(Serialize)]
struct LanguagesFile {
    version: u32,
    source: String,
    locales: Vec<Locale>,
    /// Every table file written beside this one, so a baker can tell a stale `*.csv` from a table.
    tables: Vec<String>,
}

#[derive(Serialize)]
struct Locale {
    code: String,
    name: String,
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
    let name = language
        .strip_suffix(')')
        .and_then(|without_closing| without_closing.rsplit_once('('))
        .filter(|(_, code)| !code.trim().is_empty())
        .map(|(name, _)| name.trim())
        .filter(|name| !name.is_empty())
        .unwrap_or(language.trim());
    (language_file_stem(language), name.to_string())
}

/// The GabKit table name for a Unity output path: the stem minus `Localize`.
pub fn gabkit_table_name(output: &str) -> Option<String> {
    let normalized = output.replace('\\', "/");
    let file = normalized.rsplit('/').next()?;
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let name = stem
        .strip_suffix("Localize")
        .filter(|n| !n.is_empty())
        .unwrap_or(stem);
    (!name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'))
    .then(|| name.to_string())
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

/// Builds every GabKit file and the validation diagnostics. None when the mode is off.
pub fn build_gabkit_output(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
) -> Option<GabkitOutput> {
    let config = workspace.gabkit.as_ref()?;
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
        return Some(out);
    };
    if let Some(reason) = reserved_dir_reason(&dir, &workspace_owned_paths(workspace)) {
        out.diagnostics.push(
            Diagnostic::error(
                "gabkit_output_invalid",
                format!(
                    "gabkit.output {dir:?} must be a directory dedicated to Lokate's GabKit output, but {reason}."
                ),
            )
            .at_file("loc.json"),
        );
        return Some(out);
    };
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
    for table in workspace.tables.values().filter(|table| !table.is_resource) {
        let Some(output) = table.output_path() else {
            continue;
        };
        let Some(name) = gabkit_table_name(output) else {
            out.diagnostics.push(
                Diagnostic::error(
                    "gabkit_invalid_table_name",
                    format!(
                        "Output {output} does not give a GabKit table name (letters, digits, _ and - only)."
                    ),
                )
                .at_entry(&table.key, "", None),
            );
            continue;
        };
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
            let mut texts = Vec::with_capacity(workspace.languages.len());
            let mut cell_issues = Vec::new();
            for (index, language) in workspace.languages.iter().enumerate() {
                let value = entry
                    .values
                    .get(language)
                    .cloned()
                    .or_else(|| entry.format.clone())
                    .unwrap_or_default();
                let value = compile_placeholders(&value, &placeholder_map);
                let resolved = resolve_value_for_mode(
                    workspace,
                    token_cache,
                    &table.key,
                    &value,
                    language,
                    RenderMode::Gabkit,
                );
                let mut conversion = tmp_to_gkrt(&resolved, &known_style, &locales[index].0);
                if conversion.issues.is_empty() {
                    if let Err(issue) = check_gkrt(&conversion.text) {
                        conversion.issues.push(issue);
                    }
                }
                cell_issues.extend(conversion.issues.into_iter().map(|issue| (index, issue)));
                texts.push(conversion.text);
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
                    let language = (languages.len() < workspace.languages.len())
                        .then(|| &workspace.languages[*languages.first().expect("non-empty")]);
                    out.diagnostics
                        .push(Diagnostic::error(issue.code, issue.message).at_entry(
                            &table.key,
                            &entry.key,
                            language.map(String::as_str),
                        ));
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
        out.files.push(GabkitFile {
            kind: KIND_LOCALIZATION,
            key: table.key.clone(),
            relative_path: format!("{dir}/{name}.csv"),
            bytes: writer.into_inner().expect("flush to memory"),
        });
    }

    // dynamic.json
    let dynamic_report =
        build_dynamic_schema_report_for_mode(workspace, token_cache, RenderMode::Gabkit);
    out.dynamic_entries = dynamic_report.dynamic_entries.clone();
    let dynamic_has_errors = dynamic_report.has_errors();
    if let Some(mut schema) = dynamic_report.schema.filter(|_| !dynamic_has_errors) {
        // The GabKit file names languages by code, as languages.json does.
        schema.source_language = locales[0].0.clone();
        for table in &mut schema.tables {
            let name = workspace
                .table(&table.key)
                .and_then(|table| table.output_path())
                .and_then(gabkit_table_name);
            match name {
                Some(name) => table.output = format!("{name}.csv"),
                None => {
                    table.output = String::new();
                    out.diagnostics.push(
                        Diagnostic::error(
                            "gabkit_dynamic_table_without_output",
                            "Dynamic entries need a table with a localization output for GabKit to find their keys.",
                        )
                        .at_entry(&table.key, "", None),
                    );
                }
            }
            for entry in &mut table.entries {
                entry.value = tmp_to_gkrt(&entry.value, &known_style, &locales[0].0).text;
                for parameter in &entry.params {
                    if parameter.data_type == DynamicDataType::Unknown {
                        out.diagnostics.push(
                            Diagnostic::error(
                                "gabkit_dynamic_parameter_type",
                                format!(
                                    "Dynamic parameter {{{}}} has no int, float, bool or string type GabKit can use.",
                                    parameter.source_token
                                ),
                            )
                            .at_entry(&table.key, &entry.key, Some(&workspace.source_language)),
                        );
                    }
                }
            }
        }
        match serialize_dynamic_schema(&schema) {
            Ok(bytes) => out.files.push(GabkitFile {
                kind: KIND_DYNAMIC,
                key: "lokate_dynamic".to_string(),
                relative_path: format!("{dir}/{DYNAMIC_FILE}"),
                bytes,
            }),
            Err(error) => out.diagnostics.push(Diagnostic::error(
                "gabkit_dynamic_serialize",
                error.to_string(),
            )),
        }
    }

    // <Table>.links.json
    for artifact in build_link_manifest_report(workspace, token_cache).artifacts {
        let (Some(manifest), false) = (&artifact.manifest, artifact.has_errors) else {
            continue;
        };
        let file = artifact
            .relative_path
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let Some(name) = file
            .strip_suffix(".link.json")
            .and_then(|stem| gabkit_table_name(&format!("{stem}.csv")))
        else {
            continue;
        };
        if let Ok(bytes) = serialize_link_manifest(manifest) {
            out.files.push(GabkitFile {
                kind: KIND_LINKS,
                key: artifact.table.clone(),
                relative_path: format!("{dir}/{name}.links.json"),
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
            source: locales[0].0.clone(),
            locales: locales
                .iter()
                .map(|(code, name)| Locale {
                    code: code.clone(),
                    name: name.clone(),
                })
                .collect(),
            tables: produced_tables.iter().cloned().collect(),
        },
    );
    out.tables = produced_tables.into_iter().collect();
    Some(out)
}

fn normalize_path(path: &str) -> String {
    let path = path.trim().replace('\\', "/").to_lowercase();
    path.strip_prefix("./").unwrap_or(&path).to_string()
}

/// Everything under the workspace that Unity generation, sources or tooling owns.
fn workspace_owned_paths(workspace: &Workspace) -> BTreeMap<String, String> {
    let mut owned = BTreeMap::new();
    let mut add = |path: &str, what: String| {
        if !path.trim().is_empty() {
            owned.entry(normalize_path(path)).or_insert(what);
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
        add(
            &metadata.output,
            format!("the Unity output of table {}", metadata.key),
        );
        if !metadata.output.trim().is_empty() {
            let link = Path::new(&metadata.output).with_extension("link.json");
            add(
                &link.to_string_lossy(),
                format!("the link manifest of table {}", metadata.key),
            );
        }
    }
    for metadata in &workspace.locs {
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
    add(
        DYNAMIC_SCHEMA_RELATIVE_PATH,
        "the dynamic schema".to_string(),
    );
    add(
        DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH,
        "the dynamic metadata file".to_string(),
    );
    add(
        &dynamic_additional_file_relative_path(&workspace.dynamic_analyzer),
        "the dynamic metadata file".to_string(),
    );
    add(
        LINK_CSHARP_RELATIVE_PATH,
        "the generated link C# file".to_string(),
    );
    owned
}

/// Why a directory cannot hold GabKit output. Generate removes files there that it wrote on an
/// earlier run, so the directory must hold nothing else the workspace uses: not a table source, a
/// resource table, a Unity output, a JSON source, a snapshot or a character set.
fn reserved_dir_reason(dir: &str, owned: &BTreeMap<String, String>) -> Option<String> {
    let dir = normalize_path(dir);
    let first = dir.split('/').next().unwrap_or_default();
    if matches!(first, ".lokate" | "character-set" | "resource") {
        return Some(format!("{first} is managed by Lokate"));
    }
    owned
        .iter()
        .find(|(path, _)| {
            path.rsplit_once('/')
                .is_some_and(|(parent, _)| parent == dir)
        })
        .map(|(path, what)| format!("it already holds {path}, {what}"))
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

/// Validation diagnostics for a workspace in GabKit mode; empty when the mode is off.
pub fn validate_gabkit(workspace: &Workspace, token_cache: &mut TextTokenCache) -> Vec<Diagnostic> {
    build_gabkit_output(workspace, token_cache)
        .map(|output| output.diagnostics)
        .unwrap_or_default()
}

/// The `tables` of an existing `languages.json` that this module wrote, or none when the file is
/// missing, is a symlink or is not a GabKit `languages.json` (a `version` and a `tables` list).
fn listed_tables(directory: &Path) -> Vec<String> {
    let path = directory.join("languages.json");
    if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.file_type().is_file()) {
        return Vec::new();
    }
    let Some(value) = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
    else {
        return Vec::new();
    };
    if !value
        .get("version")
        .is_some_and(serde_json::Value::is_number)
    {
        return Vec::new();
    }
    value
        .get("tables")
        .and_then(|tables| tables.as_array())
        .map(|tables| {
            tables
                .iter()
                .filter_map(|name| name.as_str())
                .filter(|name| {
                    !name.is_empty()
                        && name.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
                        })
                })
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The files of tables that the workspace's current `languages.json` lists and this run no longer
/// writes, as workspace-relative paths. Only these exact names are ever stale: nothing unlisted,
/// no symlink and no other directory entry.
fn stale_table_files(workspace_root: &Path, dir: &str, new_tables: &[String]) -> Vec<String> {
    let directory = workspace_root.join(dir);
    if !fs::symlink_metadata(&directory).is_ok_and(|meta| meta.file_type().is_dir()) {
        return Vec::new();
    }
    let mut stale = Vec::new();
    for name in listed_tables(&directory) {
        if new_tables.contains(&name) {
            continue;
        }
        for extension in [".csv", ".links.json"] {
            let file = directory.join(format!("{name}{extension}"));
            if !fs::symlink_metadata(&file).is_ok_and(|meta| meta.file_type().is_file()) {
                continue;
            }
            // On a case-insensitive filesystem a case-only rename names the file just written.
            let renamed = new_tables.iter().any(|new| {
                new.eq_ignore_ascii_case(&name)
                    && fs::canonicalize(&file).ok()
                        == fs::canonicalize(directory.join(format!("{new}{extension}"))).ok()
            });
            if !renamed {
                stale.push(format!("{dir}/{name}{extension}"));
            }
        }
    }
    stale
}

/// Writes the GabKit files beneath `destination_root`. Unchanged files are left alone.
///
/// Generate removes only what an earlier run wrote: `<T>.csv` and `<T>.links.json` for a table `T`
/// that the workspace's previous `languages.json` lists and this run no longer produces. Into
/// another destination (`generate --check`) it reports them in `result.stale_files` instead.
pub(crate) fn write_gabkit_outputs(
    workspace: &Workspace,
    destination_root: &Path,
    token_cache: &mut TextTokenCache,
    validation_report: &DiagnosticReport,
    result: &mut GenerateResult,
    snapshot_existing: bool,
) -> crate::workspace::Result<()> {
    let Some(output) = build_gabkit_output(workspace, token_cache) else {
        return Ok(());
    };
    let Some(dir) = output.dir.clone() else {
        return Ok(());
    };
    // Read before languages.json is rewritten.
    let stale = stale_table_files(&workspace.root, &dir, &output.tables);
    let dynamic_blocked = dynamic_entries_have_errors(validation_report, &output.dynamic_entries);
    let mut wrote_dynamic = false;
    for file in &output.files {
        if file.kind == KIND_DYNAMIC {
            if dynamic_blocked {
                result.warnings.push(
                    "gabkit_dynamic_skipped: opted-in dynamic localization has validation errors"
                        .to_string(),
                );
                continue;
            }
            wrote_dynamic = true;
        }
        let full_path = destination_root.join(&file.relative_path);
        write_if_changed(workspace, &full_path, &file.bytes, snapshot_existing)?;
        result.generated_files.push(GeneratedFile {
            key: file.key.clone(),
            path: full_path.display().to_string(),
            kind: file.kind.to_string(),
        });
    }
    if !wrote_dynamic {
        let stale_dynamic = destination_root.join(format!("{dir}/{DYNAMIC_FILE}"));
        if fs::symlink_metadata(&stale_dynamic).is_ok_and(|meta| meta.file_type().is_file()) {
            remove_stale(workspace, &stale_dynamic, snapshot_existing)?;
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
