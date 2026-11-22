use crate::diagnostics::{Diagnostic, Severity};
use crate::generation::resolve_reference_key_with_tokens;
use crate::parser::Token;
use crate::token_cache::{CsvTokenRef, TextTokenCache};
use crate::workspace::{FileMetadata, Workspace};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

pub const LINK_MANIFEST_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkElement {
    #[serde(rename = "type")]
    pub element_type: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkManifestEntry {
    pub source: LinkElement,
    pub targets: Vec<LinkElement>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LinkManifest {
    pub version: u32,
    pub entries: Vec<LinkManifestEntry>,
}

#[derive(Debug, Clone)]
pub struct LinkManifestArtifact {
    pub table: String,
    pub relative_path: String,
    pub manifest: Option<LinkManifest>,
    pub has_errors: bool,
}

#[derive(Debug, Clone, Default)]
pub struct LinkManifestReport {
    pub artifacts: Vec<LinkManifestArtifact>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone)]
struct LinkableDefinition {
    element_type: String,
}

#[derive(Debug)]
struct SourceDefinition<'a> {
    metadata: &'a FileMetadata,
    element_type: String,
    relative_path: String,
    has_errors: bool,
}

pub fn build_link_manifest_report(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
) -> LinkManifestReport {
    let mut report = LinkManifestReport::default();
    let linkable = build_linkable_registry(workspace, &mut report.diagnostics);
    let linkable_has_errors = report
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error);
    let mut sources = build_source_definitions(workspace, &mut report.diagnostics);
    validate_output_collisions(workspace, &mut sources, &mut report.diagnostics);

    for source in sources {
        let Some(table) = workspace.table(&source.metadata.key) else {
            report.diagnostics.push(
                Diagnostic::error(
                    "link_source_table_missing",
                    format!(
                        "Configured link source table {} is not loaded",
                        source.metadata.key
                    ),
                )
                .at_entry(&source.metadata.key, "", None),
            );
            report.artifacts.push(LinkManifestArtifact {
                table: source.metadata.key.to_lowercase(),
                relative_path: source.relative_path,
                manifest: None,
                has_errors: true,
            });
            continue;
        };

        let first_diagnostic = report.diagnostics.len();
        let mut entries = Vec::<LinkManifestEntry>::new();
        let mut entry_indices = BTreeMap::<String, usize>::new();

        for row_key in &table.order {
            let Some(entry) = table.entries.get(row_key) else {
                continue;
            };
            let format = entry.format.as_deref().unwrap_or_default();
            let references = direct_csv_references(format, token_cache);
            let link_references = references
                .into_iter()
                .filter_map(|reference| {
                    let definition = linkable.get(&reference.table.to_lowercase())?;
                    Some((reference, definition))
                })
                .collect::<Vec<_>>();

            let Some(source_id) = first_numeric_segment(row_key) else {
                if !link_references.is_empty() {
                    report.diagnostics.push(
                        Diagnostic::warning(
                            "unowned_link_reference",
                            "Row contains a linkable reference but its key has no numeric source ID",
                        )
                        .at_entry(&table.key, row_key, None),
                    );
                }
                continue;
            };

            let index = if let Some(index) = entry_indices.get(&source_id) {
                *index
            } else {
                let index = entries.len();
                entries.push(LinkManifestEntry {
                    source: LinkElement {
                        element_type: source.element_type.clone(),
                        id: source_id.clone(),
                    },
                    targets: Vec::new(),
                });
                entry_indices.insert(source_id.clone(), index);
                index
            };

            for (reference, definition) in link_references {
                let resolved_key = resolve_reference_key_with_tokens(
                    workspace,
                    token_cache,
                    &table.key,
                    &reference.key,
                    &workspace.source_language,
                );
                let Some(target_entry) = workspace.entry(&reference.table, &resolved_key) else {
                    report.diagnostics.push(
                        Diagnostic::error(
                            "unresolved_link_target",
                            format!(
                                "Link target {}#{} could not be resolved",
                                reference.table, resolved_key
                            ),
                        )
                        .at_entry(&table.key, row_key, None),
                    );
                    continue;
                };
                if !target_entry.is_link.unwrap_or(true) {
                    continue;
                }
                let target_id = target_entry.key.trim();
                if target_id.is_empty() {
                    report.diagnostics.push(
                        Diagnostic::error(
                            "empty_link_target_id",
                            format!(
                                "Link target {}#{} has an empty key",
                                reference.table, resolved_key
                            ),
                        )
                        .at_entry(&table.key, row_key, None),
                    );
                    continue;
                }
                let target = LinkElement {
                    element_type: definition.element_type.clone(),
                    id: target_id.to_string(),
                };
                if entries[index].source == target {
                    report.diagnostics.push(
                        Diagnostic::warning(
                            "self_link_omitted",
                            format!(
                                "Exact self-link {}:{} was omitted",
                                target.element_type, target.id
                            ),
                        )
                        .at_entry(&table.key, row_key, None),
                    );
                    continue;
                }
                if !entries[index].targets.contains(&target) {
                    entries[index].targets.push(target);
                }
            }
        }

        let has_discovery_errors = report.diagnostics[first_diagnostic..]
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error);
        report.artifacts.push(LinkManifestArtifact {
            table: table.key.clone(),
            relative_path: source.relative_path,
            manifest: Some(LinkManifest {
                version: LINK_MANIFEST_VERSION,
                entries,
            }),
            has_errors: linkable_has_errors || source.has_errors || has_discovery_errors,
        });
    }

    report
}

pub fn serialize_link_manifest(
    manifest: &LinkManifest,
) -> std::result::Result<Vec<u8>, serde_json::Error> {
    let mut bytes = serde_json::to_vec_pretty(manifest)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn build_linkable_registry(
    workspace: &Workspace,
    diagnostics: &mut Vec<Diagnostic>,
) -> BTreeMap<String, LinkableDefinition> {
    let mut registry = BTreeMap::<String, LinkableDefinition>::new();
    for metadata in &workspace.locs {
        let inferred;
        let config = if let Some(config) = &metadata.linkable {
            config
        } else if metadata.stylize {
            inferred = crate::workspace::LinkableMetadata {
                element_type: inferred_element_type(&metadata.key),
            };
            &inferred
        } else {
            continue;
        };
        let element_type = config.element_type.trim();
        if !valid_element_type(element_type) {
            diagnostics.push(
                Diagnostic::error(
                    "invalid_link_type",
                    format!(
                        "Linkable table {} has invalid type {:?}",
                        metadata.key, config.element_type
                    ),
                )
                .at_entry(&metadata.key, "", None),
            );
            continue;
        }
        let alias = metadata.key.to_lowercase();
        let definition = LinkableDefinition {
            element_type: element_type.to_string(),
        };
        if let Some(existing) = registry.get(&alias) {
            if existing.element_type != definition.element_type {
                diagnostics.push(
                    Diagnostic::error(
                        "conflicting_link_alias",
                        format!("Table alias {alias:?} has conflicting linkable definitions"),
                    )
                    .at_entry(&metadata.key, "", None),
                );
            }
            continue;
        }
        registry.insert(alias, definition);
    }
    registry
}

fn build_source_definitions<'a>(
    workspace: &'a Workspace,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<SourceDefinition<'a>> {
    let mut sources = Vec::new();
    for metadata in &workspace.locs {
        if metadata.link_source.is_none()
            && (metadata.is_translator || metadata.keyword.trim().is_empty())
        {
            continue;
        }
        let element_type = metadata
            .link_source
            .as_ref()
            .map(|config| config.element_type.trim().to_string())
            .unwrap_or_else(|| inferred_element_type(&metadata.key));
        let mut has_errors = false;
        if !valid_element_type(&element_type) {
            diagnostics.push(
                Diagnostic::error(
                    "invalid_link_source_type",
                    format!(
                        "Link source table {} has invalid type {:?}",
                        metadata.key, element_type
                    ),
                )
                .at_entry(&metadata.key, "", None),
            );
            has_errors = true;
        }
        if metadata.is_translator {
            diagnostics.push(
                Diagnostic::error(
                    "invalid_link_source_table",
                    "Only format tables can be configured as link sources",
                )
                .at_entry(&metadata.key, "", None),
            );
            has_errors = true;
        }
        let Some(relative_path) = derived_link_path(&metadata.output) else {
            diagnostics.push(
                Diagnostic::warning(
                    "link_source_without_output",
                    "Link source has no localization output; no .link.json companion will be generated",
                )
                .at_entry(&metadata.key, "", None),
            );
            continue;
        };
        if !safe_relative_path(&relative_path) {
            diagnostics.push(
                Diagnostic::error(
                    "unsafe_link_output_path",
                    format!("Derived link output path {relative_path:?} is unsafe"),
                )
                .at_entry(&metadata.key, "", None),
            );
            has_errors = true;
        }
        sources.push(SourceDefinition {
            metadata,
            element_type,
            relative_path,
            has_errors,
        });
    }
    sources
}

fn validate_output_collisions(
    workspace: &Workspace,
    sources: &mut [SourceDefinition<'_>],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut configured_paths = BTreeSet::new();
    for metadata in workspace.locs.iter().chain(workspace.refs.iter()) {
        configured_paths.insert(normalize_path(&metadata.path));
        if !metadata.output.is_empty() {
            configured_paths.insert(normalize_path(&metadata.output));
        }
    }
    let mut outputs = BTreeMap::<String, usize>::new();
    for index in 0..sources.len() {
        let path = normalize_path(&sources[index].relative_path);
        if configured_paths.contains(&path) {
            diagnostics.push(
                Diagnostic::error(
                    "link_output_collision",
                    format!(
                        "Derived link output {:?} collides with a configured workspace path",
                        sources[index].relative_path
                    ),
                )
                .at_entry(&sources[index].metadata.key, "", None),
            );
            sources[index].has_errors = true;
        }
        if let Some(previous) = outputs.insert(path, index) {
            diagnostics.push(
                Diagnostic::error(
                    "link_output_collision",
                    format!(
                        "Derived link output {:?} is shared by {} and {}",
                        sources[index].relative_path,
                        sources[previous].metadata.key,
                        sources[index].metadata.key
                    ),
                )
                .at_entry(&sources[index].metadata.key, "", None),
            );
            sources[index].has_errors = true;
            sources[previous].has_errors = true;
        }
    }
}

fn direct_csv_references(text: &str, token_cache: &mut TextTokenCache) -> Vec<CsvTokenRef> {
    let mut references = Vec::new();
    collect_direct_csv_references(text, token_cache, &mut references, 0);
    references
}

fn collect_direct_csv_references(
    text: &str,
    token_cache: &mut TextTokenCache,
    references: &mut Vec<CsvTokenRef>,
    depth: usize,
) {
    if depth > 32 {
        return;
    }
    for token in token_cache.analysis_for_text(text).tokens {
        match token {
            Token::CsvReference {
                table,
                key,
                raw,
                span,
            } => references.push(CsvTokenRef {
                table,
                key,
                raw,
                span,
            }),
            Token::FormatExpression { format, args, .. } => {
                collect_direct_csv_references(&format, token_cache, references, depth + 1);
                for arg in args {
                    collect_direct_csv_references(&arg, token_cache, references, depth + 1);
                }
            }
            _ => {}
        }
    }
}

fn derived_link_path(output: &str) -> Option<String> {
    if output.trim().is_empty() {
        return None;
    }
    let mut path = Path::new(output).to_path_buf();
    path.set_extension("link.json");
    Some(path.to_string_lossy().replace('\\', "/"))
}

fn inferred_element_type(key: &str) -> String {
    let mut value = key.trim().to_ascii_lowercase();
    for suffix in ["localize", "translator", "format"] {
        if let Some(stripped) = value.strip_suffix(suffix) {
            value = stripped.trim_end_matches(['_', '-']).to_string();
            break;
        }
    }
    if value.is_empty() {
        "entry".to_string()
    } else {
        value
    }
}

fn first_numeric_segment(key: &str) -> Option<String> {
    let start = key.find(|character: char| character.is_ascii_digit())?;
    let digits = key[start..]
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect::<String>();
    (!digits.is_empty()).then_some(digits)
}

fn safe_relative_path(path: &str) -> bool {
    let path = Path::new(path);
    !path.is_absolute()
        && path.components().all(|component| {
            !matches!(
                component,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

fn valid_element_type(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic())
        && chars.all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::DiagnosticReport;
    use crate::generation::generate_workspace_with_validation_report;
    use crate::workspace::{
        FileMetadata, LinkSourceMetadata, LinkableMetadata, StringEntry, StringTable,
    };
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn builds_normalized_manifest_from_nested_format_arguments() {
        let workspace = link_workspace();
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);

        assert!(
            report
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.severity != Severity::Error),
            "{:?}",
            report.diagnostics
        );
        let artifact = &report.artifacts[0];
        assert_eq!(artifact.relative_path, "final/ItemLocalize.link.json");
        assert_eq!(
            artifact.manifest.as_ref().unwrap(),
            &LinkManifest {
                version: 1,
                entries: vec![
                    LinkManifestEntry {
                        source: LinkElement {
                            element_type: "item".to_string(),
                            id: "1001".to_string(),
                        },
                        targets: vec![
                            LinkElement {
                                element_type: "item".to_string(),
                                id: "1002".to_string(),
                            },
                            LinkElement {
                                element_type: "buff".to_string(),
                                id: "201".to_string(),
                            },
                        ],
                    },
                    LinkManifestEntry {
                        source: LinkElement {
                            element_type: "item".to_string(),
                            id: "1002".to_string(),
                        },
                        targets: Vec::new(),
                    },
                ],
            }
        );
    }

    #[test]
    fn omits_exact_self_links_and_deduplicates_targets() {
        let mut workspace = link_workspace();
        workspace
            .tables
            .get_mut("itemlocalize")
            .unwrap()
            .entries
            .get_mut("Item1001_des")
            .unwrap()
            .format =
            Some("[:[item_format#describe]::[item#1001]::[buff#201]::[buff#201]:]".to_string());
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);
        let entry = &report.artifacts[0].manifest.as_ref().unwrap().entries[0];

        assert_eq!(
            entry.targets,
            vec![LinkElement {
                element_type: "buff".to_string(),
                id: "201".to_string(),
            }]
        );
        assert!(report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "self_link_omitted"));
    }

    #[test]
    fn serializes_pretty_json_with_trailing_newline() {
        let manifest = LinkManifest {
            version: 1,
            entries: Vec::new(),
        };

        let bytes = serialize_link_manifest(&manifest).unwrap();
        let text = String::from_utf8(bytes).unwrap();

        assert_eq!(text, "{\n  \"version\": 1,\n  \"entries\": []\n}\n");
    }

    #[test]
    fn generation_writes_link_companion_and_preserves_legacy_keyword_csv() {
        let root = tempfile::tempdir().unwrap();
        let mut workspace = link_workspace();
        workspace.root = root.path().to_path_buf();
        workspace
            .tables
            .get_mut("buff")
            .unwrap()
            .entries
            .get_mut("201")
            .unwrap()
            .id = "999".to_string();
        workspace
            .locs
            .iter_mut()
            .find(|metadata| metadata.key == "ItemLocalize")
            .unwrap()
            .keyword = "keyword/ItemLinkedKeyword.csv".to_string();
        let legacy_path = root.path().join("keyword/ItemLinkedKeyword.csv");
        fs::create_dir_all(legacy_path.parent().unwrap()).unwrap();
        fs::write(&legacy_path, b"legacy-data\n").unwrap();
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let result = generate_workspace_with_validation_report(
            &workspace,
            false,
            &mut token_cache,
            &DiagnosticReport::default(),
        )
        .unwrap();

        assert_eq!(
            result
                .generated_files
                .iter()
                .filter(|file| file.kind == "localization")
                .count(),
            1
        );
        assert_eq!(
            result
                .generated_files
                .iter()
                .filter(|file| file.kind == "link_manifest")
                .count(),
            1
        );
        assert_eq!(
            result
                .generated_files
                .iter()
                .filter(|file| file.kind == "link_csharp")
                .count(),
            1
        );
        let link_text =
            fs::read_to_string(root.path().join("final/ItemLocalize.link.json")).unwrap();
        assert!(link_text.contains("\"type\": \"buff\""));
        assert!(link_text.contains("\"id\": \"201\""));
        assert!(!link_text.contains("\"id\": \"999\""));
        let csharp_text = fs::read_to_string(root.path().join("final/LokateLinks.g.cs")).unwrap();
        assert!(csharp_text.contains("GetBuffTargets(LinkType sourceType, int sourceId)"));
        assert!(csharp_text.contains("private static readonly int[] BuffTargets"));
        assert!(csharp_text.contains("            201,"));
        assert!(!csharp_text.contains("            999,"));
        assert!(csharp_text.contains("private readonly struct LinkEntry"));
        assert!(!csharp_text.contains("TryGetSource"));
        assert_eq!(fs::read(&legacy_path).unwrap(), b"legacy-data\n");

        generate_workspace_with_validation_report(
            &workspace,
            false,
            &mut token_cache,
            &DiagnosticReport::default(),
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(root.path().join("final/ItemLocalize.link.json")).unwrap(),
            link_text
        );
        assert_eq!(
            fs::read_to_string(root.path().join("final/LokateLinks.g.cs")).unwrap(),
            csharp_text
        );
        assert!(fs::read_dir(root.path().join(".lokate/snapshots"))
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .ends_with("ItemLocalize.link.json")));
        assert!(fs::read_dir(root.path().join(".lokate/snapshots"))
            .unwrap()
            .filter_map(Result::ok)
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .ends_with("LokateLinks.g.cs")));
    }

    #[test]
    fn configured_sample_builds_all_normalized_link_manifests() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../example/6p08");
        let workspace = Workspace::load(root).unwrap();
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);
        let errors = report
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Error)
            .collect::<Vec<_>>();

        assert!(errors.is_empty(), "{errors:#?}");
        assert_eq!(
            report
                .artifacts
                .iter()
                .map(|artifact| artifact.relative_path.as_str())
                .collect::<Vec<_>>(),
            vec![
                "final/ItemLocalize.link.json",
                "final/SpellLocalize.link.json",
                "final/PerkCurseLocalize.link.json",
                "final/IntentLocalize.link.json",
                "final/KeywordLocalize.link.json",
            ]
        );
    }

    #[test]
    fn legacy_keyword_and_stylize_metadata_infer_link_configuration() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../example/6p08");
        let mut workspace = Workspace::load(root).unwrap();
        for metadata in &mut workspace.locs {
            metadata.linkable = None;
            metadata.link_source = None;
        }
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);
        let errors = report
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.severity == Severity::Error)
            .collect::<Vec<_>>();

        assert!(errors.is_empty(), "{errors:#?}");
        assert_eq!(report.artifacts.len(), 5);
        let item_manifest = report
            .artifacts
            .iter()
            .find(|artifact| artifact.relative_path == "final/ItemLocalize.link.json")
            .and_then(|artifact| artifact.manifest.as_ref())
            .unwrap();
        let item_1002 = item_manifest
            .entries
            .iter()
            .find(|entry| entry.source.id == "1002")
            .unwrap();
        assert!(!item_1002.targets.contains(&LinkElement {
            element_type: "keyword".to_string(),
            id: "106".to_string(),
        }));
        assert!(item_1002.targets.contains(&LinkElement {
            element_type: "item".to_string(),
            id: "1012".to_string(),
        }));
    }

    #[test]
    fn reports_unresolved_targets_and_output_collisions() {
        let mut workspace = link_workspace();
        let mut duplicate = workspace.locs[2].clone();
        duplicate.key = "OtherLocalize".to_string();
        workspace.locs.push(duplicate);
        workspace
            .tables
            .get_mut("itemlocalize")
            .unwrap()
            .entries
            .get_mut("Item1001_des")
            .unwrap()
            .format = Some("[buff#999]".to_string());
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);

        assert!(report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "link_output_collision"));

        workspace.locs.pop();
        let mut token_cache = TextTokenCache::from_workspace(&workspace);
        let report = build_link_manifest_report(&workspace, &mut token_cache);
        assert!(report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "unresolved_link_target"));
        assert!(report.artifacts[0].has_errors);
    }

    #[test]
    fn always_uses_target_key_even_when_id_is_populated() {
        let mut workspace = link_workspace();
        let buff = workspace.tables.get_mut("buff").unwrap();
        let mut entry = buff.entries.remove("201").unwrap();
        entry.key = "buff_201_name".to_string();
        entry.id = "999".to_string();
        buff.entries.insert(entry.key.clone(), entry);
        buff.order = vec!["buff_201_name".to_string()];
        workspace
            .tables
            .get_mut("itemlocalize")
            .unwrap()
            .entries
            .get_mut("Item1001_des")
            .unwrap()
            .format = Some("[buff#buff_201_name]".to_string());
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);

        assert!(!report.artifacts[0].has_errors, "{:#?}", report.diagnostics);
        assert_eq!(
            report.artifacts[0].manifest.as_ref().unwrap().entries[0].targets,
            vec![LinkElement {
                element_type: "buff".to_string(),
                id: "buff_201_name".to_string(),
            }]
        );
    }

    #[test]
    fn first_number_groups_variants_and_warns_only_for_unowned_links() {
        let mut workspace = link_workspace();
        let table = workspace.tables.get_mut("itemlocalize").unwrap();
        table.entries.insert(
            "Item1001-1_des".to_string(),
            format_entry("Item1001-1_des", "[buff#201]"),
        );
        table.entries.insert(
            "shared_des".to_string(),
            format_entry("shared_des", "[buff#201]"),
        );
        table.entries.insert(
            "ordinary_template".to_string(),
            format_entry("ordinary_template", "[item_format#describe]"),
        );
        table.order.extend([
            "Item1001-1_des".to_string(),
            "shared_des".to_string(),
            "ordinary_template".to_string(),
        ]);
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);
        let manifest = report.artifacts[0].manifest.as_ref().unwrap();

        assert_eq!(
            manifest
                .entries
                .iter()
                .filter(|entry| entry.source.id == "1001")
                .count(),
            1
        );
        let warnings = report
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "unowned_link_reference")
            .collect::<Vec<_>>();
        assert_eq!(warnings.len(), 1);
        assert_eq!(warnings[0].key.as_deref(), Some("shared_des"));
        assert_eq!(
            first_numeric_segment("perk_1002_des_1").as_deref(),
            Some("1002")
        );
        assert_eq!(
            first_numeric_segment("Item1001-1_des").as_deref(),
            Some("1001")
        );
        assert_eq!(first_numeric_segment("shared_des"), None);
    }

    #[test]
    fn opted_out_targets_are_absent_from_manifests_and_csharp() {
        let mut workspace = link_workspace();
        workspace
            .tables
            .get_mut("item")
            .unwrap()
            .entries
            .get_mut("1002")
            .unwrap()
            .is_link = Some(false);
        workspace
            .tables
            .get_mut("buff")
            .unwrap()
            .entries
            .get_mut("201")
            .unwrap()
            .is_link = Some(false);
        let mut token_cache = TextTokenCache::from_workspace(&workspace);

        let report = build_link_manifest_report(&workspace, &mut token_cache);
        let manifest = report.artifacts[0].manifest.as_ref().unwrap();
        let source = manifest
            .entries
            .iter()
            .find(|entry| entry.source.id == "1001")
            .unwrap();
        assert!(source.targets.is_empty());
        assert!(!report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "unresolved_link_target"));

        let csharp = crate::build_link_csharp_report(&workspace, &report);
        let generated = String::from_utf8(
            csharp
                .artifact
                .unwrap()
                .bytes
                .expect("valid filtered report should generate C#"),
        )
        .unwrap();
        assert!(!generated.contains("BuffTargets"));
        assert!(!generated.contains("201"));
    }

    fn link_workspace() -> Workspace {
        let locs = vec![
            metadata(
                "item",
                "translator/Item.csv",
                true,
                None,
                Some(linkable("item")),
                None,
            ),
            metadata(
                "buff",
                "translator/Buff.csv",
                true,
                None,
                Some(linkable("buff")),
                None,
            ),
            metadata(
                "ItemLocalize",
                "format/ItemFormat.csv",
                false,
                Some("final/ItemLocalize.csv"),
                None,
                Some(LinkSourceMetadata {
                    element_type: "item".to_string(),
                }),
            ),
        ];
        let mut tables = BTreeMap::new();
        tables.insert(
            "item".to_string(),
            translator_table("item", &["1001", "1002"]),
        );
        tables.insert("buff".to_string(), translator_table("buff", &["201"]));
        let mut format_entries = BTreeMap::new();
        format_entries.insert(
            "Item1001_name".to_string(),
            format_entry("Item1001_name", "[item_format#1001]"),
        );
        format_entries.insert(
            "Item1001_des".to_string(),
            format_entry(
                "Item1001_des",
                "[:[item_format#describe]::[item#1002]::[buff#201]:]",
            ),
        );
        format_entries.insert(
            "Item1002_name".to_string(),
            format_entry("Item1002_name", "[item_format#1002]"),
        );
        tables.insert(
            "itemlocalize".to_string(),
            StringTable {
                key: "itemlocalize".to_string(),
                path: Some("format/ItemFormat.csv".to_string()),
                output: Some("final/ItemLocalize.csv".to_string()),
                keyword: None,
                is_translator: false,
                is_resource: false,
                stylize: false,
                style: None,
                has_dynamic_column: false,
                has_is_link_column: false,
                languages: Vec::new(),
                entries: format_entries,
                order: vec![
                    "Item1001_name".to_string(),
                    "Item1001_des".to_string(),
                    "Item1002_name".to_string(),
                ],
            },
        );
        Workspace {
            root: PathBuf::from("."),
            languages: vec!["English(en)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            gabkit: None,
            locs,
            refs: Vec::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }

    fn metadata(
        key: &str,
        path: &str,
        is_translator: bool,
        output: Option<&str>,
        linkable: Option<LinkableMetadata>,
        link_source: Option<LinkSourceMetadata>,
    ) -> FileMetadata {
        FileMetadata {
            key: key.to_string(),
            path: path.to_string(),
            output: output.unwrap_or_default().to_string(),
            keyword: String::new(),
            stylize: false,
            style: String::new(),
            is_translator,
            linkable,
            link_source,
        }
    }

    fn linkable(element_type: &str) -> LinkableMetadata {
        LinkableMetadata {
            element_type: element_type.to_string(),
        }
    }

    fn translator_table(key: &str, keys: &[&str]) -> StringTable {
        let entries = keys
            .iter()
            .map(|entry_key| {
                (
                    (*entry_key).to_string(),
                    StringEntry {
                        key: (*entry_key).to_string(),
                        id: String::new(),
                        is_dynamic: false,
                        is_link: None,
                        values: BTreeMap::new(),
                        format: None,
                    },
                )
            })
            .collect();
        StringTable {
            key: key.to_string(),
            path: None,
            output: None,
            keyword: None,
            is_translator: true,
            is_resource: false,
            stylize: false,
            style: None,
            has_dynamic_column: false,
            has_is_link_column: false,
            languages: Vec::new(),
            entries,
            order: keys.iter().map(|key| (*key).to_string()).collect(),
        }
    }

    fn format_entry(key: &str, format: &str) -> StringEntry {
        StringEntry {
            key: key.to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: BTreeMap::new(),
            format: Some(format.to_string()),
        }
    }
}
