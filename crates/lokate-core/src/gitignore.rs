use ignore::gitignore::GitignoreBuilder;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const LOKATE_GITIGNORE_CONTENTS: &str = r#"# Ignore machine-local Lokate state.
lokate.db
lokate.db-*
cache/
snapshots/
imports/
exports/

# Keep project metadata tracked.
!.gitignore
!history/
!history/**
!releases/
!releases/**
!ai/
!ai/**
ai/local_settings.json
ai/secrets.json
"#;

const REQUIRED_IGNORES: &[(&str, &[&str])] = &[
    ("cache/", &["cache/.lokate-ignore-probe"]),
    ("snapshots/", &["snapshots/.lokate-ignore-probe"]),
    ("imports/", &["imports/.lokate-ignore-probe"]),
    ("exports/", &["exports/.lokate-ignore-probe"]),
    ("lokate.db", &["lokate.db"]),
    ("lokate.db-*", &["lokate.db-wal", "lokate.db-shm"]),
    ("ai/local_settings.json", &["ai/local_settings.json"]),
    ("ai/secrets.json", &["ai/secrets.json"]),
];

const REQUIRED_TRACKED_PATHS: &[&str] = &[
    "history/state.json",
    "releases/release.json",
    "ai/glossary.json",
    "ai/game_context.md",
    "ai/context/context.md",
    "ai/drafts/draft.json",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LokateGitignoreWarningReason {
    MissingFile,
    Incomplete,
    InvalidOrUnreadable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LokateGitignoreWarning {
    pub path: String,
    pub reason: LokateGitignoreWarningReason,
    pub missing_ignores: Vec<String>,
    pub incorrectly_ignored_tracked_paths: Vec<String>,
    pub suggested_contents: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

pub fn create_lokate_gitignore(workspace_root: &Path) -> std::io::Result<PathBuf> {
    let lokate_dir = workspace_root.join(".lokate");
    fs::create_dir_all(&lokate_dir)?;
    let path = lokate_dir.join(".gitignore");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(LOKATE_GITIGNORE_CONTENTS.as_bytes())?;
    file.flush()?;
    Ok(path)
}

pub fn inspect_lokate_gitignore(workspace_root: &Path) -> Option<LokateGitignoreWarning> {
    let lokate_dir = workspace_root.join(".lokate");
    let gitignore_path = lokate_dir.join(".gitignore");
    let warning = |reason, missing_ignores, incorrectly_ignored_tracked_paths, detail| {
        LokateGitignoreWarning {
            path: gitignore_path.display().to_string(),
            reason,
            missing_ignores,
            incorrectly_ignored_tracked_paths,
            suggested_contents: LOKATE_GITIGNORE_CONTENTS.to_string(),
            detail,
        }
    };

    if !gitignore_path.exists() {
        return Some(warning(
            LokateGitignoreWarningReason::MissingFile,
            required_ignore_labels(),
            Vec::new(),
            None,
        ));
    }

    if let Err(error) = fs::File::open(&gitignore_path) {
        return Some(warning(
            LokateGitignoreWarningReason::InvalidOrUnreadable,
            required_ignore_labels(),
            Vec::new(),
            Some(error.to_string()),
        ));
    }

    let mut builder = GitignoreBuilder::new(&lokate_dir);
    if let Some(error) = builder.add(&gitignore_path) {
        return Some(warning(
            LokateGitignoreWarningReason::InvalidOrUnreadable,
            required_ignore_labels(),
            Vec::new(),
            Some(error.to_string()),
        ));
    }
    let matcher = match builder.build() {
        Ok(matcher) => matcher,
        Err(error) => {
            return Some(warning(
                LokateGitignoreWarningReason::InvalidOrUnreadable,
                required_ignore_labels(),
                Vec::new(),
                Some(error.to_string()),
            ));
        }
    };

    let missing_ignores = REQUIRED_IGNORES
        .iter()
        .filter(|(_, probes)| {
            probes.iter().any(|probe| {
                !matcher
                    .matched_path_or_any_parents(lokate_dir.join(probe), false)
                    .is_ignore()
            })
        })
        .map(|(label, _)| (*label).to_string())
        .collect::<Vec<_>>();
    let incorrectly_ignored_tracked_paths = REQUIRED_TRACKED_PATHS
        .iter()
        .filter(|path| {
            matcher
                .matched_path_or_any_parents(lokate_dir.join(path), false)
                .is_ignore()
        })
        .map(|path| (*path).to_string())
        .collect::<Vec<_>>();

    if missing_ignores.is_empty() && incorrectly_ignored_tracked_paths.is_empty() {
        None
    } else {
        Some(warning(
            LokateGitignoreWarningReason::Incomplete,
            missing_ignores,
            incorrectly_ignored_tracked_paths,
            None,
        ))
    }
}

fn required_ignore_labels() -> Vec<String> {
    REQUIRED_IGNORES
        .iter()
        .map(|(label, _)| (*label).to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_gitignore(root: &Path, contents: &str) {
        fs::create_dir_all(root.join(".lokate")).unwrap();
        fs::write(root.join(".lokate/.gitignore"), contents).unwrap();
    }

    #[test]
    fn missing_file_warns_without_creating_it() {
        let root = tempfile::tempdir().unwrap();

        let warning = inspect_lokate_gitignore(root.path()).unwrap();

        assert_eq!(warning.reason, LokateGitignoreWarningReason::MissingFile);
        assert_eq!(warning.missing_ignores, required_ignore_labels());
        assert_eq!(warning.suggested_contents, LOKATE_GITIGNORE_CONTENTS);
        assert!(!root.path().join(".lokate/.gitignore").exists());
    }

    #[test]
    fn creates_missing_file_with_canonical_contents() {
        let root = tempfile::tempdir().unwrap();

        let path = create_lokate_gitignore(root.path()).unwrap();

        assert_eq!(path, root.path().join(".lokate/.gitignore"));
        assert_eq!(fs::read_to_string(path).unwrap(), LOKATE_GITIGNORE_CONTENTS);
        assert!(inspect_lokate_gitignore(root.path()).is_none());
    }

    #[test]
    fn refuses_to_overwrite_an_existing_file() {
        let root = tempfile::tempdir().unwrap();
        write_gitignore(root.path(), "cache/\n");

        let error = create_lokate_gitignore(root.path()).unwrap_err();

        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(
            fs::read_to_string(root.path().join(".lokate/.gitignore")).unwrap(),
            "cache/\n"
        );
    }

    #[test]
    fn canonical_rules_are_compliant() {
        let root = tempfile::tempdir().unwrap();
        write_gitignore(root.path(), LOKATE_GITIGNORE_CONTENTS);

        assert!(inspect_lokate_gitignore(root.path()).is_none());
    }

    #[test]
    fn equivalent_patterns_comments_crlf_and_negations_are_compliant() {
        let root = tempfile::tempdir().unwrap();
        write_gitignore(
            root.path(),
            "# local Lokate files\r\n/cache/**\r\n/snapshots/**\r\n/imports/**\r\n/exports/**\r\nlokate.db*\r\nai/{local_settings,secrets}.json\r\n\r\n!history/**\r\n!releases/**\r\n!ai/glossary.json\r\n!ai/game_context.md\r\n!ai/context/**\r\n!ai/drafts/**\r\n",
        );

        assert!(inspect_lokate_gitignore(root.path()).is_none());
    }

    #[test]
    fn partial_rules_report_only_unresolved_protections() {
        let root = tempfile::tempdir().unwrap();
        write_gitignore(root.path(), "cache/\nexports/\nlokate.db\n");

        let warning = inspect_lokate_gitignore(root.path()).unwrap();

        assert_eq!(warning.reason, LokateGitignoreWarningReason::Incomplete);
        assert_eq!(
            warning.missing_ignores,
            vec![
                "snapshots/",
                "imports/",
                "lokate.db-*",
                "ai/local_settings.json",
                "ai/secrets.json"
            ]
        );
        assert!(warning.incorrectly_ignored_tracked_paths.is_empty());
    }

    #[test]
    fn broad_ignore_warns_when_project_metadata_is_hidden() {
        let root = tempfile::tempdir().unwrap();
        write_gitignore(root.path(), "*\n");

        let warning = inspect_lokate_gitignore(root.path()).unwrap();

        assert!(warning.missing_ignores.is_empty());
        assert_eq!(
            warning.incorrectly_ignored_tracked_paths,
            REQUIRED_TRACKED_PATHS
        );
    }

    #[test]
    fn broad_ignore_with_canonical_exceptions_is_compliant() {
        let root = tempfile::tempdir().unwrap();
        write_gitignore(root.path(), &format!("*\n{}", LOKATE_GITIGNORE_CONTENTS));

        assert!(inspect_lokate_gitignore(root.path()).is_none());
    }

    #[test]
    fn malformed_gitignore_warns_without_changing_the_file() {
        let root = tempfile::tempdir().unwrap();
        let contents = "dangling\\\n";
        write_gitignore(root.path(), contents);

        let warning = inspect_lokate_gitignore(root.path()).unwrap();

        assert_eq!(
            warning.reason,
            LokateGitignoreWarningReason::InvalidOrUnreadable
        );
        assert!(warning.detail.is_some());
        assert_eq!(
            fs::read_to_string(root.path().join(".lokate/.gitignore")).unwrap(),
            contents
        );
    }
}
