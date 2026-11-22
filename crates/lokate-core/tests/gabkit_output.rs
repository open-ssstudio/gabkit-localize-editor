//! GabKit output: the demo workspace matches its committed files, JSON references become runtime
//! arguments, validation names each bad cell, and generation only touches its own directory.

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

/// Copies an example and sets `gabkit.output` in its `loc.json`.
fn workspace_copy(name: &str, gabkit_output: &str) -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    copy_dir(&example(name), temp.path());
    let _ = fs::remove_dir_all(temp.path().join("gabkit"));
    let _ = fs::remove_dir_all(temp.path().join(".lokate"));
    let loc_path = temp.path().join("loc.json");
    let bytes = fs::read(&loc_path).unwrap();
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes);
    let mut loc: Value = serde_json::from_slice(bytes).unwrap();
    if loc.is_array() {
        loc = json!({ "tables": loc });
    }
    loc["gabkit"] = json!({ "output": gabkit_output });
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

fn normalize(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec())
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn demo_workspace_matches_its_committed_gabkit_output() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
fn gabkit_errors_block_generation_unless_ignored() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(temp.path(), "bad_tag,,a <u>b</u>,a <u>b</u>,a <u>b</u>,\n");
    let workspace = Workspace::load(temp.path()).unwrap();
    assert!(generate_workspace(&workspace, false).is_err());
    assert!(!temp.path().join("gabkit/UI.csv").exists());
    generate(temp.path(), true);
    assert!(temp.path().join("gabkit/UI.csv").exists());
}

#[test]
fn unescaped_braces_and_bad_styles_are_reported() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    let temp = workspace_copy("gabkit-demo", "../outside");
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
        "format",
        "json",
        ".lokate",
        ".lokate/snapshots",
        "Resource",
    ] {
        let temp = workspace_copy("gabkit-demo", dir);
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
            invalid.message.contains("dedicated to the GabKit output"),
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

/// A table that still carries a legacy Unity `output` keeps that file's directory off limits:
/// the file is the user's, and GabKit output beside it would be mistaken for it.
#[test]
fn a_legacy_table_output_makes_its_directory_off_limits() {
    for (dir, legacy) in [
        ("final", "final/UILocalize.csv"),
        ("Final", "final/UILocalize.csv"),
        ("final", "Final/UILocalize.csv"),
        ("character-set", "character-set/UILocalize.csv"),
        ("final/", "final/UILocalize.csv"),
    ] {
        let temp = workspace_copy("gabkit-demo", dir);
        write_loc(temp.path(), |loc| {
            loc["tables"][0]["output"] = json!(legacy);
        });
        let legacy_path = temp.path().join(legacy);
        fs::create_dir_all(legacy_path.parent().unwrap()).unwrap();
        fs::write(&legacy_path, "legacy").unwrap();
        let planted = plant(temp.path(), dir);
        let before = files(temp.path(), &["loc.json", ".lokate"]);
        let found = errors(temp.path());
        let invalid = found
            .iter()
            .find(|d| d.code == "gabkit_output_invalid")
            .unwrap_or_else(|| panic!("{dir} / {legacy}: {found:#?}"));
        assert!(
            invalid.message.contains("dedicated to the GabKit output")
                && invalid.message.contains("legacy output of table ui"),
            "{dir} / {legacy}: {}",
            invalid.message
        );
        assert!(generate_workspace(&Workspace::load(temp.path()).unwrap(), false).is_err());
        generate(temp.path(), true);
        for path in &planted {
            assert!(temp.path().join(path).exists(), "{dir}: {path} was removed");
        }
        assert_eq!(fs::read_to_string(&legacy_path).unwrap(), "legacy");
        let after = files(temp.path(), &["loc.json", ".lokate"]);
        for (path, bytes) in &before {
            assert!(
                after.get(path) == Some(bytes),
                "{dir} / {legacy}: {path} changed or vanished"
            );
        }
        assert!(
            !after.keys().any(|path| path.ends_with("styles.json")),
            "{dir} / {legacy}: GabKit files were written"
        );
    }
}

#[test]
fn snapshots_survive_a_gabkit_output_aimed_at_them() {
    let temp = workspace_copy("gabkit-demo", ".lokate/snapshots");
    let snapshot = temp.path().join(".lokate/snapshots/old.csv");
    fs::create_dir_all(snapshot.parent().unwrap()).unwrap();
    fs::write(&snapshot, "snapshot").unwrap();
    generate(temp.path(), true);
    assert_eq!(fs::read(&snapshot).unwrap(), b"snapshot");
}

#[test]
fn a_dedicated_subdirectory_of_a_source_directory_is_fine() {
    let temp = workspace_copy("gabkit-demo", "translator/gabkit");
    assert!(errors(temp.path()).is_empty());
    generate(temp.path(), false);
    assert!(temp.path().join("translator/gabkit/UI.csv").exists());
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
    generate(temp.path(), false);
    assert_eq!(listed(temp.path()), ["Item", "UI"]);
    assert!(temp.path().join("gabkit/Item.links.json").exists());

    fs::write(temp.path().join("gabkit/mine.csv"), "hand made").unwrap();
    fs::write(temp.path().join("gabkit/notes.txt"), "keep").unwrap();
    fs::create_dir_all(temp.path().join("gabkit/sub")).unwrap();
    fs::write(temp.path().join("gabkit/sub/Deep.csv"), "keep").unwrap();
    fs::create_dir_all(temp.path().join("other")).unwrap();
    fs::write(temp.path().join("other/Unrelated.csv"), "keep").unwrap();
    // Rename table ui: UI.csv becomes Menu.csv.
    write_loc(temp.path(), |loc| {
        loc["tables"][0]["export"] = json!("Menu");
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
        "other/Unrelated.csv",
    ] {
        assert!(temp.path().join(kept).exists(), "{kept} was removed");
    }
}

#[test]
fn only_exact_listed_names_are_removed_and_symlinks_are_not_followed() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    generate(temp.path(), false);
    let dir = temp.path().join("gabkit");
    fs::write(dir.join("Old.csv"), "old").unwrap();
    fs::write(dir.join("Old.links.json"), "{}").unwrap();
    fs::write(dir.join("old2.csv"), "unlisted, other name").unwrap();
    fs::write(dir.join("ui.csv"), "case-only listed name").unwrap();
    fs::create_dir_all(temp.path().join("other")).unwrap();
    fs::write(temp.path().join("other/Item.csv"), "hand made").unwrap();
    #[cfg(unix)]
    {
        fs::write(temp.path().join("target.txt"), "target").unwrap();
        std::os::unix::fs::symlink(temp.path().join("target.txt"), dir.join("Link.csv")).unwrap();
    }
    // A languages.json from an earlier run, with names the new run does not write.
    fs::write(
        dir.join("languages.json"),
        r#"{"version":1,"generator":"lokate","source":"en","locales":[],"tables":["Item","UI","Old","Link","../other/Item","ui"]}"#,
    )
    .unwrap();
    generate(temp.path(), false);
    assert!(!dir.join("Old.csv").exists());
    assert!(!dir.join("Old.links.json").exists());
    assert!(dir.join("old2.csv").exists());
    assert_eq!(
        fs::read(temp.path().join("other/Item.csv")).unwrap(),
        b"hand made",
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
        let temp = workspace_copy("gabkit-demo", "gabkit");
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
        let temp = workspace_copy("gabkit-demo", "gabkit");
        write_loc(temp.path(), |loc| loc["gabkit"] = value.clone());
        let error = Workspace::load(temp.path()).unwrap_err().to_string();
        assert!(error.contains(expected), "{value}: {error}");
        assert!(!error.contains("untagged"), "{error}");
    }
}

#[test]
fn a_null_gabkit_value_is_the_default() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    write_loc(temp.path(), |loc| loc["gabkit"] = json!(null));
    let workspace = Workspace::load(temp.path()).unwrap();
    assert_eq!(workspace.gabkit.output, "gabkit");
}

#[test]
fn format_rows_report_the_same_issue_once() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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

const LEGACY: &str = "legacy output, never overwritten";

/// A legacy Unity `output` of table ui sits exactly where GabKit's UI.csv would go; Lokate still
/// treats it as owned and never writes there.
fn legacy_ui_output(root: &Path) {
    write_loc(root, |loc| {
        loc["tables"][0]["output"] = json!("final/UI.csv");
    });
    fs::create_dir_all(root.join("final")).unwrap();
    fs::write(root.join("final/UI.csv"), LEGACY).unwrap();
}

fn assert_legacy_intact(root: &Path) {
    assert_eq!(
        fs::read_to_string(root.join("final/UI.csv")).unwrap(),
        LEGACY
    );
}

#[cfg(unix)]
#[test]
fn a_symlinked_output_directory_never_reaches_owned_files() {
    use std::os::unix::fs::symlink;
    // gabkit -> final, and a nested link: a/gabkit with a -> final.
    for (output, link, target) in [("gabkit", "gabkit", "final"), ("a/gabkit", "a", "final")] {
        let temp = workspace_copy("gabkit-demo", output);
        legacy_ui_output(temp.path());
        generate(temp.path(), true);
        assert_legacy_intact(temp.path());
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
        assert_legacy_intact(temp.path());
        assert!(!temp.path().join("final/languages.json").exists());
        assert!(!temp.path().join("final/styles.json").exists());
    }
}

#[cfg(unix)]
#[test]
fn a_symlinked_gabkit_file_cannot_overwrite_an_owned_file() {
    use std::os::unix::fs::symlink;
    let temp = workspace_copy("gabkit-demo", "gabkit");
    legacy_ui_output(temp.path());
    generate(temp.path(), true);
    // gabkit/UI.csv is now a symlink to the legacy final/UI.csv.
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
    assert_legacy_intact(temp.path());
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    let temp = workspace_copy("gabkit-demo", "gabkit");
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
    // The item rows read game data, which also makes them runtime arguments.
    fs::write(
        root.join("format/ItemFormat.csv"),
        "Key,English(en)\nItem1001_name,[item#1001]\nItem1002_name,[item#1002]\n",
    )
    .unwrap();
}

#[test]
fn dynamic_json_is_removed_only_when_the_languages_file_is_lokates() {
    let marked = workspace_copy("gabkit-demo", "gabkit");
    generate(marked.path(), false);
    assert!(marked.path().join("gabkit/dynamic.json").exists());
    drop_dynamic_marking(marked.path());
    generate(marked.path(), false);
    assert!(!marked.path().join("gabkit/dynamic.json").exists());

    let unmarked = workspace_copy("gabkit-demo", "gabkit");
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
    let bare = workspace_copy("gabkit-demo", "gabkit");
    fs::create_dir_all(bare.path().join("gabkit")).unwrap();
    fs::write(bare.path().join("gabkit/dynamic.json"), "{}").unwrap();
    drop_dynamic_marking(bare.path());
    generate(bare.path(), false);
    assert!(bare.path().join("gabkit/dynamic.json").exists());
}

fn rows_of(path: &Path) -> BTreeMap<String, Vec<String>> {
    csv::Reader::from_path(path)
        .unwrap()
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
        .collect()
}

#[test]
fn json_references_export_as_numbered_runtime_arguments() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    generate(temp.path(), false);
    let items = rows_of(&temp.path().join("gabkit/Item.csv"));
    // `:P` and `:D3` carry over one to one, numbered from 0 in a format row.
    assert_eq!(
        items["Item1001_crit"][0],
        "Crit chance {0:P} for {1:D3} hits."
    );
    assert!(items["Item1001_des"][0].starts_with("Deals {0} damage"));
    let ui = rows_of(&temp.path().join("gabkit/UI.csv"));
    assert_eq!(
        ui["heal"],
        ["Heal {0:F1} HP", "Hồi {0:F1} máu", "Soigne {0:F1} PV"]
    );

    let dynamic: Value =
        serde_json::from_slice(&fs::read(temp.path().join("gabkit/dynamic.json")).unwrap())
            .unwrap();
    let item = dynamic["tables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|table| table["output"] == "Item.csv")
        .unwrap();
    let crit = item["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["key"] == "Item1001_crit")
        .unwrap();
    assert_eq!(
        crit["params"],
        json!([
            { "index": 0, "sourceToken": "0.25", "dataType": "float", "source": "json.item_const.item_1001.Chance" },
            { "index": 1, "sourceToken": "5", "dataType": "int", "source": "json.item_const.item_1001.Amount" }
        ])
    );

    let languages: Value =
        serde_json::from_slice(&fs::read(temp.path().join("gabkit/languages.json")).unwrap())
            .unwrap();
    assert_eq!(
        languages["locales"][1]["number"],
        json!({ "decimal": ",", "group": ".", "percent": "{}%" })
    );
    assert_eq!(languages["locales"][2]["number"]["decimal"], ",");
}

#[test]
fn json_arguments_follow_the_rows_own_placeholders() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(
        temp.path(),
        "mixed,,Hit {7.5:F1} for [json.item_const.item_1001.Amount:O1],Touche {7.5:F1} pour [json.item_const.item_1001.Amount:O1],Frappe {7.5:F1} pour [json.item_const.item_1001.Amount:O1],\n",
    );
    generate(temp.path(), false);
    let ui = rows_of(&temp.path().join("gabkit/UI.csv"));
    assert_eq!(ui["mixed"][0], "Hit {0:F1} for {1:O1}");
    let dynamic = fs::read_to_string(temp.path().join("gabkit/dynamic.json")).unwrap();
    assert!(dynamic.contains("\"source\": \"json.item_const.item_1001.Amount\""));
}

#[test]
fn a_translation_must_keep_the_sources_number_format_and_json_references() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(
        temp.path(),
        "spec_drift,,Heal {12.5:F1} HP,Soin {12.5:F2} PV,Soin {12.5:F1} PV,true\n\
         ref_drift,,[json.item_const.item_1001.Amount] hits,[json.item_const.item_1001.Amount] coups,coups,\n",
    );
    let found = errors(temp.path());
    let spec = found
        .iter()
        .filter(|d| d.key.as_deref() == Some("spec_drift"))
        .collect::<Vec<_>>();
    // One mismatch, not a missing and an extra placeholder.
    assert_eq!(spec.len(), 1, "{found:#?}");
    assert_eq!(spec[0].code, "gabkit_argument_spec_mismatch");
    assert_eq!(
        spec[0].language.as_deref(),
        Some("Vietnamese (Vietnam)(vi-VN)")
    );
    let reference = found
        .iter()
        .filter(|d| d.key.as_deref() == Some("ref_drift"))
        .collect::<Vec<_>>();
    assert_eq!(reference.len(), 1, "{found:#?}");
    assert_eq!(reference[0].code, "gabkit_json_argument_mismatch");
    assert_eq!(reference[0].language.as_deref(), Some("French(fr)"));
}

#[test]
fn unusable_specs_and_json_values_are_reported() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    fs::write(
        temp.path().join("json/ItemConst.json"),
        r#"{"item_1001":{"Amount":5,"Chance":0.25,"Name":"Sun","Tags":[1],"Gone":null}}"#,
    )
    .unwrap();
    append_ui_rows(
        temp.path(),
        "bad_spec,,{3.5:Q9},{3.5:Q9},{3.5:Q9},\n\
         string_spec,,{name:F1},{name:F1},{name:F1},\n\
         d_on_float,,{3.5:D3},{3.5:D3},{3.5:D3},\n",
    );
    let path = temp.path().join("format/ItemFormat.csv");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str(
        "bad_json_a,[json.item_const.item_1001.Name:P]\n\
         bad_json_b,[json.item_const.item_1001.Tags]\n\
         bad_json_c,[json.item_const.item_1001.Gone]\n\
         bad_json_d,[json.item_const.item_1001.Chance:D3]\n",
    );
    fs::write(path, text).unwrap();
    let found = errors(temp.path());
    let code_of = |key: &str| {
        found
            .iter()
            .filter(|d| d.key.as_deref() == Some(key))
            .map(|d| d.code.as_str())
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert!(
        code_of("bad_spec").contains("gabkit_argument_spec"),
        "{found:#?}"
    );
    assert!(code_of("string_spec").contains("gabkit_argument_spec_type"));
    assert!(code_of("d_on_float").contains("gabkit_argument_spec_type"));
    assert!(code_of("bad_json_a").contains("gabkit_json_argument_spec"));
    assert!(code_of("bad_json_b").contains("gabkit_json_argument_type"));
    assert!(code_of("bad_json_c").contains("gabkit_json_argument_type"));
    assert!(code_of("bad_json_d").contains("gabkit_json_argument_spec"));
}

#[test]
fn unity_settings_in_an_existing_workspace_load_with_warnings() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    write_loc(temp.path(), |loc| {
        loc["dynamicAnalyzer"] = json!("Game.LocalizationGenerator");
        let ui = &mut loc["tables"][0];
        ui.as_object_mut().unwrap().remove("export");
        ui["output"] = json!("final/UILocalize.csv");
    });
    let workspace = Workspace::load(temp.path()).unwrap();
    // The legacy output names the table; the setting itself only warns.
    assert_eq!(workspace.table("ui").unwrap().export_name(), Some("UI"));
    let warnings = workspace
        .load_report
        .diagnostics
        .iter()
        .filter(|d| d.code == "deprecated_setting")
        .collect::<Vec<_>>();
    assert_eq!(warnings.len(), 2, "{warnings:#?}");
    assert!(warnings.iter().all(|d| d.severity == Severity::Warning));
    assert!(errors(temp.path()).is_empty());
    generate(temp.path(), false);
    assert!(temp.path().join("gabkit/UI.csv").exists());
    assert!(!temp.path().join("final/UILocalize.csv").exists());
}

fn errors_of(root: &Path, key: &str) -> Vec<(String, Option<String>)> {
    errors(root)
        .into_iter()
        .filter(|d| d.key.as_deref() == Some(key))
        .map(|d| (d.code, d.language))
        .collect()
}

#[test]
fn json_references_are_compared_as_multisets() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(
        temp.path(),
        "twice,,[json.item_const.item_1001.Amount] hits,[json.item_const.item_1001.Amount] hits,[json.item_const.item_1001.Amount] and [json.item_const.item_1001.Amount],\n\
         same_twice,,[json.item_const.item_1001.Amount] [json.item_const.item_1001.Amount],[json.item_const.item_1001.Amount] [json.item_const.item_1001.Amount],[json.item_const.item_1001.Amount] [json.item_const.item_1001.Amount],\n",
    );
    assert_eq!(
        errors_of(temp.path(), "twice"),
        [(
            "gabkit_json_argument_mismatch".to_string(),
            Some("French(fr)".to_string())
        )]
    );
    assert!(errors_of(temp.path(), "same_twice").is_empty());
}

#[test]
fn a_dynamic_row_cannot_skip_an_argument_index() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    let path = temp.path().join("format/ItemFormat.csv");
    let mut text = fs::read_to_string(&path).unwrap();
    // `{0}` stays a literal slot, while the two JSON references become `{1}` and `{2}`.
    text.push_str(
        "gap,[:{0} x {1} [json.item_const.item_1001.Chance:P]::[json.item_const.item_1001.Amount]::{0}:]\n",
    );
    fs::write(path, text).unwrap();
    let found = errors_of(temp.path(), "gap");
    assert!(
        found
            .iter()
            .any(|(code, _)| code == "gabkit_dynamic_parameter_gap"),
        "{found:?}"
    );
}

#[test]
fn a_spec_drift_maps_to_the_sources_index_without_a_bogus_brace_error() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(
        temp.path(),
        "spec_only,,Heal {12.5:F1} HP,Soin {12.5:F2} PV,Soin {12.5:F1} PV,true\n",
    );
    let found = errors_of(temp.path(), "spec_only");
    assert_eq!(
        found,
        [(
            "gabkit_argument_spec_mismatch".to_string(),
            Some("Vietnamese (Vietnam)(vi-VN)".to_string())
        )]
    );
}

#[test]
fn a_json_integer_outside_i64_is_not_an_argument() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    fs::write(
        temp.path().join("json/ItemConst.json"),
        r#"{"item_1001":{"Amount":5,"Chance":0.25,"Huge":18446744073709551615}}"#,
    )
    .unwrap();
    append_ui_rows(
        temp.path(),
        "huge,,[json.item_const.item_1001.Huge],[json.item_const.item_1001.Huge],[json.item_const.item_1001.Huge],\n",
    );
    let found = errors_of(temp.path(), "huge");
    assert!(
        found
            .iter()
            .all(|(code, _)| code == "gabkit_json_argument_type"),
        "{found:?}"
    );
    assert!(!found.is_empty());
}

#[test]
fn a_decimal_specifier_makes_its_argument_a_float_and_d_stays_int() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(
        temp.path(),
        "kinds,,{3:F1} {4:D2} {5:P} {6:O1},{3:F1} {4:D2} {5:P} {6:O1},{3:F1} {4:D2} {5:P} {6:O1},true\n",
    );
    generate(temp.path(), false);
    let dynamic: Value =
        serde_json::from_slice(&fs::read(temp.path().join("gabkit/dynamic.json")).unwrap())
            .unwrap();
    let ui = dynamic["tables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|table| table["output"] == "UI.csv")
        .unwrap();
    let kinds = ui["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["key"] == "kinds")
        .unwrap();
    let types = kinds["params"]
        .as_array()
        .unwrap()
        .iter()
        .map(|param| param["dataType"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(types, ["float", "int", "float", "int"]);
}

#[test]
fn a_missing_json_path_and_a_duplicate_key_are_editor_errors() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(
        temp.path(),
        "gone,,[json.item_const.item_1001.Nope],[json.item_const.item_1001.Nope],[json.item_const.item_1001.Nope],\n\
         title,,again,again,again,\n",
    );
    assert!(errors_of(temp.path(), "gone")
        .iter()
        .any(|(code, _)| code == "missing_json_path"));
    assert!(errors_of(temp.path(), "title")
        .iter()
        .any(|(code, _)| code == "gabkit_duplicate_key"));
}

#[test]
fn icons_and_links_must_appear_as_often_as_in_the_source() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    append_ui_rows(
        temp.path(),
        "icons,,<icon=coin/> pay,<icon=coin/> <icon=coin/> payer,payer,\n",
    );
    let found = errors_of(temp.path(), "icons");
    assert_eq!(
        found
            .iter()
            .filter(|(code, _)| code == "gabkit_icon_mismatch")
            .count(),
        2,
        "{found:?}"
    );
}

fn append_format_rows(root: &Path, rows: &str) {
    let path = root.join("format/ItemFormat.csv");
    let mut text = fs::read_to_string(&path).unwrap();
    text.push_str(rows);
    fs::write(path, text).unwrap();
}

#[test]
fn json_references_inside_a_format_template_are_exported_once() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    let amount = "[json.item_const.item_1001.Amount]";
    let chance = "[json.item_const.item_1001.Chance:P]";
    append_format_rows(
        temp.path(),
        &format!(
            "t_one,[:{{0}} at {chance}::{amount}:]\n\
             t_same,[:{{0}} at {chance}::{chance}:]\n\
             t_two,[:{{0}}/{{1}} at {chance}::{amount}::{amount}:]\n\
             t_first,[:{chance} then {{0}}::{amount}:]\n\
             t_mid,[:{{0}} at {chance} for {amount}::{amount}:]\n"
        ),
    );
    assert!(errors(temp.path()).is_empty(), "{:#?}", errors(temp.path()));
    generate(temp.path(), false);
    let item = rows_of(&temp.path().join("gabkit/Item.csv"));
    for (key, expected) in [
        ("t_one", "{0} at {1:P}"),
        ("t_same", "{0:P} at {0:P}"),
        ("t_two", "{0}/{0} at {1:P}"),
        ("t_first", "{1:P} then {0}"),
        ("t_mid", "{0} at {1:P} for {0}"),
    ] {
        // Every language gets the same text, because a format row has one text for all of them.
        assert!(
            item[key].iter().skip(1).all(|cell| cell == expected),
            "{key}: {:?}",
            item[key]
        );
        assert_eq!(item[key][0], expected, "{key}");
    }
    // The parameters carry the same indexes as the slots.
    let dynamic: Value =
        serde_json::from_slice(&fs::read(temp.path().join("gabkit/dynamic.json")).unwrap())
            .unwrap();
    let entry = |key: &str| {
        dynamic["tables"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|table| table["entries"].as_array().unwrap())
            .find(|entry| entry["key"] == key)
            .unwrap_or_else(|| panic!("{key} is not dynamic"))
            .clone()
    };
    let sources = |key: &str| {
        entry(key)["params"]
            .as_array()
            .unwrap()
            .iter()
            .map(|param| {
                param["source"]
                    .as_str()
                    .unwrap()
                    .rsplit('.')
                    .next()
                    .unwrap()
                    .to_string()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(sources("t_one"), ["Amount", "Chance"]);
    assert_eq!(sources("t_same"), ["Chance"]);
    assert_eq!(sources("t_first"), ["Amount", "Chance"]);
    // The preview shows what the arguments will print.
    let workspace = Workspace::load(temp.path()).unwrap();
    let preview = lokate_core::resolve_value_with_tokens(
        &workspace,
        &mut lokate_core::TextTokenCache::new(),
        "itemlocalize",
        &format!("[:{{0}} at {chance} for {amount}::{amount}:]"),
        "English(en)",
    );
    assert_eq!(preview, "5 at 25% for 5");
}

#[test]
fn a_parameter_with_no_slot_in_the_text_is_reported() {
    let temp = workspace_copy("gabkit-demo", "gabkit");
    // The template has no `{0}`, so the argument becomes a parameter nothing uses.
    append_format_rows(
        temp.path(),
        "unused,[:fixed text::[json.item_const.item_1001.Amount]:]\n",
    );
    let found = errors_of(temp.path(), "unused");
    assert!(
        found
            .iter()
            .any(|(code, _)| code == "gabkit_dynamic_parameter_unused"),
        "{found:?}"
    );
}
