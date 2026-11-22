use crate::diagnostics::{Diagnostic, Severity};
use crate::generation::{
    compile_placeholders, resolve_value_for_mode, source_placeholder_map_with_tokens, RenderMode,
};
use crate::parser::Token;
use crate::token_cache::{TextTokenCache, TokenLocation};
use crate::workspace::{FileMetadata, Workspace, WorkspaceError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const DYNAMIC_SCHEMA_VERSION: u32 = 1;
/// Legacy output path retained so Generate can remove artifacts from older Lokate versions.
pub const DYNAMIC_SCHEMA_RELATIVE_PATH: &str = "final/LokateDynamic.schema.json";
pub const DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH: &str = "final/LokateDynamic.additionalfile";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicLocalizationSchema {
    pub schema_version: u32,
    pub source_language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unity_additional_file: Option<String>,
    pub tables: Vec<DynamicTableSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicTableSchema {
    pub key: String,
    pub source: String,
    pub output: String,
    pub entries: Vec<DynamicEntrySchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicEntrySchema {
    pub key: String,
    pub value: String,
    pub params: Vec<DynamicParameterSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicParameterSchema {
    pub index: usize,
    pub source_token: String,
    pub data_type: DynamicDataType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DynamicDataType {
    Int,
    Float,
    Bool,
    String,
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct DynamicSchemaReport {
    pub schema: Option<DynamicLocalizationSchema>,
    pub diagnostics: Vec<Diagnostic>,
    pub dynamic_entries: BTreeSet<(String, String)>,
}

impl DynamicSchemaReport {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    }
}

pub fn build_dynamic_schema_report(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
) -> DynamicSchemaReport {
    build_dynamic_schema_report_for_mode(workspace, token_cache, RenderMode::Unity)
}

/// `RenderMode::Gabkit` resolves each entry's compiled value with `<style=name>` tags and
/// omits the Unity additional-file path; the caller converts the value to GabKit rich text.
pub(crate) fn build_dynamic_schema_report_for_mode(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
    mode: RenderMode,
) -> DynamicSchemaReport {
    let mut dynamic_metadata = workspace
        .locs
        .iter()
        .filter(|metadata| {
            metadata.is_translator
                && workspace
                    .table(&metadata.key)
                    .is_some_and(|table| table.entries.values().any(|entry| entry.is_dynamic))
        })
        .collect::<Vec<_>>();
    dynamic_metadata.sort_by(|left, right| {
        left.key
            .to_ascii_lowercase()
            .cmp(&right.key.to_ascii_lowercase())
            .then_with(|| {
                normalize_relative_path(&left.path).cmp(&normalize_relative_path(&right.path))
            })
    });
    let mut report = DynamicSchemaReport::default();
    let analyzer_name =
        validate_analyzer_configuration(&workspace.dynamic_analyzer, &mut report.diagnostics);
    if dynamic_metadata.is_empty() {
        return report;
    }
    let unity_additional_file = analyzer_name
        .as_deref()
        .filter(|_| mode == RenderMode::Unity)
        .map(dynamic_additional_file_relative_path);

    validate_output_collisions(
        workspace,
        unity_additional_file.as_deref(),
        &mut report.diagnostics,
    );

    let mut canonical_tables = BTreeMap::<String, &FileMetadata>::new();
    for metadata in dynamic_metadata {
        let Some(table) = workspace.table(&metadata.key) else {
            report.diagnostics.push(
                Diagnostic::error(
                    "dynamic_table_missing",
                    format!(
                        "Dynamic localization table {} could not be loaded.",
                        metadata.key
                    ),
                )
                .at_file("loc.json"),
            );
            continue;
        };
        for entry in table.entries.values().filter(|entry| entry.is_dynamic) {
            report
                .dynamic_entries
                .insert((table.key.clone(), entry.key.clone()));
        }
        canonical_tables
            .entry(table.key.clone())
            .or_insert(metadata);
    }

    let mut tables = Vec::new();
    for (canonical_key, metadata) in canonical_tables {
        let Some(table) = workspace.table(&canonical_key) else {
            continue;
        };
        let mut entries = Vec::new();
        for entry in table.entries.values().filter(|entry| entry.is_dynamic) {
            let Some(source) = entry.values.get(&workspace.source_language) else {
                report.diagnostics.push(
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
                continue;
            };
            let analysis = token_cache.analysis_for_location_or_text(
                &TokenLocation::language(&table.key, &entry.key, &workspace.source_language),
                source,
            );
            let mut seen = BTreeSet::new();
            let mut params = Vec::new();
            for token in analysis.tokens {
                let Token::Placeholder {
                    name, raw, span, ..
                } = token
                else {
                    continue;
                };
                if !seen.insert(raw) {
                    continue;
                }
                let source_token = name.trim().to_string();
                let data_type = infer_data_type(&source_token);
                if data_type == DynamicDataType::Unknown {
                    report.diagnostics.push(
                        Diagnostic::warning(
                            "dynamic_parameter_type_unknown",
                            format!(
                                "Could not infer a dynamic parameter type from {{{source_token}}}."
                            ),
                        )
                        .at_entry(&table.key, &entry.key, Some(&workspace.source_language))
                        .at_span(span),
                    );
                }
                params.push(DynamicParameterSchema {
                    index: params.len(),
                    source_token,
                    data_type,
                });
            }
            let placeholder_map = source_placeholder_map_with_tokens(source, token_cache);
            let compiled = compile_placeholders(source, &placeholder_map);
            let value = resolve_value_for_mode(
                workspace,
                token_cache,
                &table.key,
                &compiled,
                &workspace.source_language,
                mode,
            );
            entries.push(DynamicEntrySchema {
                key: entry.key.clone(),
                value,
                params,
            });
        }
        tables.push(DynamicTableSchema {
            key: table.key.clone(),
            source: metadata.path.clone(),
            output: table.output.clone().unwrap_or_default(),
            entries,
        });
    }

    report.schema = Some(DynamicLocalizationSchema {
        schema_version: DYNAMIC_SCHEMA_VERSION,
        source_language: workspace.source_language.clone(),
        unity_additional_file,
        tables,
    });
    report
}

pub fn serialize_dynamic_schema(
    schema: &DynamicLocalizationSchema,
) -> Result<Vec<u8>, WorkspaceError> {
    let mut bytes = serde_json::to_vec_pretty(schema)?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn dynamic_additional_file_relative_path(analyzer_name: &str) -> String {
    format!("final/LokateDynamic.{analyzer_name}.additionalfile")
}

pub fn is_known_dynamic_additional_file(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    normalized.starts_with("final/LokateDynamic.")
        && normalized.ends_with(".additionalfile")
        && !normalized["final/".len()..].contains('/')
}

fn validate_analyzer_configuration(
    analyzer_name: &str,
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let analyzer_name = analyzer_name.trim();
    if !is_valid_analyzer_name(analyzer_name) {
        diagnostics.push(
            Diagnostic::error(
                "dynamic_analyzer_invalid",
                "dynamicAnalyzer must be a non-empty safe analyzer assembly name without path separators.",
            )
            .at_file("loc.json"),
        );
        return None;
    }
    Some(analyzer_name.to_string())
}

fn validate_output_collisions(
    workspace: &Workspace,
    unity_additional_file: Option<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let schema_path = normalize_relative_path(DYNAMIC_SCHEMA_RELATIVE_PATH);
    let generic_additional_path = normalize_relative_path(DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH);
    let additional_path = unity_additional_file.map(normalize_relative_path);
    for metadata in &workspace.locs {
        let output = normalize_relative_path(&metadata.output);
        let collision = output == schema_path
            || output == generic_additional_path
            || additional_path
                .as_deref()
                .is_some_and(|candidate| output == candidate);
        if collision {
            diagnostics.push(
                Diagnostic::error(
                    "dynamic_output_collision",
                    format!(
                        "Localization output {} collides with a dynamic metadata artifact.",
                        metadata.output
                    ),
                )
                .at_entry(&metadata.key, "", None)
                .at_file("loc.json"),
            );
        }
    }
}

fn is_valid_analyzer_name(name: &str) -> bool {
    !name.is_empty()
        && !name.ends_with('.')
        && !name.ends_with(' ')
        && !matches!(name, "." | "..")
        && !name
            .chars()
            .any(|character| character.is_control() || r#"<>:\"/\\|?*"#.contains(character))
}

fn normalize_relative_path(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

fn infer_data_type(sample: &str) -> DynamicDataType {
    if sample.eq_ignore_ascii_case("true") || sample.eq_ignore_ascii_case("false") {
        return DynamicDataType::Bool;
    }
    if is_integer_literal(sample) {
        return if sample.parse::<i32>().is_ok() {
            DynamicDataType::Int
        } else {
            DynamicDataType::Unknown
        };
    }
    if looks_like_numeric_sample(sample) {
        if let Ok(value) = sample.parse::<f32>() {
            if value.is_finite() {
                return DynamicDataType::Float;
            }
        }
        return DynamicDataType::Unknown;
    }
    DynamicDataType::String
}

fn looks_like_numeric_sample(sample: &str) -> bool {
    sample
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_digit() || matches!(character, '+' | '-' | '.'))
        || matches!(
            sample.to_ascii_lowercase().as_str(),
            "nan" | "inf" | "infinity"
        )
}

fn is_integer_literal(sample: &str) -> bool {
    let digits = sample
        .strip_prefix('+')
        .or_else(|| sample.strip_prefix('-'))
        .unwrap_or(sample);
    !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{generate_workspace, validate_workspace};
    use std::fs;

    const ENGLISH: &str = "English(en)";
    const VIETNAMESE: &str = "Vietnamese(vi)";

    #[test]
    fn infers_v1_types() {
        assert_eq!(infer_data_type("-3"), DynamicDataType::Int);
        assert_eq!(infer_data_type("+3"), DynamicDataType::Int);
        assert_eq!(infer_data_type("10.0"), DynamicDataType::Float);
        assert_eq!(infer_data_type("1e3"), DynamicDataType::Float);
        assert_eq!(infer_data_type("TRUE"), DynamicDataType::Bool);
        assert_eq!(infer_data_type("2147483648"), DynamicDataType::Unknown);
        assert_eq!(infer_data_type("NaN"), DynamicDataType::Unknown);
        assert_eq!(infer_data_type("damage"), DynamicDataType::String);
        assert_eq!(infer_data_type("hero_name"), DynamicDataType::String);
    }

    #[test]
    fn accepts_only_known_additional_file_paths() {
        assert!(is_known_dynamic_additional_file(
            DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH
        ));
        assert!(is_known_dynamic_additional_file(
            "final/LokateDynamic.Game.Localization.additionalfile"
        ));
        assert!(!is_known_dynamic_additional_file(
            "../LokateDynamic.Game.Localization.additionalfile"
        ));
        assert!(!is_known_dynamic_additional_file(
            "final/nested/LokateDynamic.Game.Localization.additionalfile"
        ));
    }

    #[test]
    fn builds_compiled_entries_with_ordered_parameters() {
        let (_root, mut workspace) = load_dynamic_workspace(
            &[
                ("Key_2", "Enable {TRUE} for {hero}", "Bật {TRUE} cho {hero}"),
                (
                    "Key_1",
                    "Deal {10.0} damage in {3} times.",
                    "Gây {10.0} sát thương trong {3} lần.",
                ),
                ("Static", "No parameters", "Không có tham số"),
                ("Unmarked", "Spend {5} mana", "Dùng {5} mana"),
            ],
            None,
        );
        workspace
            .table_mut("combat")
            .unwrap()
            .entries
            .get_mut("Unmarked")
            .unwrap()
            .is_dynamic = false;
        let mut token_cache = TextTokenCache::from_workspace(&workspace);
        let report = build_dynamic_schema_report(&workspace, &mut token_cache);

        assert!(!report.has_errors());
        assert!(!report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "dynamic_parameter_type_unknown"
                && diagnostic.key.as_deref() == Some("Key_2")
        }));
        let schema = report.schema.unwrap();
        assert_eq!(schema.schema_version, 1);
        assert_eq!(schema.tables.len(), 1);
        assert_eq!(schema.tables[0].entries.len(), 3);
        assert_eq!(schema.tables[0].entries[0].key, "Key_1");
        assert_eq!(
            schema.tables[0].entries[0].value,
            "Deal {0} damage in {1} times."
        );
        assert_eq!(
            schema.tables[0].entries[0].params,
            vec![
                DynamicParameterSchema {
                    index: 0,
                    source_token: "10.0".to_string(),
                    data_type: DynamicDataType::Float,
                },
                DynamicParameterSchema {
                    index: 1,
                    source_token: "3".to_string(),
                    data_type: DynamicDataType::Int,
                },
            ]
        );
        assert_eq!(
            schema.tables[0].entries[1].params[0].data_type,
            DynamicDataType::Bool
        );
        assert_eq!(
            schema.tables[0].entries[1].params[1].data_type,
            DynamicDataType::String
        );
        assert_eq!(schema.tables[0].entries[2].key, "Static");
        assert_eq!(schema.tables[0].entries[2].value, "No parameters");
        assert!(schema.tables[0].entries[2].params.is_empty());
        assert!(!schema.tables[0]
            .entries
            .iter()
            .any(|entry| entry.key == "Unmarked"));
        let serialized = serde_json::to_value(&schema).unwrap();
        assert_eq!(
            serialized["tables"][0]["entries"][1]["params"][1]["dataType"],
            "string"
        );
    }

    #[test]
    fn preserves_unknown_for_unsupported_numeric_samples() {
        let (_root, workspace) = load_dynamic_workspace(
            &[("Overflow", "Value {2147483648}", "Giá trị {2147483648}")],
            None,
        );
        let mut token_cache = TextTokenCache::from_workspace(&workspace);
        let report = build_dynamic_schema_report(&workspace, &mut token_cache);

        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "dynamic_parameter_type_unknown"
                && diagnostic.key.as_deref() == Some("Overflow")
        }));
        let schema = report.schema.unwrap();
        assert_eq!(schema.schema_version, 1);
        assert_eq!(
            schema.tables[0].entries[0].params[0].data_type,
            DynamicDataType::Unknown
        );
    }

    #[test]
    fn writes_only_unity_additional_file_and_cleans_it_when_disabled() {
        let (root, mut workspace) = load_dynamic_workspace(
            &[(
                "Key_1",
                "Deal {10.0} damage in {3} times.",
                "Gây {10.0} sát thương trong {3} lần.",
            )],
            Some("Game.LocalizationGenerator"),
        );

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "dynamic_schema"), 0);
        assert_eq!(generated_kind_count(&result, "dynamic_additional_file"), 1);
        let schema_path = root.path().join(DYNAMIC_SCHEMA_RELATIVE_PATH);
        let additional_path = root
            .path()
            .join("final/LokateDynamic.Game.LocalizationGenerator.additionalfile");
        assert!(!schema_path.exists());
        let generated_schema: DynamicLocalizationSchema =
            serde_json::from_slice(&fs::read(&additional_path).unwrap()).unwrap();
        assert_eq!(generated_schema.schema_version, 1);
        assert_eq!(
            generated_schema.unity_additional_file.as_deref(),
            Some("final/LokateDynamic.Game.LocalizationGenerator.additionalfile")
        );
        assert_eq!(generated_schema.tables[0].entries[0].key, "Key_1");

        workspace
            .table_mut("combat")
            .unwrap()
            .entries
            .get_mut("Key_1")
            .unwrap()
            .is_dynamic = false;
        generate_workspace(&workspace, false).unwrap();
        assert!(!schema_path.exists());
        assert!(!additional_path.exists());
    }

    #[test]
    fn writes_default_analyzer_additional_file_when_configuration_is_omitted() {
        let (root, workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            None,
        );
        fs::create_dir_all(root.path().join("final")).unwrap();
        fs::write(
            root.path().join(DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH),
            b"stale generic",
        )
        .unwrap();

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "dynamic_schema"), 0);
        assert_eq!(generated_kind_count(&result, "dynamic_additional_file"), 1);
        assert!(!root.path().join(DYNAMIC_SCHEMA_RELATIVE_PATH).exists());
        assert!(!root
            .path()
            .join(DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH)
            .exists());
        assert!(root
            .path()
            .join("final/LokateDynamic.Game.LocalizationGenerator.additionalfile")
            .exists());
    }

    #[test]
    fn alternate_root_generation_keeps_dynamic_metadata_in_the_destination() {
        let (root, workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            None,
        );
        let destination = tempfile::tempdir().unwrap();
        let relative_path = "final/LokateDynamic.Game.LocalizationGenerator.additionalfile";
        fs::create_dir_all(root.path().join("final")).unwrap();
        fs::write(root.path().join(relative_path), b"original source artifact").unwrap();
        fs::write(
            root.path().join(DYNAMIC_SCHEMA_RELATIVE_PATH),
            b"legacy source artifact",
        )
        .unwrap();

        let result = crate::generate_workspace_to(&workspace, destination.path(), false).unwrap();

        assert_eq!(
            fs::read(root.path().join(relative_path)).unwrap(),
            b"original source artifact"
        );
        assert_eq!(
            fs::read(root.path().join(DYNAMIC_SCHEMA_RELATIVE_PATH)).unwrap(),
            b"legacy source artifact"
        );
        assert!(destination.path().join(relative_path).is_file());
        assert!(!destination
            .path()
            .join(DYNAMIC_SCHEMA_RELATIVE_PATH)
            .exists());
        assert!(!root.path().join(".lokate/snapshots").exists());
        assert!(result
            .generated_files
            .iter()
            .all(|file| file.path.starts_with(destination.path().to_str().unwrap())));
    }

    #[test]
    fn aggregates_marked_keys_from_multiple_tables_into_one_file() {
        let (root, mut workspace) = load_dynamic_workspace(
            &[("Combat", "Deal {3} damage.", "Gây {3} sát thương.")],
            None,
        );
        let mut ui_table = workspace.table("combat").unwrap().clone();
        ui_table.key = "ui".to_string();
        ui_table.path = Some("translator/UITranslator.csv".to_string());
        ui_table.output = Some("final/UILocalize.csv".to_string());
        let mut ui_entry = ui_table.entries.remove("Combat").unwrap();
        ui_entry.key = "Ready".to_string();
        ui_entry
            .values
            .insert(ENGLISH.to_string(), "Ready".to_string());
        ui_entry
            .values
            .insert(VIETNAMESE.to_string(), "Sẵn sàng".to_string());
        ui_table.entries.insert("Ready".to_string(), ui_entry);
        ui_table.order = vec!["Ready".to_string()];
        workspace.tables.insert("ui".to_string(), ui_table);
        workspace.locs.push(FileMetadata {
            key: "ui".to_string(),
            path: "translator/UITranslator.csv".to_string(),
            output: "final/UILocalize.csv".to_string(),
            keyword: String::new(),
            stylize: false,
            style: String::new(),
            is_translator: true,
            linkable: None,
            link_source: None,
        });

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "dynamic_additional_file"), 1);
        let schema: DynamicLocalizationSchema = serde_json::from_slice(
            &fs::read(
                root.path()
                    .join("final/LokateDynamic.Game.LocalizationGenerator.additionalfile"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(schema.tables.len(), 2);
        assert_eq!(schema.tables[0].key, "combat");
        assert_eq!(schema.tables[1].key, "ui");
        assert_eq!(schema.tables[1].entries[0].key, "Ready");
        assert!(schema.tables[1].entries[0].params.is_empty());
    }

    #[test]
    fn replaces_legacy_schema_and_stale_analyzer_file() {
        let (root, workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            Some("Generator.Current"),
        );
        let legacy_schema = root.path().join(DYNAMIC_SCHEMA_RELATIVE_PATH);
        let stale_additional = root
            .path()
            .join("final/LokateDynamic.Generator.Previous.additionalfile");
        fs::create_dir_all(root.path().join("final")).unwrap();
        fs::write(&legacy_schema, b"legacy").unwrap();
        fs::write(&stale_additional, b"stale").unwrap();

        generate_workspace(&workspace, false).unwrap();

        assert!(!legacy_schema.exists());
        assert!(!stale_additional.exists());
        assert!(root
            .path()
            .join("final/LokateDynamic.Generator.Current.additionalfile")
            .exists());
    }

    #[test]
    fn forced_generation_with_placeholder_errors_removes_dynamic_metadata() {
        let (root, mut workspace) = load_dynamic_workspace(
            &[(
                "Key_1",
                "Deal {10.0} damage in {3} times.",
                "Gây {10.0} sát thương trong {3} lần.",
            )],
            None,
        );
        let additional_path = root
            .path()
            .join("final/LokateDynamic.Game.LocalizationGenerator.additionalfile");
        generate_workspace(&workspace, false).unwrap();
        workspace
            .table_mut("combat")
            .unwrap()
            .entries
            .get_mut("Key_1")
            .unwrap()
            .values
            .insert(VIETNAMESE.to_string(), "Gây {10.0} sát thương.".to_string());

        let report = validate_workspace(&workspace);
        assert!(report.has_errors());
        let result = generate_workspace(&workspace, true).unwrap();
        assert!(result
            .warnings
            .iter()
            .any(|warning| warning.starts_with("dynamic_metadata_skipped:")));
        assert!(!additional_path.exists());
    }

    #[test]
    fn rejects_invalid_global_analyzer_name() {
        let (_root, workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            None,
        );
        for invalid in [" ", "../Generator"] {
            let mut invalid_workspace = workspace.clone();
            invalid_workspace.dynamic_analyzer = invalid.to_string();
            let report = validate_workspace(&invalid_workspace);
            assert!(report.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "dynamic_analyzer_invalid"
                    && diagnostic.severity == Severity::Error
            }));
        }
    }

    #[test]
    fn rejects_outputs_colliding_with_global_or_legacy_dynamic_paths() {
        let (_root, workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            Some("Studio.Project.Generator"),
        );
        for output in [
            "final/LokateDynamic.Studio.Project.Generator.additionalfile",
            DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH,
        ] {
            let mut colliding_workspace = workspace.clone();
            colliding_workspace.locs[0].output = output.to_string();
            let report = validate_workspace(&colliding_workspace);
            assert!(report.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "dynamic_output_collision"
                    && diagnostic.severity == Severity::Error
            }));
        }
    }

    #[test]
    fn treats_extra_target_placeholders_as_dynamic_errors() {
        let (_root, workspace) = load_dynamic_workspace(
            &[(
                "Key_1",
                "Deal {3} damage.",
                "Gây {3} sát thương trong {4} lần.",
            )],
            None,
        );

        let report = validate_workspace(&workspace);
        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "extra_placeholder"
                && diagnostic.severity == Severity::Error
                && diagnostic.table.as_deref() == Some("combat")
        }));
    }

    #[test]
    fn forced_generation_keeps_metadata_for_errors_on_unmarked_keys() {
        let (root, mut workspace) = load_dynamic_workspace(
            &[
                ("Marked", "Deal {3} damage.", "Gây {3} sát thương."),
                ("Unmarked", "Spend {5} mana.", "Dùng mana."),
            ],
            None,
        );
        workspace
            .table_mut("combat")
            .unwrap()
            .entries
            .get_mut("Unmarked")
            .unwrap()
            .is_dynamic = false;

        let report = validate_workspace(&workspace);
        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.severity == Severity::Error && diagnostic.key.as_deref() == Some("Unmarked")
        }));
        let result = generate_workspace(&workspace, true).unwrap();
        assert_eq!(generated_kind_count(&result, "dynamic_additional_file"), 1);
        let schema: DynamicLocalizationSchema = serde_json::from_slice(
            &fs::read(
                root.path()
                    .join("final/LokateDynamic.Game.LocalizationGenerator.additionalfile"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(schema.tables[0].entries.len(), 1);
        assert_eq!(schema.tables[0].entries[0].key, "Marked");
    }

    #[test]
    fn ignores_legacy_isdynamic_without_row_marks() {
        let (root, _workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            None,
        );
        let csv_path = root.path().join("translator/CombatTranslator.csv");
        fs::write(
            &csv_path,
            format!(
                "Key,Id,{ENGLISH},{VIETNAMESE}\nKey_1,,Deal {{3}} damage.,Gây {{3}} sát thương.\n"
            ),
        )
        .unwrap();
        let workspace = Workspace::load(root.path()).unwrap();

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "dynamic_additional_file"), 0);
        assert!(!root
            .path()
            .join(DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH)
            .exists());
    }

    fn load_dynamic_workspace(
        rows: &[(&str, &str, &str)],
        analyzer: Option<&str>,
    ) -> (tempfile::TempDir, Workspace) {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("translator")).unwrap();
        fs::write(
            root.path().join("language.json"),
            serde_json::to_vec(&vec![ENGLISH, VIETNAMESE]).unwrap(),
        )
        .unwrap();
        let metadata = serde_json::json!({
            "key": "combat",
            "path": "translator/CombatTranslator.csv",
            "output": "final/CombatLocalize.csv",
            "istranslator": true
        });
        let mut loc_document = serde_json::json!({
            "tables": [metadata]
        });
        if let Some(analyzer) = analyzer {
            loc_document["dynamicAnalyzer"] = serde_json::Value::String(analyzer.to_string());
        }
        fs::write(
            root.path().join("loc.json"),
            serde_json::to_vec(&loc_document).unwrap(),
        )
        .unwrap();
        fs::write(root.path().join("ref.json"), b"[]").unwrap();
        fs::write(root.path().join("style.json"), b"{}").unwrap();

        let mut csv = format!("Key,Id,{ENGLISH},{VIETNAMESE},Dynamic\n");
        for (key, source, target) in rows {
            csv.push_str(&format!("{key},,{source},{target},true\n"));
        }
        fs::write(root.path().join("translator/CombatTranslator.csv"), csv).unwrap();
        let workspace = Workspace::load(root.path()).unwrap();
        (root, workspace)
    }

    fn generated_kind_count(result: &crate::GenerateResult, kind: &str) -> usize {
        result
            .generated_files
            .iter()
            .filter(|file| file.kind == kind)
            .count()
    }
}
