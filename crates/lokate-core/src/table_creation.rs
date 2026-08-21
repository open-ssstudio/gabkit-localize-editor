use crate::workspace::{
    atomic_write, strip_bom, LinkSourceMetadata, LinkableMetadata, Workspace, WorkspaceError,
};
use crate::Result;
use csv::WriterBuilder;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::io::Write;
use std::path::{Component, Path};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CreateTableKind {
    Translator,
    Format,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateTableRequest {
    pub kind: CreateTableKind,
    pub key: String,
    pub path: String,
    #[serde(default)]
    pub output: String,
    #[serde(default)]
    pub stylize: bool,
    #[serde(default)]
    pub style: String,
    #[serde(default)]
    pub keyword: String,
    #[serde(default)]
    pub linkable: Option<LinkableMetadata>,
    #[serde(default, rename = "linkSource")]
    pub link_source: Option<LinkSourceMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateTableResult {
    pub key: String,
    pub path: String,
    pub kind: CreateTableKind,
    pub loc_backup: String,
}

pub fn create_table(
    workspace: &Workspace,
    request: CreateTableRequest,
) -> Result<CreateTableResult> {
    create_table_with_loc_writer(workspace, request, atomic_write)
}

fn create_table_with_loc_writer<F>(
    workspace: &Workspace,
    request: CreateTableRequest,
    write_loc: F,
) -> Result<CreateTableResult>
where
    F: FnOnce(&Path, &[u8]) -> Result<()>,
{
    let request = normalize_and_validate(workspace, request)?;
    let loc_path = workspace.root.join("loc.json");
    let loc_bytes = fs::read(&loc_path)?;
    let mut loc_value: Value = serde_json::from_slice(strip_bom(&loc_bytes)).map_err(|error| {
        WorkspaceError::Message(format!(
            "Could not parse loc.json before creating the table: {error}"
        ))
    })?;
    let entries = loc_table_entries_mut(&mut loc_value)?;
    entries.push(request_json(&request));
    let next_loc_bytes = serde_json::to_vec_pretty(&loc_value)?;
    let csv_bytes = empty_csv_bytes(workspace, request.kind)?;
    let source_path = workspace.root.join(&request.path);
    let loc_backup = snapshot_loc_json(&workspace.root, &loc_path)?;

    create_new_file(&source_path, &csv_bytes)?;
    if let Err(write_error) = write_loc(&loc_path, &next_loc_bytes) {
        return match fs::remove_file(&source_path) {
            Ok(()) => Err(write_error),
            Err(cleanup_error) => Err(WorkspaceError::Message(format!(
                "{write_error}; additionally could not remove the unregistered CSV {}: {cleanup_error}",
                source_path.display()
            ))),
        };
    }

    Ok(CreateTableResult {
        key: request.key,
        path: request.path,
        kind: request.kind,
        loc_backup,
    })
}

fn loc_table_entries_mut(loc_value: &mut Value) -> Result<&mut Vec<Value>> {
    if loc_value.is_array() {
        return loc_value.as_array_mut().ok_or_else(|| {
            WorkspaceError::Message("loc.json must contain table entries".to_string())
        });
    }
    loc_value
        .as_object_mut()
        .and_then(|object| object.get_mut("tables"))
        .and_then(Value::as_array_mut)
        .ok_or_else(|| {
            WorkspaceError::Message(
                "loc.json must contain either an array or an object with a tables array"
                    .to_string(),
            )
        })
}

fn normalize_and_validate(
    workspace: &Workspace,
    mut request: CreateTableRequest,
) -> Result<CreateTableRequest> {
    request.key = request.key.trim().to_string();
    request.path = normalize_relative_path(&request.path);
    request.output = normalize_relative_path(&request.output);
    request.style = request.style.trim().to_string();
    request.keyword = normalize_relative_path(&request.keyword);

    if request.key.is_empty() {
        return message("Table key cannot be empty.");
    }
    if workspace
        .locs
        .iter()
        .any(|entry| entry.key.eq_ignore_ascii_case(&request.key))
        || workspace.table(&request.key).is_some()
    {
        return message(format!("Table key '{}' already exists.", request.key));
    }

    validate_csv_path("CSV path", &request.path, true)?;
    validate_csv_path("Output path", &request.output, false)?;
    validate_csv_path("Keyword path", &request.keyword, false)?;
    if !request.output.is_empty() && request.output.eq_ignore_ascii_case(&request.path) {
        return message("Output path must be different from the source CSV path.");
    }
    for entry in &workspace.locs {
        for (configured_kind, configured_path) in
            [("source", &entry.path), ("output", &entry.output)]
        {
            let configured_path = normalize_relative_path(configured_path);
            if !configured_path.is_empty() && configured_path.eq_ignore_ascii_case(&request.path) {
                return message(format!(
                    "CSV path '{}' is already used as a configured {configured_kind} path.",
                    request.path
                ));
            }
            if !request.output.is_empty()
                && !configured_path.is_empty()
                && configured_path.eq_ignore_ascii_case(&request.output)
            {
                return message(format!(
                    "Output path '{}' is already used as a configured {configured_kind} path.",
                    request.output
                ));
            }
        }
    }
    let source_path = workspace.root.join(&request.path);
    if source_path.exists() {
        return message(format!("CSV path '{}' already exists.", request.path));
    }

    if !request.style.is_empty() && !workspace.styles.contains_key(&request.style) {
        return message(format!(
            "Style '{}' does not exist in style.json.",
            request.style
        ));
    }
    if let Some(linkable) = &mut request.linkable {
        if request.kind != CreateTableKind::Translator {
            return message("Link target settings are only valid for translation tables.");
        }
        linkable.element_type = linkable.element_type.trim().to_string();
        linkable.id_source = linkable.id_source.trim().to_lowercase();
        validate_element_type("Link target type", &linkable.element_type)?;
        if !matches!(linkable.id_source.as_str(), "key" | "id") {
            return message("Link target ID source must be either 'key' or 'id'.");
        }
    }
    if let Some(link_source) = &mut request.link_source {
        if request.kind != CreateTableKind::Format {
            return message("Link source settings are only valid for format tables.");
        }
        link_source.element_type = link_source.element_type.trim().to_string();
        link_source.id_pattern = link_source.id_pattern.trim().to_string();
        validate_element_type("Link source type", &link_source.element_type)?;
        let pattern = Regex::new(&link_source.id_pattern).map_err(|error| {
            WorkspaceError::Message(format!("Link source ID pattern is invalid: {error}"))
        })?;
        if !pattern.capture_names().flatten().any(|name| name == "id") {
            return message("Link source ID pattern must contain a named 'id' capture.");
        }
    }

    Ok(request)
}

fn validate_csv_path(label: &str, value: &str, required: bool) -> Result<()> {
    if value.is_empty() {
        return if required {
            message(format!("{label} cannot be empty."))
        } else {
            Ok(())
        };
    }
    let path = Path::new(value);
    if path.is_absolute()
        || !path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
    {
        return message(format!("{label} must be a safe workspace-relative path."));
    }
    if !path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
    {
        return message(format!("{label} must end in .csv."));
    }
    Ok(())
}

fn validate_element_type(label: &str, value: &str) -> Result<()> {
    let mut characters = value.chars();
    let valid = matches!(characters.next(), Some(first) if first.is_ascii_alphabetic())
        && characters.all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        });
    if valid {
        Ok(())
    } else {
        message(format!(
            "{label} must start with a letter and use only letters, numbers, '-' or '_'."
        ))
    }
}

fn normalize_relative_path(value: &str) -> String {
    value.trim().replace('\\', "/")
}

fn request_json(request: &CreateTableRequest) -> Value {
    let mut entry = Map::new();
    entry.insert("key".to_string(), Value::String(request.key.clone()));
    entry.insert("path".to_string(), Value::String(request.path.clone()));
    if !request.output.is_empty() {
        entry.insert("output".to_string(), Value::String(request.output.clone()));
    }
    if request.kind == CreateTableKind::Translator {
        entry.insert("istranslator".to_string(), Value::Bool(true));
    }
    if request.stylize {
        entry.insert("stylize".to_string(), Value::Bool(true));
    }
    if !request.style.is_empty() {
        entry.insert("style".to_string(), Value::String(request.style.clone()));
    }
    if !request.keyword.is_empty() {
        entry.insert(
            "keyword".to_string(),
            Value::String(request.keyword.clone()),
        );
    }
    if let Some(linkable) = &request.linkable {
        entry.insert(
            "linkable".to_string(),
            serde_json::to_value(linkable).expect("linkable metadata is serializable"),
        );
    }
    if let Some(link_source) = &request.link_source {
        entry.insert(
            "linkSource".to_string(),
            serde_json::to_value(link_source).expect("link source metadata is serializable"),
        );
    }
    Value::Object(entry)
}

fn empty_csv_bytes(workspace: &Workspace, kind: CreateTableKind) -> Result<Vec<u8>> {
    let mut writer = WriterBuilder::new().from_writer(Vec::new());
    match kind {
        CreateTableKind::Translator => {
            let mut headers = vec!["Key".to_string(), "Id".to_string()];
            headers.extend(workspace.languages.iter().cloned());
            writer.write_record(headers)?;
        }
        CreateTableKind::Format => writer.write_record(["Key", "Format"])?,
    }
    writer.flush()?;
    writer
        .into_inner()
        .map_err(|error| WorkspaceError::Io(error.into_error()))
}

fn create_new_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| WorkspaceError::Message("CSV path has no parent directory.".to_string()))?;
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(bytes)?;
    temporary.flush()?;
    temporary
        .persist_noclobber(path)
        .map_err(|error| WorkspaceError::Io(error.error))?;
    Ok(())
}

fn snapshot_loc_json(root: &Path, path: &Path) -> Result<String> {
    let directory = root.join(".lokate").join("snapshots");
    fs::create_dir_all(&directory)?;
    let stamp = chrono::Utc::now().format("%Y%m%d%H%M%S%3f");
    let backup = directory.join(format!("{stamp}-loc.json.bak"));
    fs::copy(path, &backup)?;
    Ok(backup.display().to_string())
}

fn message<T>(value: impl Into<String>) -> Result<T> {
    Err(WorkspaceError::Message(value.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn workspace_fixture() -> (tempfile::TempDir, Workspace) {
        let directory = tempfile::tempdir().unwrap();
        fs::write(
            directory.path().join("language.json"),
            r#"["English(en)","French(fr)"]"#,
        )
        .unwrap();
        fs::write(
            directory.path().join("loc.json"),
            r#"[{"key":"existing","path":"translator/existing.csv","output":"final/existing.csv","istranslator":true,"futureSetting":{"kept":true}}]"#,
        )
        .unwrap();
        fs::write(directory.path().join("ref.json"), "[]").unwrap();
        fs::write(
            directory.path().join("style.json"),
            r##"{"highlight":{"color":"#00ff00"}}"##,
        )
        .unwrap();
        fs::create_dir_all(directory.path().join("translator")).unwrap();
        fs::write(
            directory.path().join("translator/existing.csv"),
            "Key,Id,English(en),French(fr)\n",
        )
        .unwrap();
        let workspace = Workspace::load(directory.path()).unwrap();
        (directory, workspace)
    }

    fn request(kind: CreateTableKind, key: &str, path: &str) -> CreateTableRequest {
        CreateTableRequest {
            kind,
            key: key.to_string(),
            path: path.to_string(),
            output: String::new(),
            stylize: false,
            style: String::new(),
            keyword: String::new(),
            linkable: None,
            link_source: None,
        }
    }

    #[test]
    fn creates_translator_csv_and_preserves_unknown_loc_fields() {
        let (directory, workspace) = workspace_fixture();
        let mut input = request(CreateTableKind::Translator, "items", "translator/items.csv");
        input.output = "final/items.csv".to_string();
        input.stylize = true;
        input.style = "highlight".to_string();
        input.keyword = "resource/keywords.csv".to_string();
        input.linkable = Some(LinkableMetadata {
            element_type: "item".to_string(),
            id_source: "id".to_string(),
        });

        let result = create_table(&workspace, input).unwrap();

        assert_eq!(result.kind, CreateTableKind::Translator);
        assert_eq!(
            fs::read_to_string(directory.path().join("translator/items.csv")).unwrap(),
            "Key,Id,English(en),French(fr)\n"
        );
        let loc: Value =
            serde_json::from_slice(&fs::read(directory.path().join("loc.json")).unwrap()).unwrap();
        assert_eq!(loc[0]["futureSetting"]["kept"], true);
        assert_eq!(loc[1]["key"], "items");
        assert_eq!(loc[1]["output"], "final/items.csv");
        assert_eq!(loc[1]["istranslator"], true);
        assert_eq!(loc[1]["stylize"], true);
        assert_eq!(loc[1]["linkable"]["idSource"], "id");
        assert!(Path::new(&result.loc_backup).is_file());
        assert!(Workspace::load(directory.path()).is_ok());
    }

    #[test]
    fn creates_table_in_canonical_loc_envelope_and_preserves_root_fields() {
        let (directory, _) = workspace_fixture();
        fs::write(
            directory.path().join("loc.json"),
            r#"{
                "dynamicAnalyzer":"Studio.Project.Generator",
                "futureRoot":{"kept":true},
                "tables":[{
                    "key":"existing",
                    "path":"translator/existing.csv",
                    "output":"final/existing.csv",
                    "istranslator":true,
                    "futureSetting":{"kept":true}
                }]
            }"#,
        )
        .unwrap();
        let workspace = Workspace::load(directory.path()).unwrap();

        create_table(
            &workspace,
            request(CreateTableKind::Translator, "items", "translator/items.csv"),
        )
        .unwrap();

        let loc: Value =
            serde_json::from_slice(&fs::read(directory.path().join("loc.json")).unwrap()).unwrap();
        assert_eq!(loc["dynamicAnalyzer"], "Studio.Project.Generator");
        assert_eq!(loc["futureRoot"]["kept"], true);
        assert_eq!(loc["tables"][0]["futureSetting"]["kept"], true);
        assert_eq!(loc["tables"][1]["key"], "items");
        assert!(Workspace::load(directory.path()).is_ok());
    }

    #[test]
    fn creates_format_csv_with_link_source() {
        let (directory, workspace) = workspace_fixture();
        let mut input = request(CreateTableKind::Format, "items", "format/items.csv");
        input.output = "final/items.csv".to_string();
        input.link_source = Some(LinkSourceMetadata {
            element_type: "item".to_string(),
            id_pattern: r"^Item(?P<id>[0-9]+)_name$".to_string(),
        });

        create_table(&workspace, input).unwrap();

        assert_eq!(
            fs::read_to_string(directory.path().join("format/items.csv")).unwrap(),
            "Key,Format\n"
        );
        let loc: Value =
            serde_json::from_slice(&fs::read(directory.path().join("loc.json")).unwrap()).unwrap();
        assert!(loc[1].get("istranslator").is_none());
        assert_eq!(loc[1]["linkSource"]["type"], "item");
        assert!(Workspace::load(directory.path()).is_ok());
    }

    #[test]
    fn rejects_conflicts_and_unsafe_paths_without_writing() {
        let (directory, workspace) = workspace_fixture();
        fs::write(
            directory.path().join("translator/occupied.csv"),
            "Key,Id,English(en),French(fr)\n",
        )
        .unwrap();
        let cases = [
            request(
                CreateTableKind::Translator,
                "EXISTING",
                "translator/new.csv",
            ),
            request(CreateTableKind::Translator, "new", "../outside.csv"),
            request(CreateTableKind::Translator, "new", "translator/new.txt"),
            request(
                CreateTableKind::Translator,
                "new",
                "translator/existing.csv",
            ),
            request(
                CreateTableKind::Translator,
                "occupied",
                "translator/occupied.csv",
            ),
            request(
                CreateTableKind::Translator,
                "output_conflict",
                "final/existing.csv",
            ),
        ];
        let original_loc = fs::read(directory.path().join("loc.json")).unwrap();
        for input in cases {
            assert!(create_table(&workspace, input).is_err());
        }
        assert_eq!(
            fs::read(directory.path().join("loc.json")).unwrap(),
            original_loc
        );
        assert!(!directory.path().join("translator/new.csv").exists());
    }

    #[test]
    fn rejects_invalid_advanced_settings() {
        let (_directory, workspace) = workspace_fixture();
        let mut missing_style = request(
            CreateTableKind::Translator,
            "missing_style",
            "translator/missing_style.csv",
        );
        missing_style.style = "unknown".to_string();
        assert!(create_table(&workspace, missing_style).is_err());

        let mut incompatible = request(
            CreateTableKind::Format,
            "incompatible",
            "format/incompatible.csv",
        );
        incompatible.linkable = Some(LinkableMetadata {
            element_type: "item".to_string(),
            id_source: "key".to_string(),
        });
        assert!(create_table(&workspace, incompatible).is_err());

        let mut missing_capture = request(
            CreateTableKind::Format,
            "missing_capture",
            "format/missing_capture.csv",
        );
        missing_capture.link_source = Some(LinkSourceMetadata {
            element_type: "item".to_string(),
            id_pattern: r"^Item([0-9]+)$".to_string(),
        });
        assert!(create_table(&workspace, missing_capture).is_err());
    }

    #[test]
    fn removes_new_csv_when_loc_write_fails() {
        let (directory, workspace) = workspace_fixture();
        let original_loc = fs::read(directory.path().join("loc.json")).unwrap();
        let result = create_table_with_loc_writer(
            &workspace,
            request(CreateTableKind::Translator, "items", "translator/items.csv"),
            |_path, _bytes| message("injected loc.json failure"),
        );

        assert!(result.is_err());
        assert!(!directory.path().join("translator/items.csv").exists());
        assert_eq!(
            fs::read(directory.path().join("loc.json")).unwrap(),
            original_loc
        );
    }

    #[test]
    fn normalizes_windows_separators() {
        let (_directory, workspace) = workspace_fixture();
        let input = request(
            CreateTableKind::Translator,
            "items",
            r"translator\items.csv",
        );
        let normalized = normalize_and_validate(&workspace, input).unwrap();
        assert_eq!(normalized.path, "translator/items.csv");
    }

    #[test]
    fn empty_optional_fields_are_omitted() {
        let (_directory, workspace) = workspace_fixture();
        let input = normalize_and_validate(
            &workspace,
            request(CreateTableKind::Format, "items", "format/items.csv"),
        )
        .unwrap();
        let value = request_json(&input);
        let object: BTreeMap<String, Value> = serde_json::from_value(value).unwrap();
        assert_eq!(
            object.keys().cloned().collect::<Vec<_>>(),
            vec!["key", "path"]
        );
    }

    #[test]
    fn accepts_the_desktop_payload_without_legacy_fields() {
        let input: CreateTableRequest = serde_json::from_value(serde_json::json!({
            "kind": "translator",
            "key": "items",
            "path": "translator/items.csv",
            "output": "",
            "style": "",
            "linkable": null,
            "linkSource": null
        }))
        .unwrap();

        assert_eq!(input.kind, CreateTableKind::Translator);
        assert!(!input.stylize);
        assert!(input.keyword.is_empty());
        assert!(input.output.is_empty());
    }

    #[test]
    fn creates_table_when_loc_json_has_utf8_bom() {
        let (directory, _) = workspace_fixture();
        let loc_path = directory.path().join("loc.json");
        let loc = fs::read(&loc_path).unwrap();
        let mut bom_prefixed = vec![0xef, 0xbb, 0xbf];
        bom_prefixed.extend(loc);
        fs::write(&loc_path, bom_prefixed).unwrap();
        let workspace = Workspace::load(directory.path()).unwrap();

        create_table(
            &workspace,
            request(CreateTableKind::Translator, "items", "translator/items.csv"),
        )
        .unwrap();

        let saved: Value = serde_json::from_slice(&fs::read(loc_path).unwrap()).unwrap();
        assert_eq!(saved[1]["key"], "items");
    }
}
