use crate::diagnostics::Diagnostic;
use crate::link_manifest::LinkManifestReport;
use crate::workspace::Workspace;
use std::collections::{BTreeMap, BTreeSet};

pub const LINK_CSHARP_RELATIVE_PATH: &str = "final/LokateLinks.g.cs";

#[derive(Debug, Clone)]
pub struct LinkCSharpArtifact {
    pub relative_path: String,
    pub bytes: Option<Vec<u8>>,
    pub has_errors: bool,
}

#[derive(Debug, Clone, Default)]
pub struct LinkCSharpReport {
    pub artifact: Option<LinkCSharpArtifact>,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn build_link_csharp_report(
    workspace: &Workspace,
    link_report: &LinkManifestReport,
) -> LinkCSharpReport {
    if link_report.artifacts.is_empty() {
        return LinkCSharpReport::default();
    }

    let mut report = LinkCSharpReport::default();
    let mut has_errors = link_report
        .artifacts
        .iter()
        .any(|artifact| artifact.has_errors || artifact.manifest.is_none());

    if configured_workspace_paths(workspace).contains(&normalize_path(LINK_CSHARP_RELATIVE_PATH)) {
        report.diagnostics.push(
            Diagnostic::error(
                "link_csharp_output_collision",
                format!(
                    "Generated C# link output {LINK_CSHARP_RELATIVE_PATH:?} collides with a configured workspace path"
                ),
            )
            .at_file(LINK_CSHARP_RELATIVE_PATH),
        );
        has_errors = true;
    }

    let mut type_names = BTreeSet::<String>::new();
    let mut sources = BTreeMap::<(String, i32), BTreeMap<String, Vec<String>>>::new();
    let mut source_original_ids = BTreeMap::<(String, i32), String>::new();

    for artifact in &link_report.artifacts {
        let Some(manifest) = &artifact.manifest else {
            continue;
        };
        for entry in &manifest.entries {
            let source_id = match entry.source.id.parse::<i32>() {
                Ok(id) => id,
                Err(_) => {
                    report.diagnostics.push(
                        Diagnostic::warning(
                            "link_csharp_source_skipped",
                            format!(
                                "C# link source {}:{} was skipped because its ID is not a valid 32-bit integer",
                                entry.source.element_type, entry.source.id
                            ),
                        )
                        .at_entry(&artifact.table, &entry.source.id, None),
                    );
                    continue;
                }
            };
            type_names.insert(entry.source.element_type.clone());
            for target in &entry.targets {
                type_names.insert(target.element_type.clone());
            }
            let source_key = (entry.source.element_type.clone(), source_id);
            if let Some(existing) = source_original_ids.get(&source_key) {
                if existing != &entry.source.id {
                    report.diagnostics.push(
                        Diagnostic::error(
                            "link_csharp_source_id_collision",
                            format!(
                                "C# integer source {}:{} collides with source ID {:?}",
                                entry.source.element_type, source_id, existing
                            ),
                        )
                        .at_entry(&artifact.table, &entry.source.id, None),
                    );
                    has_errors = true;
                    continue;
                }
            } else {
                source_original_ids.insert(source_key.clone(), entry.source.id.clone());
            }

            let targets_by_type = sources.entry(source_key).or_default();
            for target in &entry.targets {
                let generated_targets = targets_by_type
                    .entry(target.element_type.clone())
                    .or_default();
                if !generated_targets.contains(&target.id) {
                    generated_targets.push(target.id.clone());
                }
            }
        }
    }

    let mut enum_members = BTreeMap::<String, String>::new();
    let mut member_types = BTreeMap::<String, String>::new();
    for element_type in type_names {
        let member = csharp_enum_member(&element_type);
        if let Some(existing_type) = member_types.get(&member) {
            if existing_type != &element_type {
                report.diagnostics.push(
                    Diagnostic::error(
                        "link_csharp_type_collision",
                        format!(
                            "Link types {existing_type:?} and {element_type:?} both generate C# enum member {member:?}"
                        ),
                    )
                    .at_file(LINK_CSHARP_RELATIVE_PATH),
                );
                has_errors = true;
                continue;
            }
        } else {
            member_types.insert(member.clone(), element_type.clone());
        }
        enum_members.insert(element_type, member);
    }

    let bytes = if has_errors {
        None
    } else {
        Some(serialize_link_csharp(&enum_members, &sources))
    };
    report.artifact = Some(LinkCSharpArtifact {
        relative_path: LINK_CSHARP_RELATIVE_PATH.to_string(),
        bytes,
        has_errors,
    });
    report
}

fn serialize_link_csharp(
    enum_members: &BTreeMap<String, String>,
    sources: &BTreeMap<(String, i32), BTreeMap<String, Vec<String>>>,
) -> Vec<u8> {
    let mut output = String::new();
    output.push_str("// <auto-generated />\n");
    output.push_str("using System;\n\n");
    output.push_str("namespace Lokate.Generated\n");
    output.push_str("{\n");
    output.push_str("    public enum LinkType\n");
    output.push_str("    {\n");
    for member in enum_members.values() {
        output.push_str("        ");
        output.push_str(member);
        output.push_str(",\n");
    }
    output.push_str("    }\n\n");
    output.push_str("    public static class LokateLinks\n");
    output.push_str("    {\n");

    output.push_str("        private readonly struct LinkEntry\n");
    output.push_str("        {\n");
    for member in enum_members.values() {
        output.push_str("            internal Range ");
        output.push_str(member);
        output.push_str("Targets { get; }\n");
    }
    if !enum_members.is_empty() {
        output.push_str("\n");
        output.push_str("            internal LinkEntry(\n");
        for (index, member) in enum_members.values().enumerate() {
            output.push_str("                Range ");
            output.push_str(&csharp_target_parameter(member));
            if index + 1 == enum_members.len() {
                output.push_str(")\n");
            } else {
                output.push_str(",\n");
            }
        }
        output.push_str("            {\n");
        for member in enum_members.values() {
            output.push_str("                ");
            output.push_str(member);
            output.push_str("Targets = ");
            output.push_str(&csharp_target_parameter(member));
            output.push_str(";\n");
        }
        output.push_str("            }\n");
    }
    output.push_str("        }\n\n");

    let mut sources_by_type = BTreeMap::<String, Vec<i32>>::new();
    for ((element_type, source_id), _) in sources {
        sources_by_type
            .entry(element_type.clone())
            .or_default()
            .push(*source_id);
    }

    let mut target_ranges = BTreeMap::<(String, i32, String), (usize, usize)>::new();
    let mut integer_target_types = BTreeSet::<String>::new();
    for (target_type, member) in enum_members {
        let mut target_values = Vec::<String>::new();
        for ((source_type, source_id), targets_by_type) in sources {
            let start = target_values.len();
            if let Some(targets) = targets_by_type.get(target_type) {
                target_values.extend(targets.iter().cloned());
            }
            let end = target_values.len();
            target_ranges.insert(
                (source_type.clone(), *source_id, target_type.clone()),
                (start, end),
            );
        }
        let integer_targets = target_values
            .iter()
            .all(|target| target.parse::<i32>().is_ok());
        if integer_targets {
            integer_target_types.insert(target_type.clone());
        }
        output.push_str("        private static readonly ");
        output.push_str(if integer_targets {
            "int[] "
        } else {
            "string[] "
        });
        output.push_str(member);
        output.push_str("Targets =\n");
        output.push_str("        {\n");
        for target in target_values {
            output.push_str("            ");
            if integer_targets {
                output.push_str(&target.parse::<i32>().unwrap().to_string());
            } else {
                push_csharp_string_literal(&mut output, &target);
            }
            output.push_str(",\n");
        }
        output.push_str("        };\n\n");
    }

    output.push_str("        private static readonly LinkEntry[] Sources =\n");
    output.push_str("        {\n");
    for (source_type, source_id) in sources.keys() {
        output.push_str("            new LinkEntry(\n");
        for (index, target_type) in enum_members.keys().enumerate() {
            let (start, end) =
                target_ranges[&(source_type.clone(), *source_id, target_type.clone())];
            output.push_str("                ");
            output.push_str(&start.to_string());
            output.push_str("..");
            output.push_str(&end.to_string());
            if index + 1 == enum_members.len() {
                output.push_str("),\n");
            } else {
                output.push_str(",\n");
            }
        }
    }
    output.push_str("        };\n\n");

    let mut source_indices = BTreeMap::<(String, i32), usize>::new();
    for (index, source) in sources.keys().enumerate() {
        source_indices.insert(source.clone(), index);
    }

    for (target_type, member) in enum_members {
        let target_value_type = if integer_target_types.contains(target_type) {
            "int"
        } else {
            "string"
        };
        output.push_str("        public static ReadOnlySpan<");
        output.push_str(target_value_type);
        output.push_str("> Get");
        output.push_str(member);
        output.push_str("Targets(LinkType sourceType, int sourceId)\n");
        output.push_str("        {\n");
        output.push_str("            int sourceIndex = GetSourceIndex(sourceType, sourceId);\n");
        output.push_str("            if (sourceIndex < 0)\n");
        output.push_str("            {\n");
        output.push_str("                return ReadOnlySpan<");
        output.push_str(target_value_type);
        output.push_str(">.Empty;\n");
        output.push_str("            }\n\n");
        output.push_str("            return ");
        output.push_str(member);
        output.push_str("Targets.AsSpan()[Sources[sourceIndex].");
        output.push_str(member);
        output.push_str("Targets];\n");
        output.push_str("        }\n\n");
    }

    output
        .push_str("        private static int GetSourceIndex(LinkType sourceType, int sourceId)\n");
    output.push_str("        {\n");
    output.push_str("            switch (sourceType)\n");
    output.push_str("            {\n");
    for element_type in sources_by_type.keys() {
        let member = &enum_members[element_type];
        output.push_str("                case LinkType.");
        output.push_str(member);
        output.push_str(":\n");
        output.push_str("                    return Get");
        output.push_str(member);
        output.push_str("SourceIndex(sourceId);\n");
    }
    output.push_str("                default:\n");
    output.push_str("                    return -1;\n");
    output.push_str("            }\n");
    output.push_str("        }\n");

    for (element_type, source_ids) in &sources_by_type {
        let member = &enum_members[element_type];
        output.push_str("\n");
        output.push_str("        private static int Get");
        output.push_str(member);
        output.push_str("SourceIndex(int sourceId)\n");
        output.push_str("        {\n");
        output.push_str("            switch (sourceId)\n");
        output.push_str("            {\n");
        for source_id in source_ids {
            let source_key = (element_type.clone(), *source_id);
            output.push_str("                case ");
            output.push_str(&source_id.to_string());
            output.push_str(":\n");
            output.push_str("                    return ");
            output.push_str(&source_indices[&source_key].to_string());
            output.push_str(";\n");
        }
        output.push_str("                default:\n");
        output.push_str("                    return -1;\n");
        output.push_str("            }\n");
        output.push_str("        }\n");
    }

    output.push_str("    }\n");
    output.push_str("}\n");
    output.into_bytes()
}

fn csharp_target_parameter(member: &str) -> String {
    let mut characters = member.chars();
    let Some(first) = characters.next() else {
        return "targets".to_string();
    };
    format!(
        "{}{}Targets",
        first.to_ascii_lowercase(),
        characters.as_str()
    )
}

fn csharp_enum_member(element_type: &str) -> String {
    let mut output = String::new();
    for word in element_type.split(|character: char| !character.is_ascii_alphanumeric()) {
        if word.is_empty() {
            continue;
        }
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            output.push(first.to_ascii_uppercase());
            output.extend(characters);
        }
    }
    output
}

fn push_csharp_string_literal(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                output.push_str(&format!("\\u{:04X}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

fn configured_workspace_paths(workspace: &Workspace) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    for metadata in workspace.locs.iter().chain(workspace.refs.iter()) {
        paths.insert(normalize_path(&metadata.path));
        if !metadata.output.trim().is_empty() {
            paths.insert(normalize_path(&metadata.output));
        }
        if !metadata.keyword.trim().is_empty() {
            paths.insert(normalize_path(&metadata.keyword));
        }
    }
    paths
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::link_manifest::{
        build_link_manifest_report, LinkElement, LinkManifest, LinkManifestArtifact,
        LinkManifestEntry, LINK_MANIFEST_VERSION,
    };
    use crate::token_cache::TextTokenCache;
    use crate::workspace::Workspace;
    use std::path::PathBuf;

    #[test]
    fn generates_internal_link_entries_and_direct_typed_target_apis() {
        let workspace = empty_workspace();
        let link_report = LinkManifestReport {
            artifacts: vec![
                artifact(
                    "item",
                    vec![
                        entry("item", "1001", &[("item", "1002"), ("buff", "201")]),
                        entry("item", "1002", &[]),
                    ],
                ),
                artifact(
                    "keyword",
                    vec![entry("keyword", "106", &[("item", "1001")])],
                ),
            ],
            diagnostics: Vec::new(),
        };

        let report = build_link_csharp_report(&workspace, &link_report);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let artifact = report.artifact.unwrap();
        assert_eq!(artifact.relative_path, "final/LokateLinks.g.cs");
        assert!(!artifact.has_errors);
        let text = String::from_utf8(artifact.bytes.unwrap()).unwrap();

        assert!(text.contains("public enum LinkType"));
        assert!(text.contains("Buff,"));
        assert!(text.contains("Item,"));
        assert!(text.contains("Keyword,"));
        assert!(text.contains("private readonly struct LinkEntry"));
        assert!(text.contains("private static readonly LinkEntry[] Sources"));
        assert!(text.contains("internal Range KeywordTargets"));
        assert!(text.contains("private static readonly int[] BuffTargets"));
        assert!(text.contains("private static readonly int[] ItemTargets"));
        assert!(text.contains("private static readonly int[] KeywordTargets"));
        assert!(text.contains("            1002,"));
        assert!(text.contains("            201,"));
        assert!(text.contains(
            "public static ReadOnlySpan<int> GetKeywordTargets(LinkType sourceType, int sourceId)"
        ));
        assert!(text.contains("KeywordTargets.AsSpan()[Sources[sourceIndex].KeywordTargets]"));
        assert!(text.contains("case LinkType.Keyword:"));
        assert!(!text.contains("public static ReadOnlySpan<int> GetSources"));
        assert!(!text.contains("TryGetSource"));
        assert!(!text.contains("TargetOffset"));
        assert!(!text.contains("Dictionary"));
    }

    #[test]
    fn merges_duplicate_sources_and_deduplicates_typed_targets() {
        let workspace = empty_workspace();
        let link_report = LinkManifestReport {
            artifacts: vec![
                artifact("item-a", vec![entry("item", "1001", &[("buff", "201")])]),
                artifact(
                    "item-b",
                    vec![entry(
                        "item",
                        "1001",
                        &[("buff", "201"), ("keyword", "106")],
                    )],
                ),
            ],
            diagnostics: Vec::new(),
        };

        let report = build_link_csharp_report(&workspace, &link_report);
        let text = String::from_utf8(report.artifact.unwrap().bytes.unwrap()).unwrap();

        assert_eq!(text.matches("            201,\n").count(), 1);
        assert_eq!(text.matches("            106,\n").count(), 1);
        assert!(text.contains("private static readonly int[] BuffTargets"));
        assert!(text.contains("private static readonly int[] KeywordTargets"));
    }

    #[test]
    fn rejects_csharp_enum_name_collisions() {
        let workspace = empty_workspace();
        let link_report = LinkManifestReport {
            artifacts: vec![
                artifact(
                    "item",
                    vec![entry("perk-curse", "1001", &[("buff", "201")])],
                ),
                artifact(
                    "other",
                    vec![entry("perk_curse", "1002", &[("buff", "not-int")])],
                ),
            ],
            diagnostics: Vec::new(),
        };

        let report = build_link_csharp_report(&workspace, &link_report);

        assert!(report.artifact.as_ref().unwrap().has_errors);
        assert!(report.artifact.as_ref().unwrap().bytes.is_none());
        assert!(report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "link_csharp_type_collision"));
    }

    #[test]
    fn skips_non_integer_sources_without_blocking_valid_csharp_data() {
        let workspace = empty_workspace();
        let link_report = LinkManifestReport {
            artifacts: vec![artifact(
                "item",
                vec![
                    entry("item", "1001", &[("buff", "201")]),
                    entry("item", "not-an-int", &[("buff", "999")]),
                ],
            )],
            diagnostics: Vec::new(),
        };

        let report = build_link_csharp_report(&workspace, &link_report);

        let artifact = report.artifact.unwrap();
        assert!(!artifact.has_errors);
        let text = String::from_utf8(artifact.bytes.unwrap()).unwrap();
        assert!(text.contains("case 1001:"));
        assert!(text.contains("            201,"));
        assert!(!text.contains("            999,"));
        assert!(report.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == "link_csharp_source_skipped"
                && diagnostic.severity == crate::diagnostics::Severity::Warning
        }));
        assert!(!report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == crate::diagnostics::Severity::Error));
    }

    #[test]
    fn preserves_and_escapes_typed_target_ids() {
        let workspace = empty_workspace();
        let link_report = LinkManifestReport {
            artifacts: vec![artifact(
                "item",
                vec![entry(
                    "item",
                    "1001",
                    &[("spell", "vaccum_name"), ("keyword", "quoted\"key")],
                )],
            )],
            diagnostics: Vec::new(),
        };

        let report = build_link_csharp_report(&workspace, &link_report);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let text = String::from_utf8(report.artifact.unwrap().bytes.unwrap()).unwrap();
        assert!(text.contains("\"vaccum_name\""));
        assert!(text.contains("\"quoted\\\"key\""));
    }

    #[test]
    fn infers_target_value_types_per_project_link_type() {
        let workspace = empty_workspace();
        let link_report = LinkManifestReport {
            artifacts: vec![artifact(
                "item",
                vec![
                    entry(
                        "item",
                        "1001",
                        &[
                            ("numeric", "001"),
                            ("numeric", "-2"),
                            ("mixed", "12"),
                            ("mixed", "custom"),
                            ("wide", "2147483648"),
                        ],
                    ),
                    entry("empty", "2000", &[]),
                ],
            )],
            diagnostics: Vec::new(),
        };

        let report = build_link_csharp_report(&workspace, &link_report);
        assert!(report.diagnostics.is_empty(), "{:?}", report.diagnostics);
        let text = String::from_utf8(report.artifact.unwrap().bytes.unwrap()).unwrap();

        assert!(text.contains("private static readonly int[] NumericTargets"));
        assert!(text.contains("public static ReadOnlySpan<int> GetNumericTargets"));
        assert!(text.contains("            1,"));
        assert!(text.contains("            -2,"));

        assert!(text.contains("private static readonly string[] MixedTargets"));
        assert!(text.contains("public static ReadOnlySpan<string> GetMixedTargets"));
        assert!(text.contains("\"12\""));
        assert!(text.contains("\"custom\""));

        assert!(text.contains("private static readonly string[] WideTargets"));
        assert!(text.contains("public static ReadOnlySpan<string> GetWideTargets"));
        assert!(text.contains("\"2147483648\""));

        assert!(
            text.contains("private static readonly int[] EmptyTargets =\n        {\n        };")
        );
        assert!(text.contains(concat!(
            "public static ReadOnlySpan<int> GetEmptyTargets(LinkType sourceType, int sourceId)\n",
            "        {\n",
            "            int sourceIndex = GetSourceIndex(sourceType, sourceId);\n",
            "            if (sourceIndex < 0)\n",
            "            {\n",
            "                return ReadOnlySpan<int>.Empty;"
        )));
    }

    #[test]
    fn configured_sample_generates_aggregate_csharp_data() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../example/6p08");
        let workspace = Workspace::load(root).unwrap();
        let mut token_cache = TextTokenCache::from_workspace(&workspace);
        let link_report = build_link_manifest_report(&workspace, &mut token_cache);

        let report = build_link_csharp_report(&workspace, &link_report);

        assert!(report.diagnostics.is_empty(), "{:#?}", report.diagnostics);
        let artifact = report.artifact.unwrap();
        assert!(!artifact.has_errors);
        let text = String::from_utf8(artifact.bytes.unwrap()).unwrap();
        assert!(text.contains("public enum LinkType"));
        assert!(text.contains("Item,"));
        assert!(text.contains("Keyword,"));
        assert!(text.contains("PerkCurse,"));
        assert!(text.contains(
            "public static ReadOnlySpan<int> GetKeywordTargets(LinkType sourceType, int sourceId)"
        ));
        assert!(!text.contains("            106,"));
        assert!(text.contains("private readonly struct LinkEntry"));
        assert!(text.contains("KeywordTargets.AsSpan()[Sources[sourceIndex].KeywordTargets]"));
    }

    fn artifact(table: &str, entries: Vec<LinkManifestEntry>) -> LinkManifestArtifact {
        LinkManifestArtifact {
            table: table.to_string(),
            relative_path: format!("final/{table}.json"),
            manifest: Some(LinkManifest {
                version: LINK_MANIFEST_VERSION,
                entries,
            }),
            has_errors: false,
        }
    }

    fn entry(source_type: &str, source_id: &str, targets: &[(&str, &str)]) -> LinkManifestEntry {
        LinkManifestEntry {
            source: LinkElement {
                element_type: source_type.to_string(),
                id: source_id.to_string(),
            },
            targets: targets
                .iter()
                .map(|(element_type, id)| LinkElement {
                    element_type: (*element_type).to_string(),
                    id: (*id).to_string(),
                })
                .collect(),
        }
    }

    fn empty_workspace() -> Workspace {
        Workspace {
            root: PathBuf::from("."),
            languages: Vec::new(),
            source_language: String::new(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            gabkit: None,
            locs: Vec::new(),
            refs: Vec::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::new(),
            aliases: BTreeMap::new(),
            load_report: Default::default(),
        }
    }
}
