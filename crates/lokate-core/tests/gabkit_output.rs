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

#[test]
fn gabkit_files_never_overwrite_unity_outputs_or_sources() {
    // The Unity CSV of table `ui` lands exactly where GabKit's UI.csv would.
    let temp = workspace_copy("gabkit-demo", Some("final"));
    write_loc(temp.path(), |loc| {
        loc["tables"][0]["output"] = json!("final/ui.CSV");
    });
    let found = errors(temp.path());
    let collision = found
        .iter()
        .find(|d| d.code == "gabkit_output_collision")
        .unwrap_or_else(|| panic!("no collision in {found:#?}"));
    // Compared case-insensitively: Unity's `ui.CSV` against GabKit's `ui.csv`.
    assert_eq!(collision.file.as_deref(), Some("final/ui.csv"));
    assert!(
        collision.message.contains("table ui"),
        "{}",
        collision.message
    );
    assert!(generate_workspace(&Workspace::load(temp.path()).unwrap(), false).is_err());

    // Forced generation keeps the Unity file and the stale sweep leaves `final/` alone.
    generate(temp.path(), true);
    let unity = fs::read_to_string(temp.path().join("final/ui.CSV")).unwrap();
    assert!(unity.starts_with("Key,"), "Unity CSV was replaced: {unity}");
    assert!(
        unity.contains("<color="),
        "Unity CSV was rewritten as GabKit text"
    );
    assert!(temp.path().join("final/ItemLocalize.csv").exists());
    assert!(temp.path().join("final/ItemLocalize.link.json").exists());
}

#[test]
fn gabkit_output_may_not_cover_sources_or_character_sets() {
    for (output, expected) in [
        ("translator", "translator/"),
        ("character-set", "character-set/"),
    ] {
        let temp = workspace_copy("gabkit-demo", Some(output));
        // Name a table after a source file so that its GabKit CSV hits it.
        write_loc(temp.path(), |loc| {
            loc["tables"][0]["output"] = json!("final/UITranslator.csv");
        });
        let before = files(temp.path(), &["loc.json", ".lokate"]);
        let found = errors(temp.path());
        if output == "translator" {
            assert!(
                found.iter().any(|d| d.code == "gabkit_output_collision"
                    && d.file.as_deref() == Some("translator/UITranslator.csv")),
                "{found:#?}"
            );
        } else {
            // Nothing in character-set/ may come from GabKit.
            assert!(
                found.iter().any(|d| d.code == "gabkit_output_collision"
                    && d.file
                        .as_deref()
                        .is_some_and(|file| file.starts_with(expected))),
                "{found:#?}"
            );
        }
        generate(temp.path(), true);
        let after = files(temp.path(), &["loc.json", ".lokate"]);
        // The sources survive byte for byte; only Unity outputs are regenerated.
        for (path, bytes) in &before {
            if path.starts_with("translator/") || path.starts_with("format/") {
                assert!(&after[path] == bytes, "{output}: {path} changed");
            }
        }
        assert!(!temp.path().join("character-set/UI.csv").exists());
    }
}

#[test]
fn stale_gabkit_tables_are_removed_only_inside_the_output_directory() {
    let temp = workspace_copy("gabkit-demo", Some("gabkit"));
    generate(temp.path(), false);
    let languages: Value =
        serde_json::from_slice(&fs::read(temp.path().join("gabkit/languages.json")).unwrap())
            .unwrap();
    assert_eq!(languages["tables"], json!(["Item", "UI"]));

    fs::write(temp.path().join("gabkit/Old.csv"), "Key,en\n").unwrap();
    fs::write(temp.path().join("gabkit/Old.links.json"), "{}").unwrap();
    fs::write(temp.path().join("gabkit/notes.txt"), "keep").unwrap();
    fs::create_dir_all(temp.path().join("gabkit/sub")).unwrap();
    fs::write(temp.path().join("gabkit/sub/Deep.csv"), "keep").unwrap();
    fs::write(temp.path().join("final/Unrelated.csv"), "keep").unwrap();
    generate(temp.path(), false);
    assert!(!temp.path().join("gabkit/Old.csv").exists());
    assert!(!temp.path().join("gabkit/Old.links.json").exists());
    assert!(temp.path().join("gabkit/notes.txt").exists());
    assert!(temp.path().join("gabkit/sub/Deep.csv").exists());
    assert!(temp.path().join("final/Unrelated.csv").exists());
    assert!(temp.path().join("gabkit/UI.csv").exists());
    assert!(temp.path().join("gabkit/Item.links.json").exists());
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
