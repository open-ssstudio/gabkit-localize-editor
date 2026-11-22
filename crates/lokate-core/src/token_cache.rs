use crate::parser::{parse_text, Token};
use crate::workspace::Workspace;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TokenLocationKind {
    Language(String),
    Format,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TokenLocation {
    pub table: String,
    pub key: String,
    pub kind: TokenLocationKind,
}

impl TokenLocation {
    pub fn language(
        table: impl Into<String>,
        key: impl Into<String>,
        language: impl Into<String>,
    ) -> Self {
        Self {
            table: table.into(),
            key: key.into(),
            kind: TokenLocationKind::Language(language.into()),
        }
    }

    pub fn format(table: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            key: key.into(),
            kind: TokenLocationKind::Format,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CsvTokenRef {
    pub table: String,
    pub key: String,
    pub raw: String,
    pub span: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonTokenRef {
    pub file: String,
    pub path: Vec<String>,
    pub format: Option<String>,
    pub raw: String,
    pub span: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatTokenRef {
    pub format: String,
    pub args: Vec<String>,
    pub raw: String,
    pub span: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleTokenRef {
    pub style: Option<String>,
    pub raw: String,
    pub span: (usize, usize),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MalformedTokenRef {
    pub message: String,
    pub raw: String,
    pub span: (usize, usize),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenAnalysis {
    pub tokens: Vec<Token>,
    pub placeholders: Vec<String>,
    pub malformed: Vec<MalformedTokenRef>,
    pub csv_references: Vec<CsvTokenRef>,
    pub json_references: Vec<JsonTokenRef>,
    pub format_expressions: Vec<FormatTokenRef>,
    pub style_references: Vec<StyleTokenRef>,
    pub sprite_references: Vec<StyleTokenRef>,
}

#[derive(Debug, Clone, Default)]
pub struct TokenCacheStats {
    pub unique_texts: usize,
    pub locations: usize,
    pub hits: u64,
    pub misses: u64,
}

#[derive(Debug, Clone, Default)]
pub struct TextTokenCache {
    by_hash: BTreeMap<String, TokenAnalysis>,
    location_hashes: BTreeMap<TokenLocation, String>,
    hits: u64,
    misses: u64,
}

impl TextTokenCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_workspace(workspace: &Workspace) -> Self {
        let mut cache = Self::new();
        for table in workspace.tables.values() {
            for key in &table.order {
                let Some(entry) = table.entries.get(key) else {
                    continue;
                };
                for (language, value) in &entry.values {
                    cache.insert_location_text(
                        TokenLocation::language(&table.key, &entry.key, language),
                        value,
                    );
                }
                if let Some(format) = &entry.format {
                    cache.insert_location_text(
                        TokenLocation::format(&table.key, &entry.key),
                        format,
                    );
                }
            }
        }
        cache.hits = 0;
        cache.misses = 0;
        cache
    }

    pub fn insert_location_text(&mut self, location: TokenLocation, text: &str) {
        let hash = text_hash(text);
        if !self.by_hash.contains_key(&hash) {
            self.by_hash.insert(hash.clone(), analyze_text(text));
        }
        self.location_hashes.insert(location, hash);
    }

    pub fn analysis_for_text(&mut self, text: &str) -> TokenAnalysis {
        let hash = text_hash(text);
        if let Some(analysis) = self.by_hash.get(&hash) {
            self.hits += 1;
            return analysis.clone();
        }
        self.misses += 1;
        let analysis = analyze_text(text);
        self.by_hash.insert(hash, analysis.clone());
        analysis
    }

    pub fn analysis_for_location(&mut self, location: &TokenLocation) -> Option<TokenAnalysis> {
        let hash = self.location_hashes.get(location)?;
        let analysis = self.by_hash.get(hash)?;
        self.hits += 1;
        Some(analysis.clone())
    }

    pub fn analysis_for_location_or_text(
        &mut self,
        location: &TokenLocation,
        text: &str,
    ) -> TokenAnalysis {
        self.analysis_for_location(location)
            .unwrap_or_else(|| self.analysis_for_text(text))
    }

    pub fn stats(&self) -> TokenCacheStats {
        TokenCacheStats {
            unique_texts: self.by_hash.len(),
            locations: self.location_hashes.len(),
            hits: self.hits,
            misses: self.misses,
        }
    }
}

pub fn analyze_text(text: &str) -> TokenAnalysis {
    let tokens = parse_text(text);
    let mut placeholders = Vec::new();
    let mut malformed = Vec::new();
    let mut csv_references = Vec::new();
    let mut json_references = Vec::new();
    let mut format_expressions = Vec::new();
    let mut style_references = Vec::new();
    let mut sprite_references = Vec::new();

    for token in &tokens {
        match token {
            Token::Placeholder { name, .. } => placeholders.push(name.clone()),
            Token::Malformed { message, raw, span } => malformed.push(MalformedTokenRef {
                message: message.clone(),
                raw: raw.clone(),
                span: *span,
            }),
            Token::CsvReference {
                table,
                key,
                raw,
                span,
            } => csv_references.push(CsvTokenRef {
                table: table.clone(),
                key: key.clone(),
                raw: raw.clone(),
                span: *span,
            }),
            Token::JsonReference {
                file,
                path,
                format,
                raw,
                span,
            } => json_references.push(JsonTokenRef {
                file: file.clone(),
                path: path.clone(),
                format: format.clone(),
                raw: raw.clone(),
                span: *span,
            }),
            Token::FormatExpression {
                format,
                args,
                raw,
                span,
            } => format_expressions.push(FormatTokenRef {
                format: format.clone(),
                args: args.clone(),
                raw: raw.clone(),
                span: *span,
            }),
            Token::StyleOpen { style, raw, span } => {
                let reference = StyleTokenRef {
                    style: style.clone(),
                    raw: raw.clone(),
                    span: *span,
                };
                if raw.starts_with("<sprite") {
                    sprite_references.push(reference);
                } else {
                    style_references.push(reference);
                }
            }
            Token::StyleClose { raw, span } => style_references.push(StyleTokenRef {
                style: None,
                raw: raw.clone(),
                span: *span,
            }),
            Token::Literal { .. } => {}
        }
    }
    sprite_references.extend(sprite_references_from_text(text));

    TokenAnalysis {
        tokens,
        placeholders,
        malformed,
        csv_references,
        json_references,
        format_expressions,
        style_references,
        sprite_references,
    }
}

/// How many times each placeholder is used. GabKit compares translations with their source by
/// count, so `{hp} and {hp}` is not `{hp}`.
pub fn placeholder_counts_from_analysis(analysis: &TokenAnalysis) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for placeholder in &analysis.placeholders {
        *counts.entry(placeholder.clone()).or_default() += 1;
    }
    counts
}

fn text_hash(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn sprite_references_from_text(text: &str) -> Vec<StyleTokenRef> {
    let mut refs = Vec::new();
    let mut search_from = 0;
    while let Some(offset) = text[search_from..].find("<sprite") {
        let start = search_from + offset;
        let Some(end_offset) = text[start..].find('>') else {
            break;
        };
        let end = start + end_offset + 1;
        let raw = text[start..end].to_string();
        refs.push(StyleTokenRef {
            style: sprite_name_from_tag(&raw),
            raw,
            span: (start, end),
        });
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::DiagnosticReport;
    use crate::workspace::{StringEntry, StringTable, Workspace};

    fn test_workspace() -> Workspace {
        let mut values = BTreeMap::new();
        values.insert("en".to_string(), "Deal {damage} [keyword#burn]".to_string());
        values.insert("fr".to_string(), "Deal {damage} [keyword#burn]".to_string());
        let mut entries = BTreeMap::new();
        entries.insert(
            "hit".to_string(),
            StringEntry {
                key: "hit".to_string(),
                id: "1".to_string(),
                is_dynamic: false,
                is_link: None,
                values,
                format: Some("Gain {0}".to_string()),
            },
        );
        Workspace {
            root: std::env::temp_dir(),
            languages: vec!["en".to_string(), "fr".to_string()],
            source_language: "en".to_string(),
            gabkit: Default::default(),
            locs: Vec::new(),
            refs: Vec::new(),
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::from([(
                "skill".to_string(),
                StringTable {
                    key: "skill".to_string(),
                    path: None,
                    export: None,
                    keyword: None,
                    is_translator: true,
                    is_resource: false,
                    stylize: false,
                    style: None,
                    has_dynamic_column: false,
                    has_is_link_column: false,
                    languages: vec!["en".to_string(), "fr".to_string()],
                    entries,
                    order: vec!["hit".to_string()],
                },
            )]),
            aliases: BTreeMap::new(),
            load_report: DiagnosticReport::default(),
        }
    }

    #[test]
    fn token_cache_matches_direct_parse() {
        let mut cache = TextTokenCache::new();
        let text = "Deal {damage} [keyword#burn]";
        assert_eq!(cache.analysis_for_text(text).tokens, parse_text(text));
    }

    #[test]
    fn token_cache_deduplicates_identical_strings() {
        let cache = TextTokenCache::from_workspace(&test_workspace());
        let stats = cache.stats();
        assert_eq!(stats.locations, 3);
        assert_eq!(stats.unique_texts, 2);
    }

    #[test]
    fn token_cache_reads_canonical_location_and_adhoc_text() {
        let mut cache = TextTokenCache::from_workspace(&test_workspace());
        let location = TokenLocation::language("skill", "hit", "en");
        let canonical = cache.analysis_for_location(&location).unwrap();
        assert!(canonical
            .placeholders
            .iter()
            .any(|placeholder| placeholder == "damage"));
        let adhoc = cache.analysis_for_text("Plain {value}");
        assert_eq!(adhoc.placeholders, vec!["value".to_string()]);
    }

    #[test]
    fn token_cache_extracts_sprite_references() {
        let mut cache = TextTokenCache::new();
        let analysis = cache.analysis_for_text("Deal <sprite name=icon_attack> damage");
        assert_eq!(analysis.sprite_references.len(), 1);
        assert_eq!(
            analysis.sprite_references[0].style.as_deref(),
            Some("icon_attack")
        );
    }
}
