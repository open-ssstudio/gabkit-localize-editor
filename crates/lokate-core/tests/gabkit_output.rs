//! GabKit output mode: Unity outputs stay byte-identical, the demo workspace matches its
//! committed GabKit files, and validation names each bad cell.

use lokate_core::{generate_workspace, validate_workspace, Diagnostic, Severity, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../example")
        .join(name)
}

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

/// Copies an example and sets (Some) or removes (None) `gabkit` in its `loc.json`.
fn workspace_copy(name: &str, gabkit_output: Option<&str>) -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    copy_dir(&example(name), temp.path());
    let _ = fs::remove_dir_all(temp.path().join("gabkit"));
    let _ = fs::remove_dir_all(temp.path().join(".lokate"));
    let loc_path = temp.path().join("loc.json");
    let bytes = fs::read(&loc_path).unwrap();
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let mut loc: Value = serde_json::from_slice(bytes).unwrap();
    match gabkit_output {
        Some(output) => {
            if loc.is_array() {
                loc = json!({ "tables": loc });
            }
            loc["gabkit"] = json!({ "output": output });
        }
        None => {
            if let Some(object) = loc.as_object_mut() {
                object.remove("gabkit");
            }
        }
    }
    fs::write(&loc_path, serde_json::to_vec_pretty(&loc).unwrap()).unwrap();
    temp
}

fn files(root: &Path, skip: &[&str]) -> BTreeMap<String, Vec<u8>> {
    fn visit(root: &Path, dir: &Path, skip: &[&str], out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if skip.contains(&relative.as_str()) {
                continue;
            }
            if path.is_dir() {
                visit(root, &path, skip, out);
            } else {
                out.insert(relative, fs::read(path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    visit(root, root, skip, &mut out);
    out
}

fn generate(root: &Path, ignore_errors: bool) {
    let workspace = Workspace::load(root).unwrap();
    generate_workspace(&workspace, ignore_errors).unwrap();
}

#[test]
fn unity_outputs_are_identical_with_and_without_gabkit() {
    for name in ["6p05", "6p08", "gabkit-demo"] {
        let without = workspace_copy(name, None);
        let with = workspace_copy(name, Some("gabkit"));
        generate(without.path(), true);
        generate(with.path(), true);
        let skip = ["loc.json", "gabkit", ".lokate"];
        let before = files(without.path(), &skip);
        let mut after = files(with.path(), &skip);
        let gabkit_files = after
            .keys()
            .filter(|path| path.starts_with("gabkit/"))
            .cloned()
            .collect::<Vec<_>>();
        for path in &gabkit_files {
            after.remove(path);
        }
        assert!(
            before.keys().any(|path| path.starts_with("final/")),
            "{name}: expected Unity outputs"
        );
        assert_eq!(
            before.keys().collect::<Vec<_>>(),
            after.keys().collect::<Vec<_>>(),
            "{name}"
        );
        for (path, bytes) in &before {
            assert!(
                bytes == &after[path],
                "{name}: {path} differs with GabKit mode on"
            );
        }
        assert!(
            files(without.path(), &[])
                .keys()
                .all(|path| !path.starts_with("gabkit/")),
            "{name}: GabKit files written while the mode is off"
        );
        assert!(with.path().join("gabkit/languages.json").exists(), "{name}");
        assert!(with.path().join("gabkit/styles.json").exists(), "{name}");
    }
}

#[test]
fn gabkit_validation_adds_nothing_while_the_mode_is_off() {
    let without = workspace_copy("6p08", None);
    let report = validate_workspace(&Workspace::load(without.path()).unwrap());
    assert!(report
        .diagnostics
        .iter()
        .all(|diagnostic| !diagnostic.code.starts_with("gabkit_")));
}

fn normalize(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn demo_workspace_matches_its_committed_gabkit_output() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let generated = files(&temp.path().join("gabkit"), &[]);
    let committed = files(&example("gabkit-demo").join("gabkit"), &[]);
    assert_eq!(
        generated.keys().collect::<Vec<_>>(),
        committed.keys().collect::<Vec<_>>()
    );
    for (path, bytes) in &generated {
        assert_eq!(
            normalize(bytes),
            normalize(&committed[path]),
            "{path} differs from example/gabkit-demo/gabkit; run `lokate --workspace example/gabkit-demo generate` and review"
        );
    }
}

#[test]
fn demo_cells_cover_the_conversion_rules() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let mut reader = csv::Reader::from_path(temp.path().join("gabkit/UI.csv")).unwrap();
    let rows = reader
        .records()
        .map(|record| {
            let record = record.unwrap();
            (
                record[0].to_string(),
                record
                    .iter()
                    .skip(1)
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(rows["title"][0], "Hero <style=hot>Guild</style>");
    assert_eq!(rows["shout"][0], "LEVEL UP! <icon=icon_gold/>");
    assert_eq!(rows["two_lines"][0], "First line\nSecond line");
    assert_eq!(rows["fine_print"][0], "Keep {0} HP \\< 50 \\\\ safe");
    assert_eq!(rows["directive"][0], "[[prediction:slot]] Tap <b>here</b>");
    // A source `\<`, `\{` or `\\` is already the GabKit escape; other text is unchanged.
    assert_eq!(
        rows["escapes"][0],
        "Type \\<b> then \\{ here, path C:\\\\dir"
    );
    // TMP colour shorthand closes with </color>.
    assert_eq!(rows["tint"][2], "<color=#c0392b>Rouge</color> alerte");
    // Missing translation: empty cell. Empty source and translations: intentional `\e`.
    assert_eq!(
        rows["untranslated"],
        ["Not translated yet", "", "Pas encore traduit"]
    );
    assert_eq!(rows["blank"], ["\\e", "\\e", "\\e"]);
}

fn errors(root: &Path) -> Vec<Diagnostic> {
    validate_workspace(&Workspace::load(root).unwrap())
        .diagnostics
        .into_iter()
        .filter(|diagnostic| diagnostic.severity == Severity::Error)
        .collect()
}

fn append_ui_rows(root: &Path, rows: &str) {
    let path = root.join("translator/UITranslator.csv");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str(rows);
    fs::write(path, text).unwrap();
}

#[test]
fn validation_reports_each_unsupported_cell_with_a_code_and_location() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    assert!(errors(temp.path()).is_empty());
    append_ui_rows(
        temp.path(),
        "bad_tag,,a <u>b</u>,a <u>b</u>,a <u>b</u>,\n\
         bad_nesting,,<b>open,<b>open,<b>open</b>,\n\
         bad_style,,<style.nope>x</style>,<style.nope>x</style>,<style.nope>x</style>,\n\
         bad_args,,{a}{b}{c}{d}{e}{f}{g}{h}{i}{j}{k},{a}{b}{c}{d}{e}{f}{g}{h}{i}{j}{k},{a}{b}{c}{d}{e}{f}{g}{h}{i}{j}{k},\n\
         bad_size,,<size=12>x</size>,<size=12>x</size>,<size=12>x</size>,\n\
         bad_sprite,,<sprite=3>,<sprite=3>,<sprite=3>,\n",
    );
    let found = errors(temp.path());
    let at = |code: &str, key: &str| {
        found
            .iter()
            .filter(|d| d.code == code && d.key.as_deref() == Some(key))
            .collect::<Vec<_>>()
    };
    let unsupported = at("gabkit_unsupported_tag", "bad_tag");
    assert_eq!(
        unsupported.len(),
        6,
        "<u> and </u> in three languages: {found:#?}"
    );
    assert!(unsupported.iter().all(|d| d.table.as_deref() == Some("ui")));
    assert!(unsupported
        .iter()
        .any(|d| d.language.as_deref() == Some("French(fr)")));
    assert!(unsupported[0].message.contains("<u>"));
    // English and Vietnamese never close <b>; French does.
    assert_eq!(at("gabkit_unbalanced_tag", "bad_nesting").len(), 2);
    let unknown = at("gabkit_unknown_style", "bad_style");
    assert_eq!(unknown.len(), 3);
    assert!(unknown[0].message.contains("nope"));
    assert_eq!(at("gabkit_argument_index", "bad_args").len(), 3);
    assert_eq!(at("gabkit_invalid_tag", "bad_size").len(), 3);
    assert_eq!(at("gabkit_unsupported_tag", "bad_sprite").len(), 3);
    // Nothing else in the workspace is flagged.
    assert!(found
        .iter()
        .filter(|d| d.code.starts_with("gabkit_"))
        .all(|d| d.key.as_deref().is_some_and(|key| key.starts_with("bad_"))));
}

#[test]
fn gabkit_errors_block_generation_unless_ignored_and_unity_mode_is_not_affected() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    append_ui_rows(temp.path(), "bad_tag,,a <u>b</u>,a <u>b</u>,a <u>b</u>,\n");
    let workspace = Workspace::load(temp.path()).unwrap();
    assert!(generate_workspace(&workspace, false).is_err());
    let off = workspace_copy("gabkit-demo", None);
    append_ui_rows(off.path(), "bad_tag,,a <u>b</u>,a <u>b</u>,a <u>b</u>,\n");
    assert!(errors(off.path()).is_empty());
    generate(off.path(), false);
}

#[test]
fn unescaped_braces_and_bad_styles_are_reported() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    // A format row keeps `{name}` literal, which is not a GabKit argument.
    let path = temp.path().join("format/ItemFormat.csv");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("Item1003_des,Gain {amount} gold\n");
    fs::write(path, text).unwrap();
    fs::write(
        temp.path().join("style.json"),
        r##"{ "ok": { "color": "#fff", "style": "bold" }, "bad name": {}, "odd": { "color": "red", "style": "underline", "size": "12", "start": "<mark>", "end": "</mark>" } }"##,
    )
    .unwrap();
    let report = validate_workspace(&Workspace::load(temp.path()).unwrap());
    let codes = report
        .diagnostics
        .iter()
        .filter(|d| d.code.starts_with("gabkit_"))
        .map(|d| (d.severity.clone(), d.code.as_str()))
        .collect::<Vec<_>>();
    for expected in [
        (Severity::Error, "gabkit_unescaped_character"),
        (Severity::Error, "gabkit_invalid_style_name"),
        (Severity::Warning, "gabkit_style_invalid_color"),
        (Severity::Warning, "gabkit_style_unsupported_property"),
        (Severity::Warning, "gabkit_style_invalid_size"),
        (Severity::Warning, "gabkit_style_custom_markup"),
    ] {
        assert!(codes.contains(&expected), "{expected:?} in {codes:?}");
    }
    let cell = report
        .diagnostics
        .iter()
        .find(|d| d.code == "gabkit_unescaped_character")
        .unwrap();
    assert_eq!(cell.table.as_deref(), Some("itemlocalize"));
    assert_eq!(cell.key.as_deref(), Some("Item1003_des"));
}

#[test]
fn output_directory_must_stay_inside_the_workspace() {
    let temp = workspace_copy("gabkit-demo", Some("../outside"));
    let found = errors(temp.path());
    assert!(
        found.iter().any(|d| d.code == "gabkit_output_invalid"),
        "{found:#?}"
    );
    let workspace = Workspace::load(temp.path()).unwrap();
    assert!(generate_workspace(&workspace, false).is_err());
}

#[test]
fn gabkit_object_without_output_uses_the_default_directory() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    let path = temp.path().join("loc.json");
    let mut loc: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    loc["gabkit"] = json!({});
    fs::write(&path, serde_json::to_vec(&loc).unwrap()).unwrap();
    generate(temp.path(), false);
    assert!(temp.path().join("gabkit/UI.csv").exists());
}

fn write_loc(root: &Path, edit: impl FnOnce(&mut Value)) {
    let path = root.join("loc.json");
    let mut loc: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    edit(&mut loc);
    fs::write(path, serde_json::to_vec_pretty(&loc).unwrap()).unwrap();
}

/// Plants a file the user owns in `dir` (and a `languages.json` that lists it) before generating.
fn plant(root: &Path, dir: &str) -> Vec<String> {
    let dir_path = root.join(dir);
    fs::create_dir_all(&dir_path).unwrap();
    let mut planted = Vec::new();
    for (name, bytes) in [
        ("mine.csv", "Key,en\nhand,made\n"),
        ("mine.links.json", "{}"),
        ("languages.json", r#"{"version":1,"tables":["mine"]}"#),
    ] {
        let path = dir_path.join(name);
        if !path.exists() {
            fs::write(&path, bytes).unwrap();
            planted.push(format!("{dir}/{name}"));
        }
    }
    planted
}

#[test]
fn gabkit_output_must_be_a_directory_dedicated_to_lokate() {
    for dir in [
        "translator",
        "resource",
        "final",
        "format",
        "json",
        "character-set",
        ".lokate",
        ".lokate/snapshots",
        "Resource",
        "Final",
    ] {
        let temp = workspace_copy("gabkit-demo", Some(dir));
        fs::create_dir_all(temp.path().join("resource")).unwrap();
        fs::write(
            temp.path().join("resource/Hand.csv"),
            "Key,English(en)\nk,v\n",
        )
        .unwrap();
        let planted = plant(temp.path(), dir);
        let before = files(temp.path(), &["loc.json", ".lokate"]);
        let found = errors(temp.path());
        let invalid = found
            .iter()
            .find(|d| d.code == "gabkit_output_invalid")
            .unwrap_or_else(|| panic!("{dir}: {found:#?}"));
        assert!(
            invalid
                .message
                .contains("dedicated to Lokate's GabKit output"),
            "{dir}: {}",
            invalid.message
        );
        assert!(generate_workspace(&Workspace::load(temp.path()).unwrap(), false).is_err());
        generate(temp.path(), true);
        for path in &planted {
            assert!(temp.path().join(path).exists(), "{dir}: {path} was removed");
        }
        // Nothing of GabKit's is written, and no source or hand-made file changes or disappears.
        let after = files(temp.path(), &["loc.json", ".lokate"]);
        for (path, bytes) in &before {
            if path.starts_with("final/") || path.starts_with("character-set/") {
                continue; // Unity outputs, regenerated.
            }
            assert!(
                after.get(path) == Some(bytes),
                "{dir}: {path} changed or vanished"
            );
        }
        assert!(
            !after.keys().any(|path| path.ends_with("styles.json")),
            "{dir}: GabKit files were written"
        );
    }
}

#[test]
fn snapshots_survive_a_gabkit_output_aimed_at_them() {
    let temp = workspace_copy("gabkit-demo", Some(".lokate/snapshots"));
    let snapshot = temp.path().join(".lokate/snapshots/old.csv");
    fs::create_dir_all(snapshot.parent().unwrap()).unwrap();
    fs::write(&snapshot, "snapshot").unwrap();
    generate(temp.path(), true);
    assert_eq!(fs::read(&snapshot).unwrap(), b"snapshot");
}

#[test]
fn a_dedicated_subdirectory_of_a_source_directory_is_fine() {
    let temp = workspace_copy("gabkit-demo", Some("final/gabkit"));
    assert!(errors(temp.path()).is_empty());
    generate(temp.path(), false);
    assert!(temp.path().join("final/gabkit/UI.csv").exists());
}

fn listed(root: &Path) -> Vec<String> {
    let value: Value =
        serde_json::from_slice(&fs::read(root.join("gabkit/languages.json")).unwrap()).unwrap();
    value["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_renamed_tables_old_files_are_removed_and_nothing_unlisted_is() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    assert_eq!(listed(temp.path()), ["Item", "UI"]);
    assert!(temp.path().join("gabkit/Item.links.json").exists());

    fs::write(temp.path().join("gabkit/mine.csv"), "hand made").unwrap();
    fs::write(temp.path().join("gabkit/notes.txt"), "keep").unwrap();
    fs::create_dir_all(temp.path().join("gabkit/sub")).unwrap();
    fs::write(temp.path().join("gabkit/sub/Deep.csv"), "keep").unwrap();
    fs::write(temp.path().join("final/Unrelated.csv"), "keep").unwrap();
    // Rename table ui: UI.csv becomes Menu.csv.
    write_loc(temp.path(), |loc| {
        loc["tables"][0]["output"] = json!("final/MenuLocalize.csv");
    });
    generate(temp.path(), false);
    assert_eq!(listed(temp.path()), ["Item", "Menu"]);
    assert!(temp.path().join("gabkit/Menu.csv").exists());
    assert!(!temp.path().join("gabkit/UI.csv").exists());
    assert!(temp.path().join("gabkit/Item.csv").exists());
    for kept in [
        "gabkit/mine.csv",
        "gabkit/notes.txt",
        "gabkit/sub/Deep.csv",
        "final/Unrelated.csv",
    ] {
        assert!(temp.path().join(kept).exists(), "{kept} was removed");
    }
}

#[test]
fn only_exact_listed_names_are_removed_and_symlinks_are_not_followed() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let dir = temp.path().join("gabkit");
    fs::write(dir.join("Old.csv"), "old").unwrap();
    fs::write(dir.join("Old.links.json"), "{}").unwrap();
    fs::write(dir.join("old2.csv"), "unlisted, other name").unwrap();
    fs::write(dir.join("ui.csv"), "case-only listed name").unwrap();
    #[cfg(unix)]
    {
        fs::write(temp.path().join("target.txt"), "target").unwrap();
        std::os::unix::fs::symlink(temp.path().join("target.txt"), dir.join("Link.csv")).unwrap();
    }
    // A languages.json from an earlier run, with names the new run does not write.
    fs::write(
        dir.join("languages.json"),
        r#"{"version":1,"generator":"lokate","source":"en","locales":[],"tables":["Item","UI","Old","Link","../final/ItemLocalize","ui"]}"#,
    )
    .unwrap();
    generate(temp.path(), false);
    assert!(!dir.join("Old.csv").exists());
    assert!(!dir.join("Old.links.json").exists());
    assert!(dir.join("old2.csv").exists());
    assert!(
        temp.path().join("final/ItemLocalize.csv").exists(),
        "path traversal in the list"
    );
    #[cfg(unix)]
    {
        assert!(
            dir.join("Link.csv").symlink_metadata().is_ok(),
            "symlink removed"
        );
        assert_eq!(fs::read(temp.path().join("target.txt")).unwrap(), b"target");
    }
    // A listed name that differs from a new table only in case is skipped on any filesystem, and
    // the freshly written table is never the one removed.
    assert!(dir.join("ui.csv").exists());
    assert!(dir.join("UI.csv").exists());
}

#[test]
fn a_languages_file_that_is_not_gabkits_lists_nothing() {
    for body in [
        r#"{"tables":["mine"]}"#,
        r#"{"version":1}"#,
        "not json",
        r#"["mine"]"#,
    ] {
        let temp = workspace_copy("gabkit-demo", Some("gabkit"));
        fs::create_dir_all(temp.path().join("gabkit")).unwrap();
        fs::write(temp.path().join("gabkit/languages.json"), body).unwrap();
        fs::write(temp.path().join("gabkit/mine.csv"), "hand").unwrap();
        generate(temp.path(), false);
        assert!(temp.path().join("gabkit/mine.csv").exists(), "{body}");
    }
}

#[test]
fn duplicate_keys_in_loc_json_fail_as_before() {
    let duplicate = br#"[{"key":"a","key":"b","path":"p.csv"}]"#;
    let error = lokate_core::parse_loc_document(duplicate)
        .unwrap_err()
        .to_string();
    assert!(error.contains("did not match any variant"), "{error}");
    let with_gabkit =
        br#"{"gabkit":{"output":"g"},"tables":[{"key":"a","key":"b","path":"p.csv"}]}"#;
    assert!(lokate_core::parse_loc_document(with_gabkit).is_err());
}

#[test]
fn a_malformed_gabkit_value_has_a_clear_error() {
    for (value, expected) in [
        (json!(true), "loc.json gabkit must be an object"),
        (json!("gabkit"), "loc.json gabkit must be an object"),
        (json!([]), "loc.json gabkit must be an object"),
        (
            json!({ "output": 3 }),
            "gabkit.output must be a directory name string",
        ),
    ] {
        let temp = workspace_copy("gabkit-demo", Some("gabkit"));
        write_loc(temp.path(), |loc| loc["gabkit"] = value.clone());
        let error = Workspace::load(temp.path()).unwrap_err().to_string();
        assert!(error.contains(expected), "{value}: {error}");
        assert!(!error.contains("untagged"), "{error}");
    }
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    write_loc(temp.path(), |loc| loc["gabkit"] = Value::Null);
    assert!(Workspace::load(temp.path()).unwrap().gabkit.is_none());
}

#[test]
fn format_rows_report_the_same_issue_once() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    let path = temp.path().join("format/ItemFormat.csv");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str("Item1003_des,a <u>b</u>\n");
    fs::write(path, text).unwrap();
    let found = errors(temp.path());
    let issues = found
        .iter()
        .filter(|d| d.code == "gabkit_unsupported_tag" && d.key.as_deref() == Some("Item1003_des"))
        .collect::<Vec<_>>();
    // <u> and </u> once each, with no language, not three times each.
    assert_eq!(issues.len(), 2, "{issues:#?}");
    assert!(issues.iter().all(|d| d.language.is_none()));
}

#[test]
fn whitespace_only_cells_are_kept_and_blank_rows_are_intentional() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    append_ui_rows(temp.path(), "spaced,,\" \",\" \",\" \",\n");
    generate(temp.path(), true);
    let mut reader = csv::Reader::from_path(temp.path().join("gabkit/UI.csv")).unwrap();
    let rows = reader
        .records()
        .map(|record| {
            let record = record.unwrap();
            (
                record[0].to_string(),
                record
                    .iter()
                    .skip(1)
                    .map(str::to_string)
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(rows["spaced"], [" ", " ", " "]);
    assert_eq!(rows["blank"], ["\\e", "\\e", "\\e"]);
}

#[test]
fn dynamic_json_names_languages_by_code_and_styles_keep_alpha_and_em() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let dynamic: Value =
        serde_json::from_slice(&fs::read(temp.path().join("gabkit/dynamic.json")).unwrap())
            .unwrap();
    assert_eq!(dynamic["sourceLanguage"], "en");
    let styles: Value =
        serde_json::from_slice(&fs::read(temp.path().join("gabkit/styles.json")).unwrap()).unwrap();
    assert_eq!(
        styles["styles"]["glow"],
        json!({ "color": "#ffd70080", "size": "1.5em" })
    );
}

fn unity_ui_output(root: &Path) {
    // Unity's CSV of table ui is exactly where GabKit's UI.csv would go.
    write_loc(root, |loc| {
        loc["tables"][0]["output"] = json!("final/UI.csv");
    });
}

fn assert_unity_ui_intact(root: &Path) {
    let unity = fs::read_to_string(root.join("final/UI.csv")).unwrap();
    assert!(unity.contains("<color="), "Unity CSV was replaced: {unity}");
    assert!(
        !unity.contains("<style="),
        "Unity CSV holds GabKit text: {unity}"
    );
}

#[cfg(unix)]
#[test]
fn a_symlinked_output_directory_never_reaches_unity_outputs() {
    use std::os::unix::fs::symlink;
    // gabkit -> final, and a nested link: a/gabkit with a -> final.
    for (output, link, target) in [("gabkit", "gabkit", "final"), ("a/gabkit", "a", "final")] {
        let temp = workspace_copy("gabkit-demo", Some(output));
        unity_ui_output(temp.path());
        generate(temp.path(), true);
        fs::remove_dir_all(temp.path().join(link)).ok();
        symlink(temp.path().join(target), temp.path().join(link)).unwrap();
        let found = errors(temp.path());
        let invalid = found
            .iter()
            .find(|d| d.code == "gabkit_output_invalid")
            .unwrap_or_else(|| panic!("{output}: {found:#?}"));
        assert!(
            invalid.message.contains("symbolic link"),
            "{}",
            invalid.message
        );
        assert!(generate_workspace(&Workspace::load(temp.path()).unwrap(), false).is_err());
        generate(temp.path(), true);
        assert_unity_ui_intact(temp.path());
        assert!(!temp.path().join("final/languages.json").exists());
        assert!(!temp.path().join("final/styles.json").exists());
    }
}

#[cfg(unix)]
#[test]
fn a_symlinked_gabkit_file_cannot_overwrite_an_owned_file() {
    use std::os::unix::fs::symlink;
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    unity_ui_output(temp.path());
    generate(temp.path(), true);
    // gabkit/UI.csv is now a symlink to Unity's final/UI.csv.
    fs::remove_file(temp.path().join("gabkit/UI.csv")).unwrap();
    symlink("../final/UI.csv", temp.path().join("gabkit/UI.csv")).unwrap();
    let before = fs::read(temp.path().join("final/UI.csv")).unwrap();
    let workspace = Workspace::load(temp.path()).unwrap();
    let result = generate_workspace(&workspace, true).unwrap();
    assert!(
        result
            .warnings
            .iter()
            .any(|warning| warning.starts_with("gabkit_output_invalid: gabkit/UI.csv")),
        "{:?}",
        result.warnings
    );
    assert_unity_ui_intact(temp.path());
    assert_eq!(fs::read(temp.path().join("final/UI.csv")).unwrap(), before);
    // The other GabKit files are still written.
    assert!(temp.path().join("gabkit/Item.csv").exists());
}

fn drop_link_source(root: &Path) {
    write_loc(root, |loc| {
        let tables = loc["tables"].as_array_mut().unwrap();
        for table in tables {
            if table["key"] == "ItemLocalize" {
                table.as_object_mut().unwrap().remove("linkSource");
            }
        }
    });
}

#[test]
fn a_stale_links_file_goes_when_a_listed_table_stops_producing_links() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let links = temp.path().join("gabkit/Item.links.json");
    assert!(links.exists());
    fs::write(temp.path().join("gabkit/Other.links.json"), "{}").unwrap();
    drop_link_source(temp.path());
    let workspace = Workspace::load(temp.path()).unwrap();
    let result = generate_workspace(&workspace, true).unwrap();
    assert!(!links.exists());
    assert!(temp.path().join("gabkit/Item.csv").exists());
    assert!(
        temp.path().join("gabkit/Other.links.json").exists(),
        "unlisted"
    );
    assert!(result
        .warnings
        .iter()
        .any(|warning| warning == "gabkit_stale_removed: gabkit/Item.links.json"));
}

#[test]
fn a_links_file_is_stale_when_its_manifest_is_skipped_for_errors() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let links = temp.path().join("gabkit/Item.links.json");
    assert!(links.exists());
    // An unknown link target type makes the manifest invalid while the tables still generate.
    write_loc(temp.path(), |loc| {
        for table in loc["tables"].as_array_mut().unwrap() {
            if table["key"] == "ItemLocalize" {
                table["linkSource"]["type"] = json!("9bad type");
            }
        }
    });
    generate(temp.path(), true);
    assert!(!links.exists());
}

#[test]
fn only_a_lokate_marked_languages_file_is_trusted() {
    // Without "generator": "lokate", nothing it lists is removed, even in a dedicated directory.
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let path = temp.path().join("gabkit/languages.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    value["tables"] = json!(["Item", "UI", "Old"]);
    value.as_object_mut().unwrap().remove("generator");
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    fs::write(temp.path().join("gabkit/Old.csv"), "hand made").unwrap();
    fs::write(
        temp.path().join("gabkit/Item.links.json"),
        "hand made links",
    )
    .unwrap();
    drop_link_source(temp.path());
    generate(temp.path(), true);
    assert!(temp.path().join("gabkit/Old.csv").exists());
    assert!(temp.path().join("gabkit/Item.links.json").exists());
    // A wrong marker is the same. A marked file is trusted.
    let after: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(after["generator"], "lokate");
    let mut value = after;
    value["tables"] = json!(["Item", "UI", "Old"]);
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    generate(temp.path(), true);
    assert!(!temp.path().join("gabkit/Old.csv").exists());
}

fn drop_dynamic_marking(root: &Path) {
    let path = root.join("translator/UITranslator.csv");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, text.replace(",true\n", ",\n")).unwrap();
}

#[test]
fn dynamic_json_is_removed_only_when_the_languages_file_is_lokates() {
    let marked = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(marked.path(), false);
    assert!(marked.path().join("gabkit/dynamic.json").exists());
    drop_dynamic_marking(marked.path());
    generate(marked.path(), false);
    assert!(!marked.path().join("gabkit/dynamic.json").exists());

    let unmarked = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(unmarked.path(), false);
    let path = unmarked.path().join("gabkit/languages.json");
    let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    value.as_object_mut().unwrap().remove("generator");
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    drop_dynamic_marking(unmarked.path());
    let result = generate_workspace(&Workspace::load(unmarked.path()).unwrap(), false).unwrap();
    assert!(unmarked.path().join("gabkit/dynamic.json").exists());
    assert!(
        result
            .warnings
            .iter()
            .any(|warning| warning.starts_with("gabkit_stale_kept: gabkit/dynamic.json")),
        "{:?}",
        result.warnings
    );

    // No languages.json at all: also kept.
    let bare = workspace_copy("gabkit-demo", Some("gabkit"));
    fs::create_dir_all(bare.path().join("gabkit")).unwrap();
    fs::write(bare.path().join("gabkit/dynamic.json"), "{}").unwrap();
    drop_dynamic_marking(bare.path());
    generate(bare.path(), false);
    assert!(bare.path().join("gabkit/dynamic.json").exists());
}
