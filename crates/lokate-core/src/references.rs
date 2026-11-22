use crate::generation::resolve_reference_key_with_tokens;
use crate::parser::{parse_text, Token};
use crate::token_cache::{TextTokenCache, TokenAnalysis, TokenLocation};
use crate::workspace::Workspace;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntryId {
    pub table: String,
    pub key: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReferenceTarget {
    Csv { table: String, key: String },
    Json { file: String, path: Vec<String> },
    Style { style: String },
    Format { format: String },
    Placeholder { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceEdge {
    pub from: EntryId,
    pub to: ReferenceTarget,
    pub kind: String,
    pub raw_text: String,
    pub span: (usize, usize),
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnusedKey {
    pub table: String,
    pub key: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReferenceReport {
    pub edges: Vec<ReferenceEdge>,
    pub broken: Vec<ReferenceEdge>,
    pub unused: Vec<UnusedKey>,
    pub cycles: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyReferenceReport {
    pub key: String,
    pub incoming: Vec<ReferenceEdge>,
    pub outgoing: Vec<ReferenceEdge>,
    pub transitive_incoming: Vec<ReferenceEdge>,
    pub transitive_outgoing: Vec<ReferenceEdge>,
    pub broken: Vec<ReferenceEdge>,
}

pub fn build_reference_report(workspace: &Workspace) -> ReferenceReport {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    build_reference_report_with_tokens(workspace, &mut token_cache)
}

pub fn build_reference_report_with_tokens(
    workspace: &Workspace,
    token_cache: &mut TextTokenCache,
) -> ReferenceReport {
    let mut report = ReferenceReport::default();
    let mut incoming_csv = BTreeSet::new();

    for table in workspace.tables.values() {
        for entry in table.entries.values() {
            for (language, value) in &entry.values {
                let analysis = token_cache.analysis_for_location_or_text(
                    &TokenLocation::language(&table.key, &entry.key, language),
                    value,
                );
                for edge in analyze_value_references_from_analysis_with_tokens(
                    workspace,
                    &table.key,
                    &entry.key,
                    language,
                    &analysis,
                    token_cache,
                ) {
                    if matches!(edge.to, ReferenceTarget::Csv { .. }) && edge.status == "ok" {
                        if let ReferenceTarget::Csv { table, key } = &edge.to {
                            incoming_csv.insert(format!("{table}#{key}"));
                        }
                    }
                    if edge.status != "ok" {
                        report.broken.push(edge.clone());
                    }
                    report.edges.push(edge);
                }
            }
            if let Some(format) = &entry.format {
                let analysis = token_cache.analysis_for_location_or_text(
                    &TokenLocation::format(&table.key, &entry.key),
                    format,
                );
                for edge in analyze_value_references_from_analysis_with_tokens(
                    workspace,
                    &table.key,
                    &entry.key,
                    "",
                    &analysis,
                    token_cache,
                ) {
                    if edge.status != "ok" {
                        report.broken.push(edge.clone());
                    }
                    report.edges.push(edge);
                }
            }
        }
    }

    for table in workspace.tables.values() {
        for key in &table.order {
            let id = format!("{}#{}", table.key, key);
            if !incoming_csv.contains(&id) {
                report.unused.push(UnusedKey {
                    table: table.key.clone(),
                    key: key.clone(),
                });
            }
        }
    }

    report.cycles = detect_cycles(&report.edges);
    report
}

pub fn key_reference_report(workspace: &Workspace, table: &str, key: &str) -> KeyReferenceReport {
    let mut token_cache = TextTokenCache::from_workspace(workspace);
    key_reference_report_with_tokens(workspace, table, key, &mut token_cache)
}

pub fn key_reference_report_with_tokens(
    workspace: &Workspace,
    table: &str,
    key: &str,
    token_cache: &mut TextTokenCache,
) -> KeyReferenceReport {
    let report = build_reference_report_with_tokens(workspace, token_cache);
    key_reference_report_from_report(&report, table, key)
}

pub fn key_reference_report_from_report(
    report: &ReferenceReport,
    table: &str,
    key: &str,
) -> KeyReferenceReport {
    let key_id = format!("{}#{}", table.to_lowercase(), key);
    let outgoing = report
        .edges
        .iter()
        .filter(|edge| format!("{}#{}", edge.from.table, edge.from.key) == key_id)
        .cloned()
        .collect::<Vec<_>>();
    let incoming = report
        .edges
        .iter()
        .filter(|edge| edge_target_id(edge).as_deref() == Some(&key_id))
        .cloned()
        .collect::<Vec<_>>();
    let transitive_outgoing = transitive_edges(&report.edges, &key_id, Direction::Outgoing);
    let transitive_incoming = transitive_edges(&report.edges, &key_id, Direction::Incoming);
    let broken = outgoing
        .iter()
        .chain(incoming.iter())
        .filter(|edge| edge.status != "ok")
        .cloned()
        .collect();
    KeyReferenceReport {
        key: key_id,
        incoming,
        outgoing,
        transitive_incoming,
        transitive_outgoing,
        broken,
    }
}

pub fn analyze_value_references(
    workspace: &Workspace,
    table: &str,
    key: &str,
    language: &str,
    value: &str,
) -> Vec<ReferenceEdge> {
    let analysis = TokenAnalysis {
        tokens: parse_text(value),
        ..TokenAnalysis::default()
    };
    analyze_value_references_from_analysis(workspace, table, key, language, &analysis)
}

pub fn analyze_value_references_from_analysis(
    workspace: &Workspace,
    table: &str,
    key: &str,
    language: &str,
    analysis: &TokenAnalysis,
) -> Vec<ReferenceEdge> {
    let mut token_cache = TextTokenCache::new();
    analyze_value_references_from_analysis_with_tokens(
        workspace,
        table,
        key,
        language,
        analysis,
        &mut token_cache,
    )
}

pub fn analyze_value_references_from_analysis_with_tokens(
    workspace: &Workspace,
    table: &str,
    key: &str,
    language: &str,
    analysis: &TokenAnalysis,
    token_cache: &mut TextTokenCache,
) -> Vec<ReferenceEdge> {
    let from = EntryId {
        table: table.to_string(),
        key: key.to_string(),
        language: language.to_string(),
    };
    let mut edges = Vec::new();
    for token in &analysis.tokens {
        match token {
            Token::CsvReference {
                table: target_table,
                key: target_key,
                raw,
                span,
            } => {
                if contains_nested_syntax(target_key) {
                    let nested_analysis = token_cache.analysis_for_text(target_key);
                    edges.extend(analyze_value_references_from_analysis_with_tokens(
                        workspace,
                        table,
                        key,
                        language,
                        &nested_analysis,
                        token_cache,
                    ));
                }
                let resolved_key = resolve_reference_key_with_tokens(
                    workspace,
                    token_cache,
                    table,
                    target_key,
                    language,
                );
                let status = match workspace.table(target_table) {
                    None => "missing_table",
                    Some(table) if !table.entries.contains_key(resolved_key.as_str()) => {
                        "missing_key"
                    }
                    Some(_) => "ok",
                };
                edges.push(ReferenceEdge {
                    from: from.clone(),
                    to: ReferenceTarget::Csv {
                        table: target_table.clone(),
                        key: resolved_key,
                    },
                    kind: "csv".to_string(),
                    raw_text: raw.clone(),
                    span: *span,
                    status: status.to_string(),
                });
            }
            Token::JsonReference {
                file,
                path,
                raw,
                span,
                ..
            } => {
                let status = match workspace.json_sources.get(file.as_str()) {
                    None => "missing_json_file",
                    Some(value) if json_path(value, &path).is_none() => "missing_json_path",
                    Some(_) => "ok",
                };
                edges.push(ReferenceEdge {
                    from: from.clone(),
                    to: ReferenceTarget::Json {
                        file: file.clone(),
                        path: path.clone(),
                    },
                    kind: "json".to_string(),
                    raw_text: raw.clone(),
                    span: *span,
                    status: status.to_string(),
                });
            }
            Token::StyleOpen { .. } => {}
            Token::FormatExpression {
                format,
                args,
                raw,
                span,
            } => {
                edges.push(ReferenceEdge {
                    from: from.clone(),
                    to: ReferenceTarget::Format {
                        format: format.clone(),
                    },
                    kind: "format".to_string(),
                    raw_text: raw.clone(),
                    span: *span,
                    status: "ok".to_string(),
                });
                // The template and its arguments hold references of their own, and a broken one
                // there breaks the text just the same.
                for part in std::iter::once(format).chain(args.iter()) {
                    if !contains_nested_syntax(part) {
                        continue;
                    }
                    let nested_analysis = token_cache.analysis_for_text(part);
                    let nested = analyze_value_references_from_analysis_with_tokens(
                        workspace,
                        table,
                        key,
                        language,
                        &nested_analysis,
                        token_cache,
                    );
                    edges.extend(
                        nested
                            .into_iter()
                            .filter(|edge| matches!(edge.kind.as_str(), "csv" | "json"))
                            .map(|mut edge| {
                                // The nested text has its own offsets; point at the expression.
                                edge.span = *span;
                                edge
                            }),
                    );
                }
            }
            Token::Placeholder { name, raw, span } => {
                edges.push(ReferenceEdge {
                    from: from.clone(),
                    to: ReferenceTarget::Placeholder { name: name.clone() },
                    kind: "placeholder".to_string(),
                    raw_text: raw.clone(),
                    span: *span,
                    status: "ok".to_string(),
                });
            }
            Token::Malformed { raw, span, .. } => edges.push(ReferenceEdge {
                from: from.clone(),
                to: ReferenceTarget::Format {
                    format: raw.clone(),
                },
                kind: "malformed".to_string(),
                raw_text: raw.clone(),
                span: *span,
                status: "malformed".to_string(),
            }),
            _ => {}
        }
    }
    edges
}

fn contains_nested_syntax(value: &str) -> bool {
    value.contains('[') || value.contains('{') || value.contains('<')
}

pub fn json_path<'a>(value: &'a Value, path: &[String]) -> Option<&'a Value> {
    let mut current = value;
    for segment in path {
        if let Ok(index) = segment.parse::<usize>() {
            current = current.get(index)?;
        } else {
            current = current.get(segment)?;
        }
    }
    Some(current)
}

fn edge_target_id(edge: &ReferenceEdge) -> Option<String> {
    match &edge.to {
        ReferenceTarget::Csv { table, key } => Some(format!("{table}#{key}")),
        _ => None,
    }
}

#[derive(Copy, Clone)]
enum Direction {
    Incoming,
    Outgoing,
}

fn transitive_edges(
    edges: &[ReferenceEdge],
    start: &str,
    direction: Direction,
) -> Vec<ReferenceEdge> {
    let mut result = Vec::new();
    let mut seen_nodes = BTreeSet::new();
    let mut seen_edges = BTreeSet::new();
    let mut queue = VecDeque::from([start.to_string()]);

    while let Some(node) = queue.pop_front() {
        if !seen_nodes.insert(node.clone()) {
            continue;
        }
        for edge in edges {
            let from = format!("{}#{}", edge.from.table, edge.from.key);
            let to = edge_target_id(edge);
            let matched = match direction {
                Direction::Outgoing => from == node,
                Direction::Incoming => to.as_deref() == Some(&node),
            };
            if !matched {
                continue;
            }
            let edge_id = format!("{}>{:?}>{}", from, edge.to, edge.raw_text);
            if seen_edges.insert(edge_id) {
                result.push(edge.clone());
            }
            match direction {
                Direction::Outgoing => {
                    if let Some(next) = to {
                        queue.push_back(next);
                    }
                }
                Direction::Incoming => queue.push_back(from),
            }
        }
    }

    result
}

fn detect_cycles(edges: &[ReferenceEdge]) -> Vec<Vec<String>> {
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for edge in edges {
        if let Some(to) = edge_target_id(edge) {
            let from = format!("{}#{}", edge.from.table, edge.from.key);
            graph.entry(from).or_default().push(to);
        }
    }

    let mut cycles = Vec::new();
    for node in graph.keys() {
        let mut stack = Vec::new();
        let mut visiting = BTreeSet::new();
        dfs_cycle(node, &graph, &mut visiting, &mut stack, &mut cycles);
    }
    cycles.sort();
    cycles.dedup();
    cycles
}

fn dfs_cycle(
    node: &str,
    graph: &BTreeMap<String, Vec<String>>,
    visiting: &mut BTreeSet<String>,
    stack: &mut Vec<String>,
    cycles: &mut Vec<Vec<String>>,
) {
    if let Some(index) = stack.iter().position(|item| item == node) {
        cycles.push(stack[index..].to_vec());
        return;
    }
    if !visiting.insert(node.to_string()) {
        return;
    }
    stack.push(node.to_string());
    if let Some(nexts) = graph.get(node) {
        for next in nexts {
            dfs_cycle(next, graph, visiting, stack, cycles);
        }
    }
    stack.pop();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::DiagnosticReport;
    use crate::workspace::{FileMetadata, StringEntry, StringTable, Workspace};

    #[test]
    fn reports_key_references() {
        let ws = Workspace::load("../../csv-localizer/testdata/workspaces/simple").ok();
        if ws.is_none() {
            return;
        }
        let report = build_reference_report(&ws.unwrap());
        assert!(report.edges.iter().any(|edge| edge.kind == "placeholder"));
    }

    #[test]
    fn stylized_and_plain_reference_tables_are_both_valid_targets() {
        let workspace = stylized_reference_workspace();
        let report = build_reference_report(&workspace);

        assert!(report.broken.is_empty());
        assert!(report.edges.iter().any(|edge| {
            matches!(
                &edge.to,
                ReferenceTarget::Csv { table, key } if table == "keyword" && key == "106"
            ) && edge.status == "ok"
        }));
        assert!(report.edges.iter().any(|edge| {
            matches!(
                &edge.to,
                ReferenceTarget::Csv { table, key } if table == "keyword_format" && key == "106"
            ) && edge.status == "ok"
        }));
    }

    #[test]
    fn dynamic_csv_key_resolves_nested_json_and_reports_inner_reference() {
        let workspace = dynamic_json_reference_workspace();
        let report = build_reference_report(&workspace);

        assert!(!report
            .broken
            .iter()
            .any(|edge| edge.status == "missing_key"));
        assert!(report.edges.iter().any(|edge| {
            matches!(
                &edge.to,
                ReferenceTarget::Csv { table, key }
                    if table == "spell_translator" && key == "s_00017_name"
            ) && edge.status == "ok"
        }));
        assert!(report.edges.iter().any(|edge| {
            matches!(
                &edge.to,
                ReferenceTarget::Json { file, path }
                    if file == "const_minion"
                        && path == &vec!["M04017".to_string(), "PillID".to_string()]
            ) && edge.status == "ok"
        }));
    }

    fn stylized_reference_workspace() -> Workspace {
        let mut keyword_values = BTreeMap::new();
        keyword_values.insert("English(en)".to_string(), "Water".to_string());
        let keyword_entry = StringEntry {
            key: "106".to_string(),
            id: "106".to_string(),
            is_dynamic: false,
            is_link: None,
            values: keyword_values,
            format: None,
        };

        let mut format_values = BTreeMap::new();
        format_values.insert(
            "English(en)".to_string(),
            "[keyword#106] [keyword_format#106]".to_string(),
        );
        let format_entry = StringEntry {
            key: "line".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: format_values,
            format: None,
        };

        let mut keyword_entries = BTreeMap::new();
        keyword_entries.insert(keyword_entry.key.clone(), keyword_entry);
        let mut format_entries = BTreeMap::new();
        format_entries.insert(format_entry.key.clone(), format_entry);

        Workspace {
            root: std::env::temp_dir(),
            languages: vec!["English(en)".to_string()],
            source_language: "English(en)".to_string(),
            gabkit: Default::default(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::from([
                (
                    "keyword".to_string(),
                    StringTable {
                        key: "keyword".to_string(),
                        path: Some("translator/KeywordTranslator.csv".to_string()),
                        export: None,
                        keyword: None,
                        is_translator: true,
                        is_resource: false,
                        stylize: true,
                        style: None,
                        has_dynamic_column: false,
                        has_is_link_column: false,
                        languages: vec!["English(en)".to_string()],
                        entries: keyword_entries.clone(),
                        order: vec!["106".to_string()],
                    },
                ),
                (
                    "keyword_format".to_string(),
                    StringTable {
                        key: "keyword_format".to_string(),
                        path: Some("translator/KeywordTranslator.csv".to_string()),
                        export: None,
                        keyword: None,
                        is_translator: true,
                        is_resource: false,
                        stylize: false,
                        style: None,
                        has_dynamic_column: false,
                        has_is_link_column: false,
                        languages: vec!["English(en)".to_string()],
                        entries: keyword_entries,
                        order: vec!["106".to_string()],
                    },
                ),
                (
                    "itemlocalize".to_string(),
                    StringTable {
                        key: "itemlocalize".to_string(),
                        path: Some("format/ItemFormat.csv".to_string()),
                        export: Some("Item".to_string()),
                        keyword: None,
                        is_translator: false,
                        is_resource: false,
                        stylize: false,
                        style: Some("info".to_string()),
                        has_dynamic_column: false,
                        has_is_link_column: false,
                        languages: vec!["English(en)".to_string()],
                        entries: format_entries,
                        order: vec!["line".to_string()],
                    },
                ),
            ]),
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }

    fn dynamic_json_reference_workspace() -> Workspace {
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

        let mut line_values = BTreeMap::new();
        line_values.insert(
            "English(en)".to_string(),
            "[spell_translator#s_[json.const_minion.M04017.PillID:D5]_name]".to_string(),
        );
        let line_entry = StringEntry {
            key: "line".to_string(),
            id: String::new(),
            is_dynamic: false,
            is_link: None,
            values: line_values,
            format: None,
        };

        Workspace {
            root: std::env::temp_dir(),
            languages: vec!["English(en)".to_string()],
            source_language: "English(en)".to_string(),
            gabkit: Default::default(),
            locs: Vec::<FileMetadata>::new(),
            refs: Vec::<FileMetadata>::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::from([(
                "const_minion".to_string(),
                serde_json::json!({
                    "M04017": {
                        "PillID": 17
                    }
                }),
            )]),
            tables: BTreeMap::from([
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
                        languages: vec!["English(en)".to_string()],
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
                        languages: vec!["English(en)".to_string()],
                        entries: BTreeMap::from([(line_entry.key.clone(), line_entry)]),
                        order: vec!["line".to_string()],
                    },
                ),
            ]),
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }
}
