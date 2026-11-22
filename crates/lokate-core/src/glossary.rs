use crate::diagnostics::Diagnostic;
use crate::history::{ai_dir, ensure_ai_seed_files};
use crate::workspace::{atomic_write, Result, Workspace};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Glossary {
    #[serde(default)]
    pub terms: Vec<GlossaryTerm>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlossaryTerm {
    pub source: String,
    #[serde(default)]
    pub meaning: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub translations: BTreeMap<String, String>,
}

pub fn load_glossary(workspace: &Workspace) -> Result<Glossary> {
    ensure_ai_seed_files(&workspace.root)?;
    let path = ai_dir(&workspace.root).join("glossary.json");
    let data = fs::read(path)?;
    Ok(serde_json::from_slice(&data)?)
}

pub fn save_glossary(workspace: &Workspace, glossary: &Glossary) -> Result<()> {
    ensure_ai_seed_files(&workspace.root)?;
    let path = ai_dir(&workspace.root).join("glossary.json");
    atomic_write(&path, serde_json::to_string_pretty(glossary)?.as_bytes())
}

pub fn glossary_diagnostics(
    workspace: &Workspace,
    glossary: &Glossary,
    table: &str,
    key: &str,
    source: &str,
    language: &str,
    target: &str,
) -> Vec<Diagnostic> {
    if language == workspace.source_language || target.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let source_lower = source.to_lowercase();
    let target_lower = target.to_lowercase();
    for term in &glossary.terms {
        if term.source.trim().is_empty() {
            continue;
        }
        if !source_lower.contains(&term.source.to_lowercase()) {
            continue;
        }
        let Some(expected) = term
            .translations
            .get(language)
            .filter(|value| !value.trim().is_empty())
        else {
            continue;
        };
        if target_lower.contains(&expected.to_lowercase()) {
            continue;
        }
        let diagnostic = if term.locked {
            Diagnostic::error(
                "locked_glossary_mismatch",
                format!(
                    "Translation should preserve locked glossary term \"{}\" as \"{}\"",
                    term.source, expected
                ),
            )
        } else {
            Diagnostic::warning(
                "glossary_mismatch",
                format!(
                    "Translation may need glossary term \"{}\" as \"{}\"",
                    term.source, expected
                ),
            )
        }
        .at_entry(table, key, Some(language));
        out.push(diagnostic);
    }
    out
}

pub fn relevant_glossary_terms<'a>(
    glossary: &'a Glossary,
    source: &str,
    language: &str,
) -> Vec<&'a GlossaryTerm> {
    let source_lower = source.to_lowercase();
    glossary
        .terms
        .iter()
        .filter(|term| {
            !term.source.trim().is_empty()
                && source_lower.contains(&term.source.to_lowercase())
                && term.translations.contains_key(language)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_terms_are_errors() {
        let workspace = Workspace {
            root: std::path::PathBuf::new(),
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            gabkit: None,
            locs: vec![],
            refs: vec![],
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables: BTreeMap::new(),
            aliases: BTreeMap::new(),
            load_report: Default::default(),
        };
        let glossary = Glossary {
            terms: vec![GlossaryTerm {
                source: "mana".to_string(),
                locked: true,
                translations: BTreeMap::from([("French(fr)".to_string(), "mana".to_string())]),
                ..GlossaryTerm::default()
            }],
        };
        let diagnostics = glossary_diagnostics(
            &workspace,
            &glossary,
            "ui",
            "key",
            "Gain mana",
            "French(fr)",
            "Gagne de l'energie",
        );
        assert_eq!(diagnostics[0].code, "locked_glossary_mismatch");
    }
}
