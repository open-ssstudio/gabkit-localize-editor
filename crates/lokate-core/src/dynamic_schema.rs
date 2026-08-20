use crate::diagnostics::{Diagnostic, Severity};
use crate::generation::{
    compile_placeholders, resolve_value_with_tokens, source_placeholder_map_with_tokens,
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
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct DynamicSchemaReport {
    pub schema: Option<DynamicLocalizationSchema>,
    pub diagnostics: Vec<Diagnostic>,
    pub dynamic_tables: BTreeSet<String>,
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
    let mut dynamic_metadata = workspace
        .locs
        .iter()
        .filter(|metadata| metadata.is_dynamic)
        .collect::<Vec<_>>();
    dynamic_metadata.sort_by(|left, right| {
        left.key
            .to_ascii_lowercase()
            .cmp(&right.key.to_ascii_lowercase())
            .then_with(|| {
                normalize_relative_path(&left.path).cmp(&normalize_relative_path(&right.path))
            })
    });
    if dynamic_metadata.is_empty() {
        return DynamicSchemaReport::default();
    }

    let mut report = DynamicSchemaReport::default();
    let analyzer_name = validate_analyzer_configuration(&dynamic_metadata, &mut report.diagnostics);
    let unity_additional_file = analyzer_name
        .as_deref()
        .map(dynamic_additional_file_relative_path);

    validate_output_collisions(
        workspace,
        unity_additional_file.as_deref(),
        &mut report.diagnostics,
    );

    let mut canonical_tables = BTreeMap::<String, &FileMetadata>::new();
    for metadata in dynamic_metadata {
        if !metadata.is_translator {
            report.diagnostics.push(
                Diagnostic::error(
                    "dynamic_requires_translator",
                    "Dynamic localization requires istranslator to be true.",
                )
                .at_entry(&metadata.key, "", None)
                .at_file("loc.json"),
            );
            continue;
        }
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
        report.dynamic_tables.insert(table.key.clone());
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
        for entry in table.entries.values() {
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
            if params.is_empty() {
                continue;
            }
            let placeholder_map = source_placeholder_map_with_tokens(source, token_cache);
            let compiled = compile_placeholders(source, &placeholder_map);
            let value = resolve_value_with_tokens(
                workspace,
                token_cache,
                &table.key,
                &compiled,
                &workspace.source_language,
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
    metadata: &[&FileMetadata],
    diagnostics: &mut Vec<Diagnostic>,
) -> Option<String> {
    let configured = metadata
        .iter()
        .filter_map(|entry| entry.dynamic_analyzer.as_deref())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    if configured.len() > 1 {
        diagnostics.push(
            Diagnostic::error(
                "dynamic_analyzer_conflict",
                "All dynamic tables must use the same dynamicAnalyzer value.",
            )
            .at_file("loc.json"),
        );
        return None;
    }
    let analyzer_name = configured.into_iter().next();
    if let Some(name) = analyzer_name.as_deref() {
        if !is_valid_analyzer_name(name) {
            diagnostics.push(
                Diagnostic::error(
                    "dynamic_analyzer_invalid",
                    "dynamicAnalyzer must be a safe analyzer assembly name without path separators.",
                )
                .at_file("loc.json"),
            );
            return None;
        }
    }
    analyzer_name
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
    if is_integer_literal(sample) && sample.parse::<i32>().is_ok() {
        return DynamicDataType::Int;
    }
    if sample.contains('.') || sample.contains('e') || sample.contains('E') {
        if let Ok(value) = sample.parse::<f32>() {
            if value.is_finite() {
                return DynamicDataType::Float;
            }
        }
    }
    DynamicDataType::Unknown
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
        assert_eq!(infer_data_type("damage"), DynamicDataType::Unknown);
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
        let (_root, workspace) = load_dynamic_workspace(
            &[
                ("Key_2", "Enable {TRUE} for {hero}", "Bật {TRUE} cho {hero}"),
                (
                    "Key_1",
                    "Deal {10.0} damage in {3} times.",
                    "Gây {10.0} sát thương trong {3} lần.",
                ),
                ("Static", "No parameters", "Không có tham số"),
            ],
            None,
        );
        let mut token_cache = TextTokenCache::from_workspace(&workspace);
        let report = build_dynamic_schema_report(&workspace, &mut token_cache);

        assert!(!report.has_errors());
        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "dynamic_parameter_type_unknown"
                && diagnostic.key.as_deref() == Some("Key_2")
        }));
        let schema = report.schema.unwrap();
        assert_eq!(schema.schema_version, 1);
        assert_eq!(schema.tables.len(), 1);
        assert_eq!(schema.tables[0].entries.len(), 2);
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
        assert_eq!(generated_schema.tables[0].entries[0].key, "Key_1");

        workspace.locs[0].is_dynamic = false;
        generate_workspace(&workspace, false).unwrap();
        assert!(!schema_path.exists());
        assert!(!additional_path.exists());
    }

    #[test]
    fn writes_generic_additional_file_without_analyzer() {
        let (root, workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            None,
        );

        let result = generate_workspace(&workspace, false).unwrap();
        assert_eq!(generated_kind_count(&result, "dynamic_schema"), 0);
        assert_eq!(generated_kind_count(&result, "dynamic_additional_file"), 1);
        assert!(!root.path().join(DYNAMIC_SCHEMA_RELATIVE_PATH).exists());
        assert!(root
            .path()
            .join(DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH)
            .exists());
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
        let additional_path = root.path().join(DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH);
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
    fn rejects_conflicting_analyzer_names() {
        let (_root, mut workspace) = load_dynamic_workspace(
            &[("Key_1", "Deal {3} damage.", "Gây {3} sát thương.")],
            Some("Generator.One"),
        );
        let mut duplicate = workspace.locs[0].clone();
        duplicate.dynamic_analyzer = Some("Generator.Two".to_string());
        workspace.locs.push(duplicate);

        let report = validate_workspace(&workspace);
        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "dynamic_analyzer_conflict" && diagnostic.severity == Severity::Error
        }));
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
        let mut metadata = serde_json::json!({
            "key": "combat",
            "path": "translator/CombatTranslator.csv",
            "output": "final/CombatLocalize.csv",
            "istranslator": true,
            "isdynamic": true
        });
        if let Some(analyzer) = analyzer {
            metadata["dynamicAnalyzer"] = serde_json::Value::String(analyzer.to_string());
        }
        fs::write(
            root.path().join("loc.json"),
            serde_json::to_vec(&vec![metadata]).unwrap(),
        )
        .unwrap();
        fs::write(root.path().join("ref.json"), b"[]").unwrap();
        fs::write(root.path().join("style.json"), b"{}").unwrap();

        let mut csv = format!("Key,Id,{ENGLISH},{VIETNAMESE}\n");
        for (key, source, target) in rows {
            csv.push_str(&format!("{key},,{source},{target}\n"));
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
