use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}
/// The demo workspace: GabKit-clean, so validate and generate succeed.
fn demo_fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example/gabkit-demo"),
        temp.path(),
    );
    temp
}

fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example/6p08"),
        temp.path(),
    );
    temp
}
fn run(root: &Path, args: &[&str], code: i32) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_lokate"))
        .arg("--workspace")
        .arg(root)
        .arg("--json")
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(code),
        "{args:?}: stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("stdout must contain exactly one JSON value")
}
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, files);
            } else {
                files.insert(
                    path.strip_prefix(root).unwrap().to_owned(),
                    fs::read(path).unwrap(),
                );
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(root, root, &mut files);
    files
}
fn assert_unchanged(root: &Path, before: &BTreeMap<PathBuf, Vec<u8>>) {
    let after = snapshot(root);
    let changed: Vec<_> = before
        .keys()
        .chain(after.keys())
        .filter(|path| before.get(*path) != after.get(*path))
        .collect();
    assert!(changed.is_empty(), "Workspace files changed: {changed:?}");
}
#[test]
fn validates_generates_and_checks_without_writes() {
    let temp = demo_fixture();
    let root = temp.path();
    let report = run(root, &["validate"], 0);
    assert!(report["diagnostics"].is_array());
    let generated = run(root, &["generate"], 0);
    assert!(!generated["generated_files"].as_array().unwrap().is_empty());
    assert_eq!(
        generated.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["generated_files", "warnings"]
    );
    let checked = run(root, &["generate", "--check"], 0);
    assert!(checked.get("stale_files").is_none());
    for file in generated["generated_files"].as_array().unwrap() {
        assert!(root.join(file["path"].as_str().unwrap()).is_file());
    }
    let before = snapshot(root);
    run(root, &["generate", "--check"], 0);
    assert_unchanged(root, &before);
    let canonical_root = fs::canonicalize(root).unwrap();
    let output_path = Path::new(generated["generated_files"][0]["path"].as_str().unwrap())
        .strip_prefix(&canonical_root)
        .unwrap()
        .to_str()
        .unwrap();
    fs::write(root.join(output_path), "stale").unwrap();
    let before = snapshot(root);
    let check = run(root, &["generate", "--check"], 1);
    assert!(check["differing_files"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| Path::new(p.as_str().unwrap()) == Path::new(output_path)));
    assert_unchanged(root, &before);
    fs::remove_file(root.join(output_path)).unwrap();
    let before = snapshot(root);
    let check = run(root, &["generate", "--check"], 1);
    assert!(check["missing_files"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| Path::new(p.as_str().unwrap()) == Path::new(output_path)));
    assert_unchanged(root, &before);
}
#[test]
fn canonical_path_and_row_queries() {
    let temp = fixture();
    let root = temp.path();
    let path = run(root, &["path", "general"], 0);
    assert!(Path::new(path.as_str().unwrap()).ends_with(Path::new("translator/UITranslator.csv")));
    let rows = run(root, &["rows", "general"], 0);
    let key = rows[0]["key"].as_str().unwrap();
    assert_eq!(run(root, &["get", "general", key], 0)["key"], key);
    run(root, &["preview", "general", key, "English(en)"], 0);
    run(root, &["stale"], 0);
    edit_csv(
        &root.join("translator/UITranslator.csv"),
        "English(en)",
        "Edited outside Lokate",
    );
    assert_eq!(
        run(root, &["get", "general", key], 0)["values"]["English(en)"],
        "Edited outside Lokate"
    );
    assert!(run(root, &["get", "general", "__missing__"], 2)["error"].is_string());
    assert!(run(root, &["--not-a-flag"], 2)["error"].is_string());
}

#[test]
fn package_preview_rejects_stale_sources_and_unknown_keys() {
    let temp = fixture();
    let root = temp.path();
    let package = tempfile::tempdir().unwrap();
    let package_arg = package.path().to_str().unwrap();
    run(
        root,
        &[
            "package",
            "export",
            "general",
            "Vietnamese (Vietnam)(vi-VN)",
            package_arg,
        ],
        0,
    );
    edit_csv(
        &root.join("translator/UITranslator.csv"),
        "English(en)",
        "Source changed after export",
    );
    let before = snapshot(root);
    assert!(
        !run(root, &["package", "preview", package_arg], 1)["stale_sources"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_unchanged(root, &before);
    edit_csv(
        &package.path().join("translate.csv"),
        "Key",
        "__unknown_key__",
    );
    assert!(
        !run(root, &["package", "preview", package_arg], 1)["unknown_keys"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_unchanged(root, &before);
}

fn edit_csv(path: &Path, column: &str, value: &str) -> String {
    let mut reader = csv::Reader::from_path(path).unwrap();
    let header = reader.headers().unwrap().clone();
    let index = header.iter().position(|h| h == column).unwrap();
    let mut records: Vec<Vec<String>> = reader
        .records()
        .map(|r| r.unwrap().iter().map(str::to_owned).collect())
        .collect();
    records[0][index] = value.to_string();
    let key = records[0][header.iter().position(|h| h == "Key").unwrap()].clone();
    let mut writer = csv::Writer::from_path(path).unwrap();
    writer.write_record(&header).unwrap();
    for record in records {
        writer.write_record(record).unwrap();
    }
    writer.flush().unwrap();
    key
}

#[test]
fn validation_errors_block_generation_and_human_force_reports_warnings() {
    let temp = fixture();
    let root = temp.path();
    edit_csv(
        &root.join("translator/UITranslator.csv"),
        "English(en)",
        "{__missing_table__#key}",
    );
    let before = snapshot(root);
    let report = run(root, &["validate"], 1);
    assert!(report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["severity"] == "error"));
    run(root, &["generate"], 1);
    assert_unchanged(root, &before);
    run(root, &["generate", "--check"], 1);
    assert_unchanged(root, &before);
    assert!(
        !run(root, &["generate", "--ignore-errors"], 0)["generated_files"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let output = Command::new(env!("CARGO_BIN_EXE_lokate"))
        .arg("--workspace")
        .arg(root)
        .args(["generate", "--ignore-errors"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let human = String::from_utf8(output.stdout).unwrap();
    assert!(human.contains("Generated "));
    assert!(
        human.contains("__missing_table__"),
        "Forced output omitted diagnostic: {human}"
    );
}

#[test]
fn check_and_ignore_errors_are_usage_errors_before_workspace_loading() {
    let temp = fixture();
    let before = snapshot(temp.path());
    for root in [
        temp.path().to_owned(),
        temp.path().join("missing-workspace"),
    ] {
        let result = run(&root, &["generate", "--check", "--ignore-errors"], 2);
        let error = result["error"].as_str().unwrap();
        assert!(error.contains("--check") && error.contains("--ignore-errors"));
    }
    assert_unchanged(temp.path(), &before);
}

#[test]
fn locks_refuse_writes_allow_reads_and_unlock_with_explicit_override() {
    let temp = demo_fixture();
    let root = temp.path();
    let lock = lokate_app::WorkspaceLock::acquire(root, "desktop-test").unwrap();
    let before = snapshot(root);
    let error = run(root, &["generate"], 2);
    assert!(error["error"].as_str().unwrap().contains("desktop-test"));
    run(root, &["validate"], 0);
    run(root, &["undo", "--history"], 0);
    run(root, &["unlock"], 2);
    assert_unchanged(root, &before);
    let removed = run(root, &["unlock", "--force"], 0);
    assert_eq!(removed["frontend"], "desktop-test");
    assert!(!root.join(".lokate/cache/lock").exists());
    drop(lock);
    assert!(run(root, &["unlock"], 0).is_null());
    fs::write(root.join(".lokate/cache/lock"), serde_json::to_vec(&serde_json::json!({"pid": 1,"frontend":"expired-test","timestamp":"2000-01-01T00:00:00Z"})).unwrap()).unwrap();
    let removed = run(root, &["unlock"], 0);
    assert_eq!(removed["stale"], true);
    assert_eq!(removed["frontend"], "expired-test");
}

#[test]
fn separate_cli_processes_share_desktop_undo_redo_and_history() {
    let temp = fixture();
    let root = temp.path();
    let rows = run(root, &["rows", "general"], 0);
    let key = rows[0]["key"].as_str().unwrap();
    let original = run(root, &["get", "general", key], 0)["values"]["English(en)"].clone();
    let state = lokate_app::WorkspaceSessionStore::with_frontend("desktop");
    lokate_app::update_translator_cell(
        &state,
        root.display().to_string(),
        "general".into(),
        key.into(),
        key.into(),
        rows[0]["id"].as_str().unwrap().into(),
        "English(en)".into(),
        "Persistent desktop edit".into(),
    )
    .unwrap();
    drop(state);
    let history = run(root, &["undo", "--history"], 0);
    assert_eq!(history["items"][0]["state"], "undoable");
    assert!(history["items"][0]["transaction"]["origin"]
        .as_str()
        .unwrap()
        .contains("desktop"));
    let undone = run(root, &["undo"], 0);
    assert_eq!(undone["action"], "undo");
    assert_eq!(
        run(root, &["get", "general", key], 0)["values"]["English(en)"],
        original
    );
    assert_eq!(
        run(root, &["undo", "--history"], 0)["items"][0]["state"],
        "redoable"
    );
    let redone = run(root, &["redo"], 0);
    assert_eq!(redone["action"], "redo");
    assert_eq!(
        run(root, &["get", "general", key], 0)["values"]["English(en)"],
        "Persistent desktop edit"
    );
    assert_eq!(
        run(root, &["undo", "--history"], 0)["items"][0]["state"],
        "undoable"
    );
}

#[test]
fn cli_row_mutations_are_undoable_by_desktop() {
    let temp = fixture();
    let root = temp.path();
    let rows = run(root, &["rows", "general"], 0);
    let key = rows[0]["key"].as_str().unwrap();
    let original = run(root, &["get", "general", key], 0)["values"]["English(en)"].clone();
    let input = serde_json::json!({"table":"general","key":key,"language":"English(en)","value":"CLI-origin edit"}).to_string();
    run(root, &["row", "set", "--input-json", &input], 0);
    let history = run(root, &["undo", "--history"], 0);
    assert!(history["items"][0]["transaction"]["origin"]
        .as_str()
        .unwrap()
        .contains("cli"));
    let state = lokate_app::WorkspaceSessionStore::with_frontend("desktop");
    lokate_app::undo_last(&state, root.display().to_string()).unwrap();
    assert_eq!(
        run(root, &["get", "general", key], 0)["values"]["English(en)"],
        original
    );
    let input = serde_json::json!({"table":"general","key":"__cli_new","language":"English(en)","value":"Created by CLI"}).to_string();
    run(root, &["row", "create", "--input-json", &input], 0);
    run(
        root,
        &["row", "duplicate", "general", "__cli_new", "__cli_copy"],
        0,
    );
    assert_eq!(
        run(root, &["get", "general", "__cli_copy"], 0)["values"]["English(en)"],
        "Created by CLI"
    );
    run(root, &["row", "delete", "general", "__cli_copy"], 0);
    run(root, &["get", "general", "__cli_copy"], 2);
    let workspace = lokate_core::Workspace::load(root).unwrap();
    let format_table = workspace
        .tables
        .values()
        .find(|table| !table.is_translator && !table.is_resource)
        .unwrap()
        .key
        .clone();
    let input =
        serde_json::json!({"table":format_table,"key":"__cli_format","value":"Initial format"})
            .to_string();
    run(root, &["row", "create-format", "--input-json", &input], 0);
    let input =
        serde_json::json!({"table":format_table,"key":"__cli_format","value":"Updated format"})
            .to_string();
    run(root, &["row", "set-format", "--input-json", &input], 0);
    assert_eq!(
        run(root, &["get", &format_table, "__cli_format"], 0)["format"],
        "Updated format"
    );
}

#[test]
fn structured_local_operations_round_trip() {
    let temp = fixture();
    let root = temp.path();
    let input_file = tempfile::NamedTempFile::new().unwrap();
    fs::write(
        input_file.path(),
        r#"{"terms":[{"source":"CLI term","meaning":"CLI meaning"}]}"#,
    )
    .unwrap();
    let argument = format!("@{}", input_file.path().display());
    run(root, &["glossary", "save", "--input-json", &argument], 0);
    assert_eq!(
        run(root, &["glossary", "get"], 0)["terms"][0]["meaning"],
        "CLI meaning"
    );
    run(
        root,
        &["game-context", "save", "--input-json", "\"CLI context\""],
        0,
    );
    assert_eq!(run(root, &["game-context", "get"], 0), "CLI context");
    let rows = run(root, &["rows", "general"], 0);
    let key = rows[0]["key"].as_str().unwrap();
    let workflow = serde_json::json!({"table":"general","key":key,"language":"English(en)","status":"Done","comment":"CLI review","context":"","screenshot":"","updated_at":""}).to_string();
    run(root, &["workflow", "set", "--input-json", &workflow], 0);
    assert_eq!(
        run(root, &["workflow", "get", "general", key, "English(en)"], 0)["comment"],
        "CLI review"
    );
    let styles = run(root, &["style", "get"], 0);
    run(
        root,
        &["style", "save", "--input-json", &styles.to_string()],
        0,
    );
    assert_eq!(run(root, &["style", "get"], 0), styles);
    let files = run(root, &["json", "list"], 0);
    let file = &files[0];
    run(
        root,
        &[
            "json",
            "save",
            file["key"].as_str().unwrap(),
            "--input-json",
            &file["value"].to_string(),
        ],
        0,
    );
    run(root, &["refs", "report"], 0);
    run(root, &["refs", "key", "general", key], 0);
    let aliases = run(root, &["refs", "aliases"], 0);
    run(
        root,
        &["refs", "save-aliases", "--input-json", &aliases.to_string()],
        0,
    );
    assert_eq!(run(root, &["refs", "aliases"], 0), aliases);
    run(root, &["history", "init"], 0);
    run(root, &["history", "key", "general", key], 0);
    run(root, &["release", "create", "99.0.1"], 0);
    run(root, &["release", "list"], 0);
    run(root, &["release", "diff", "99.0.1"], 0);
    run(root, &["changes", "summary"], 0);
    run(
        root,
        &[
            "changes",
            "reconcile",
            "--mode",
            "mark_current",
            "--input-json",
            &serde_json::json!([{"table":"general","key":key,"language":"French(fr)"}]).to_string(),
        ],
        0,
    );
    run(
        root,
        &[
            "changes",
            "rows",
            "--input-json",
            &serde_json::json!([{"table":"general","key":key}]).to_string(),
        ],
        0,
    );
    run(root, &["ai", "context", "general", key, "French(fr)"], 0);
    run(root, &["ai", "prompt", "general", key, "French(fr)"], 0);
    run(root, &["ai", "drafts"], 0);
    run(root, &["style", "save", "--input-json", "invalid JSON"], 2);
}

#[test]
fn ai_network_commands_require_environment_key() {
    let temp = fixture();
    let root = temp.path();
    let rows = run(root, &["rows", "general"], 0);
    let key = rows[0]["key"].as_str().unwrap();
    let batch =
        serde_json::json!([{"table":"general","key":key,"language":"French(fr)"}]).to_string();
    for args in [
        vec!["ai", "suggest", "general", key, "French(fr)"],
        vec!["ai", "batch", "--input-json", &batch],
        vec!["glossary", "generate", "--input-json", r#"{"terms":[]}"#],
        vec!["glossary", "translate", "--input-json", r#"{"terms":[]}"#],
        vec!["game-context", "generate", "--input-json", "{}"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_lokate"))
            .env_remove("OPENAI_API_KEY")
            .arg("--workspace")
            .arg(root)
            .arg("--json")
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let result: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(
            result["error"].as_str().unwrap().contains("OPENAI_API_KEY"),
            "{args:?}: {result}"
        );
    }
}

#[test]
fn reference_catalogs_and_api_models_are_headless() {
    let temp = fixture();
    let root = temp.path();
    let items = run(
        root,
        &["refs", "complete", "--query", "general", "--limit", "3"],
        0,
    );
    assert!(!items.as_array().unwrap().is_empty());
    assert!(items.as_array().unwrap().len() <= 3);
    assert!(run(root, &["refs", "sprites"], 0).is_array());
    fs::create_dir_all(root.join(".lokate/ai")).unwrap();
    fs::write(
        root.join(".lokate/ai/local_settings.json"),
        r#"{"ai_provider":"chatgpt_subscription"}"#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lokate"))
        .env("LOKATE_CODEX_BIN", root.join("missing-codex.exe"))
        .env_remove("OPENAI_API_KEY")
        .arg("--workspace")
        .arg(root)
        .args(["--json", "ai", "models"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let models: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(models["provider"], "openai_api");
    assert!(!models["models"].as_array().unwrap().is_empty());
}

#[test]
fn malformed_glossary_and_styles_do_not_overwrite_saved_data() {
    let temp = fixture();
    let root = temp.path();
    run(
        root,
        &[
            "glossary",
            "save",
            "--input-json",
            r#"{"terms":[{"source":"keep me","meaning":"retain"}]}"#,
        ],
        0,
    );
    run(
        root,
        &[
            "style",
            "save",
            "--input-json",
            r##"{"strong":{"color":"#ffffff","start":"<b>","end":"</b>"}}"##,
        ],
        0,
    );
    let before = snapshot(root);
    for input in [
        r#"{"term":[]}"#,
        "{}",
        r#"{"terms":[{"source":"keep me","meanng":"typo"}]}"#,
    ] {
        for action in ["save", "generate", "translate"] {
            assert!(
                run(root, &["glossary", action, "--input-json", input], 2)["error"].is_string()
            );
            assert_unchanged(root, &before);
        }
        let nested = format!(r#"{{"glossary":{input}}}"#);
        assert!(run(
            root,
            &["game-context", "generate", "--input-json", &nested],
            2
        )["error"]
            .is_string());
        assert_unchanged(root, &before);
    }
    run(
        root,
        &[
            "style",
            "save",
            "--input-json",
            r#"{"strong":{"colour":"red"}}"#,
        ],
        2,
    );
    assert_unchanged(root, &before);
    run(
        root,
        &["glossary", "save", "--input-json", r#"{"terms":[]}"#],
        0,
    );
    assert_eq!(
        run(root, &["glossary", "get"], 0)["terms"],
        serde_json::json!([])
    );
    run(
        root,
        &["style", "save", "--input-json", r#"{"strong":{}}"#],
        0,
    );
    assert_eq!(run(root, &["style", "get"], 0)["strong"]["color"], "");
    run(root, &["style", "save", "--input-json", "{}"], 0);
    assert_eq!(run(root, &["style", "get"], 0), serde_json::json!({}));
}

#[test]
fn package_round_trip_and_conflict_checks() {
    let temp = fixture();
    let root = temp.path();
    let packages = tempfile::tempdir().unwrap();
    let package = packages.path().join("passing");
    let package_arg = package.to_str().unwrap();
    run(
        root,
        &[
            "package",
            "export",
            "general",
            "Vietnamese (Vietnam)(vi-VN)",
            package_arg,
        ],
        0,
    );
    let key = edit_csv(
        &package.join("translate.csv"),
        "TargetLanguage",
        "CLI translated value",
    );
    let before = snapshot(root);
    assert_eq!(
        run(root, &["package", "preview", package_arg], 0)["changed_rows"],
        1
    );
    assert_unchanged(root, &before);
    assert_eq!(
        run(root, &["package", "import", package_arg], 0)["updated_rows"],
        1
    );
    assert_eq!(
        run(root, &["get", "general", &key], 0)["values"]["Vietnamese (Vietnam)(vi-VN)"],
        "CLI translated value"
    );
    let bad = packages.path().join("conflicting");
    let bad_arg = bad.to_str().unwrap();
    run(
        root,
        &[
            "package",
            "export",
            "general",
            "Vietnamese (Vietnam)(vi-VN)",
            bad_arg,
        ],
        0,
    );
    edit_csv(
        &bad.join("translate.csv"),
        "TargetLanguage",
        "Conflicting package value",
    );
    edit_csv(
        &root.join("translator/UITranslator.csv"),
        "Vietnamese (Vietnam)(vi-VN)",
        "Concurrent local value",
    );
    let before = snapshot(root);
    assert!(
        !run(root, &["package", "preview", bad_arg], 1)["target_conflicts"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    run(root, &["package", "import", bad_arg], 1);
    assert_unchanged(root, &before);
    // Re-export the passing package after the local edit so only one package conflicts.
    run(
        root,
        &[
            "package",
            "export",
            "general",
            "Vietnamese (Vietnam)(vi-VN)",
            package_arg,
        ],
        0,
    );
    edit_csv(
        &package.join("translate.csv"),
        "TargetLanguage",
        "Merged translation",
    );
    let merged = run(
        root,
        &["package", "merge", packages.path().to_str().unwrap()],
        1,
    );
    assert_eq!(merged["imported"].as_array().unwrap().len(), 1);
    assert_eq!(merged["skipped"].as_array().unwrap().len(), 1);
}

#[test]
fn generate_check_reports_gabkit_output_drift() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example/gabkit-demo"),
        root,
    );
    fs::remove_dir_all(root.join("gabkit")).unwrap();
    let missing = run(root, &["generate", "--check"], 1);
    let missing_files = missing["missing_files"].as_array().unwrap();
    assert!(missing_files.iter().any(|file| file == "gabkit/UI.csv"));
    run(root, &["generate"], 0);
    assert_eq!(run(root, &["generate", "--check"], 0)["current"], true);

    let ui = root.join("gabkit/UI.csv");
    let mut text = fs::read_to_string(&ui).unwrap();
    text.push_str("extra,x,x,x\n");
    fs::write(&ui, text).unwrap();
    fs::remove_file(root.join("gabkit/styles.json")).unwrap();
    let drift = run(root, &["generate", "--check"], 1);
    assert_eq!(
        drift["differing_files"],
        serde_json::json!(["gabkit/UI.csv"])
    );
    assert_eq!(
        drift["missing_files"],
        serde_json::json!(["gabkit/styles.json"])
    );

    let bad = fs::read_to_string(root.join("translator/UITranslator.csv")).unwrap()
        + "bad,,a <u>b</u>,a <u>b</u>,a <u>b</u>,\n";
    fs::write(root.join("translator/UITranslator.csv"), bad).unwrap();
    let blocked = run(root, &["validate"], 1);
    assert!(blocked["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["code"] == "gabkit_unsupported_tag" && d["key"] == "bad"));
    run(root, &["generate", "--check"], 1);
}

#[test]
fn generate_check_reports_stale_gabkit_table_files_and_generate_removes_them() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example/gabkit-demo"),
        root,
    );
    run(root, &["generate"], 0);
    assert_eq!(run(root, &["generate", "--check"], 0)["current"], true);

    // Table ui is renamed to Menu: UI.csv is listed by the last run but no longer produced.
    let loc = fs::read_to_string(root.join("loc.json"))
        .unwrap()
        .replace("\"export\": \"UI\"", "\"export\": \"Menu\"");
    fs::write(root.join("loc.json"), loc).unwrap();
    fs::write(root.join("gabkit/mine.csv"), "hand made").unwrap();
    let drift = run(root, &["generate", "--check"], 1);
    assert_eq!(drift["stale_files"], serde_json::json!(["gabkit/UI.csv"]));
    assert_eq!(drift["current"], false);
    assert!(
        root.join("gabkit/UI.csv").exists(),
        "--check must not delete"
    );

    let generated = run(root, &["generate"], 0);
    assert!(!root.join("gabkit/UI.csv").exists());
    assert!(root.join("gabkit/Menu.csv").exists());
    assert!(root.join("gabkit/mine.csv").exists());
    assert!(generated["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w == "gabkit_stale_removed: gabkit/UI.csv"));
    let after = run(root, &["generate", "--check"], 0);
    assert_eq!(after["current"], true);
    assert!(after.get("stale_files").is_none());
}

#[test]
fn generate_check_reports_a_stale_links_file() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example/gabkit-demo"),
        root,
    );
    run(root, &["generate"], 0);
    let mut loc: Value = serde_json::from_slice(&fs::read(root.join("loc.json")).unwrap()).unwrap();
    for table in loc["tables"].as_array_mut().unwrap() {
        if table["key"] == "ItemLocalize" {
            table.as_object_mut().unwrap().remove("linkSource");
        }
    }
    fs::write(
        root.join("loc.json"),
        serde_json::to_vec_pretty(&loc).unwrap(),
    )
    .unwrap();
    let drift = run(root, &["generate", "--check"], 1);
    assert_eq!(
        drift["stale_files"],
        serde_json::json!(["gabkit/Item.links.json"])
    );
    assert!(root.join("gabkit/Item.links.json").exists());
    run(root, &["generate"], 0);
    assert!(!root.join("gabkit/Item.links.json").exists());
    run(root, &["generate", "--check"], 0);
}
