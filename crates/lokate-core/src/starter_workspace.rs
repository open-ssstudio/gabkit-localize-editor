use crate::gitignore::LOKATE_GITIGNORE_CONTENTS;
use crate::workspace::{Result, Workspace, WorkspaceError};
use std::fs;
use std::path::{Component, Path, PathBuf};

const TEMPLATE_FILES: &[(&str, &[u8])] = &[
    (
        "language.json",
        include_bytes!("../templates/starter/language.json"),
    ),
    ("loc.json", include_bytes!("../templates/starter/loc.json")),
    ("ref.json", include_bytes!("../templates/starter/ref.json")),
    (
        "style.json",
        include_bytes!("../templates/starter/style.json"),
    ),
    (
        "translator/BasicsTranslator.csv",
        include_bytes!("../templates/starter/translator/BasicsTranslator.csv"),
    ),
    (
        "translator/CombatTranslator.csv",
        include_bytes!("../templates/starter/translator/CombatTranslator.csv"),
    ),
    (
        "translator/PlantsTranslator.csv",
        include_bytes!("../templates/starter/translator/PlantsTranslator.csv"),
    ),
    (
        "json/GardenConfig.json",
        include_bytes!("../templates/starter/json/GardenConfig.json"),
    ),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StarterWorkspaceResult {
    pub path: PathBuf,
}

pub fn create_starter_workspace(
    parent: impl AsRef<Path>,
    name: &str,
) -> Result<StarterWorkspaceResult> {
    let name = validate_workspace_name(name)?;
    let parent = fs::canonicalize(parent.as_ref()).map_err(|err| {
        WorkspaceError::Message(format!(
            "Could not use parent folder {}: {err}",
            parent.as_ref().display()
        ))
    })?;
    if !parent.is_dir() {
        return Err(WorkspaceError::Message(format!(
            "Parent path is not a folder: {}",
            parent.display()
        )));
    }

    let destination = parent.join(&name);
    if destination.exists() {
        return Err(WorkspaceError::Message(format!(
            "A file or folder named '{name}' already exists in {}. Choose another workspace name.",
            parent.display()
        )));
    }

    let staging = tempfile::Builder::new()
        .prefix(".lokate-starter-")
        .tempdir_in(&parent)?;
    write_template(staging.path())?;
    fs::create_dir_all(staging.path().join("final"))?;
    Workspace::load(staging.path()).map_err(|err| {
        WorkspaceError::Message(format!("Starter workspace template is invalid: {err}"))
    })?;

    let staging_path = staging.keep();
    if let Err(err) = fs::rename(&staging_path, &destination) {
        let _ = fs::remove_dir_all(&staging_path);
        return Err(WorkspaceError::Message(format!(
            "Could not create workspace at {}: {err}",
            destination.display()
        )));
    }

    let path = fs::canonicalize(&destination).unwrap_or(destination);
    Ok(StarterWorkspaceResult { path })
}

fn write_template(root: &Path) -> Result<()> {
    for (relative, contents) in TEMPLATE_FILES {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, contents)?;
    }
    let gitignore = root.join(".lokate/.gitignore");
    fs::create_dir_all(gitignore.parent().expect("nested Git-ignore has a parent"))?;
    fs::write(gitignore, LOKATE_GITIGNORE_CONTENTS)?;
    Ok(())
}

fn validate_workspace_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(WorkspaceError::Message(
            "Enter a workspace name before creating it.".to_string(),
        ));
    }
    if name.ends_with('.') || name.ends_with(' ') {
        return Err(WorkspaceError::Message(
            "Workspace names cannot end with a period or space.".to_string(),
        ));
    }
    if name
        .chars()
        .any(|character| character.is_control() || r#"<>:\"/\|?*"#.contains(character))
    {
        return Err(WorkspaceError::Message(
            "Workspace names cannot contain path separators or the characters < > : \" | ? *."
                .to_string(),
        ));
    }
    let mut components = Path::new(name).components();
    if !matches!(components.next(), Some(Component::Normal(_))) || components.next().is_some() {
        return Err(WorkspaceError::Message(
            "Workspace name must be a single folder name.".to_string(),
        ));
    }

    let reserved_stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let numbered_device = reserved_stem
        .strip_prefix("COM")
        .or_else(|| reserved_stem.strip_prefix("LPT"))
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=9).contains(&number));
    if matches!(reserved_stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || numbered_device {
        return Err(WorkspaceError::Message(format!(
            "'{name}' is reserved by Windows. Choose another workspace name."
        )));
    }

    Ok(name.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        generate_workspace, inspect_lokate_gitignore, resolve_value, validate_workspace, Severity,
    };

    const ENGLISH: &str = "English(en)";
    const VIETNAMESE: &str = "Vietnamese (Vietnam)(vi-VN)";

    #[test]
    fn creates_loadable_starter_with_resolvable_examples() {
        let parent = tempfile::tempdir().unwrap();
        let result = create_starter_workspace(parent.path(), "pocket-garden").unwrap();
        let workspace = Workspace::load(&result.path).unwrap();

        assert_eq!(workspace.languages, vec![ENGLISH, VIETNAMESE]);
        assert_eq!(workspace.source_language, ENGLISH);
        assert_eq!(workspace.tables.len(), 3);
        assert_eq!(
            workspace.table("basics").unwrap().output_path(),
            Some("final/BasicsLocalize.csv")
        );
        assert_eq!(
            workspace.table("plants").unwrap().output_path(),
            Some("final/PlantsLocalize.csv")
        );
        assert_eq!(
            workspace.table("combat").unwrap().output_path(),
            Some("final/CombatLocalize.csv")
        );
        assert_eq!(workspace.json_sources["garden_config"]["daily_water"], 3);
        assert_eq!(workspace.styles["highlight"].color, "#5fd6a1");
        assert_eq!(workspace.styles["highlight"].style, "bold");
        assert_eq!(
            fs::read_to_string(result.path.join(".lokate/.gitignore")).unwrap(),
            LOKATE_GITIGNORE_CONTENTS
        );
        assert!(inspect_lokate_gitignore(&result.path).is_none());

        let daily_goal = &workspace.entry("basics", "daily_goal").unwrap().values[ENGLISH];
        assert_eq!(
            resolve_value(&workspace, "basics", daily_goal, ENGLISH),
            "Water 3 plants today."
        );
        let first_sprout = &workspace.entry("basics", "first_sprout").unwrap().values[ENGLISH];
        assert_eq!(
            resolve_value(&workspace, "basics", first_sprout, ENGLISH),
            "<color=#5fd6a1><b>First sprout!</b></color>"
        );
        assert_eq!(
            workspace.entry("basics", "water_plant").unwrap().values[VIETNAMESE],
            "Tưới {plant}"
        );
        assert!(workspace.entry("basics", "ready_to_grow").unwrap().values[VIETNAMESE].is_empty());

        let report = validate_workspace(&workspace);
        let missing = report
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code == "missing_translation")
            .collect::<Vec<_>>();
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].table.as_deref(), Some("basics"));
        assert_eq!(missing[0].key.as_deref(), Some("ready_to_grow"));
        assert_eq!(missing[0].language.as_deref(), Some(VIETNAMESE));
        assert!(!report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error));

        let generated = generate_workspace(&workspace, false).unwrap();
        let localization_files = generated
            .generated_files
            .iter()
            .filter(|file| file.kind == "localization")
            .count();
        assert_eq!(localization_files, 3);
        assert_eq!(generated_kind_count(&generated, "dynamic_schema"), 0);
        assert_eq!(
            generated_kind_count(&generated, "dynamic_additional_file"),
            1
        );
        let basics_output =
            fs::read_to_string(result.path.join("final/BasicsLocalize.csv")).unwrap();
        assert!(basics_output.contains("Water 3 plants today."));
        assert!(basics_output.contains("<color=#5fd6a1><b>First sprout!</b></color>"));
        let dynamic_schema = fs::read_to_string(result.path.join(
            crate::dynamic_additional_file_relative_path(crate::DEFAULT_DYNAMIC_ANALYZER),
        ))
        .unwrap();
        assert!(!result
            .path
            .join(crate::DYNAMIC_ADDITIONAL_FILE_RELATIVE_PATH)
            .exists());
        assert!(dynamic_schema.contains("\"value\": \"Deal {0} damage in {1} times.\""));
        assert!(dynamic_schema.contains("\"sourceToken\": \"10.0\""));
        assert!(dynamic_schema.contains("\"dataType\": \"float\""));
    }

    #[test]
    fn rejects_invalid_names_without_creating_destinations() {
        let parent = tempfile::tempdir().unwrap();
        for name in [
            "",
            "..",
            "nested/path",
            "nested\\path",
            "bad:name",
            "CON",
            "LPT9.txt",
            "trailing.",
        ] {
            assert!(
                create_starter_workspace(parent.path(), name).is_err(),
                "{name}"
            );
        }
        assert!(parent.path().read_dir().unwrap().next().is_none());
    }

    #[test]
    fn rejects_missing_parent_and_existing_destination() {
        let parent = tempfile::tempdir().unwrap();
        let missing_parent = parent.path().join("missing");
        assert!(create_starter_workspace(&missing_parent, "starter").is_err());

        let existing = parent.path().join("starter");
        fs::create_dir(&existing).unwrap();
        fs::write(existing.join("keep.txt"), "keep me").unwrap();
        assert!(create_starter_workspace(parent.path(), "starter").is_err());
        assert_eq!(
            fs::read_to_string(existing.join("keep.txt")).unwrap(),
            "keep me"
        );
    }

    fn generated_kind_count(result: &crate::GenerateResult, kind: &str) -> usize {
        result
            .generated_files
            .iter()
            .filter(|file| file.kind == kind)
            .count()
    }
}
