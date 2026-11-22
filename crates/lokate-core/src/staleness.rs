use crate::history::{history_initialized, read_history_state, source_revision_for_entry};
use crate::workspace::{Result, Workspace};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StaleReport {
    pub initialized: bool,
    pub stale: Vec<StaleCell>,
    pub missing: Vec<StaleCell>,
    pub up_to_date: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaleCell {
    pub table: String,
    pub key: String,
    pub language: String,
    pub entry_uid: String,
    pub current_source_revision: String,
    pub translated_from_source_revision: String,
    pub current_value: String,
    pub reason: String,
}

pub fn stale_report(workspace: &Workspace) -> Result<StaleReport> {
    if !history_initialized(&workspace.root) {
        return Ok(StaleReport {
            initialized: false,
            ..StaleReport::default()
        });
    }
    let state = read_history_state(&workspace.root)?;
    let mut report = StaleReport {
        initialized: true,
        ..StaleReport::default()
    };

    for table in workspace
        .tables
        .values()
        .filter(|table| table.is_translator)
    {
        for key in &table.order {
            let Some(entry) = table.entries.get(key) else {
                continue;
            };
            let uid = crate::history::entry_uid_for_table(table, entry);
            let tracked = state.entries.iter().find(|item| {
                item.entry_uid == uid || (item.table == table.key && item.key == entry.key)
            });
            let current_source_revision = source_revision_for_entry(workspace, table, entry);
            for language in &workspace.languages {
                if language == &workspace.source_language {
                    continue;
                }
                let current_value = entry.values.get(language).cloned().unwrap_or_default();
                let translated_from_source_revision = tracked
                    .and_then(|item| item.language_revisions.get(language))
                    .map(|state| state.translated_from_source_revision.clone())
                    .unwrap_or_default();
                if current_value.trim().is_empty() {
                    report.missing.push(StaleCell {
                        table: table.key.clone(),
                        key: entry.key.clone(),
                        language: language.clone(),
                        entry_uid: uid.clone(),
                        current_source_revision: current_source_revision.clone(),
                        translated_from_source_revision,
                        current_value,
                        reason: "missing_translation".to_string(),
                    });
                } else if translated_from_source_revision != current_source_revision {
                    report.stale.push(StaleCell {
                        table: table.key.clone(),
                        key: entry.key.clone(),
                        language: language.clone(),
                        entry_uid: uid.clone(),
                        current_source_revision: current_source_revision.clone(),
                        translated_from_source_revision,
                        current_value,
                        reason: "source_changed".to_string(),
                    });
                } else {
                    report.up_to_date += 1;
                }
            }
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{CellRevisionState, HistoryState, TrackedEntry};
    use crate::workspace::{StringEntry, StringTable, Workspace};
    use std::collections::BTreeMap;
    use tempfile::tempdir;

    #[test]
    fn uninitialized_report_is_empty() {
        let dir = tempdir().unwrap();
        let ws = Workspace {
            root: dir.path().to_path_buf(),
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
        let report = stale_report(&ws).unwrap();
        assert!(!report.initialized);
    }

    #[test]
    fn detects_stale_translation() {
        let dir = tempdir().unwrap();
        let mut values = BTreeMap::new();
        values.insert("English(en)".to_string(), "New".to_string());
        values.insert("French(fr)".to_string(), "Ancien".to_string());
        let entry = StringEntry {
            key: "k".to_string(),
            id: "1".to_string(),
            is_dynamic: false,
            is_link: None,
            values,
            format: None,
        };
        let mut entries = BTreeMap::new();
        entries.insert("k".to_string(), entry);
        let mut tables = BTreeMap::new();
        tables.insert(
            "ui".to_string(),
            StringTable {
                key: "ui".to_string(),
                path: None,
                output: None,
                keyword: None,
                is_translator: true,
                is_resource: false,
                stylize: false,
                style: None,
                has_dynamic_column: false,
                has_is_link_column: false,
                languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
                entries,
                order: vec!["k".to_string()],
            },
        );
        let ws = Workspace {
            root: dir.path().to_path_buf(),
            languages: vec!["English(en)".to_string(), "French(fr)".to_string()],
            source_language: "English(en)".to_string(),
            dynamic_analyzer: crate::DEFAULT_DYNAMIC_ANALYZER.to_string(),
            gabkit: None,
            locs: vec![],
            refs: vec![],
            styles: BTreeMap::new(),
            json_sources: BTreeMap::new(),
            tables,
            aliases: BTreeMap::new(),
            load_report: Default::default(),
        };
        crate::history::ensure_tracked_metadata_dirs(&ws.root).unwrap();
        crate::history::write_history_state(
            &ws.root,
            &HistoryState {
                schema_version: 1,
                initialized_at: String::new(),
                source_language: ws.source_language.clone(),
                entries: vec![TrackedEntry {
                    table: "ui".to_string(),
                    key: "k".to_string(),
                    id: "1".to_string(),
                    entry_uid: "ui#id:1".to_string(),
                    source_revision: "old".to_string(),
                    source_hash: "old".to_string(),
                    language_revisions: BTreeMap::from([(
                        "French(fr)".to_string(),
                        CellRevisionState {
                            translated_from_source_revision: "old".to_string(),
                            value_hash: "x".to_string(),
                            updated_at: String::new(),
                            origin: "test".to_string(),
                        },
                    )]),
                }],
            },
        )
        .unwrap();
        let report = stale_report(&ws).unwrap();
        assert_eq!(report.stale.len(), 1);
    }
}
