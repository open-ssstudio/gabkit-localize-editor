use lokate_app::{
    generate_workspace, get_row, open_workspace, undo_last, update_translator_cell,
    validate_workspace, WorkspaceSessionStore,
};
use std::fs;
use std::path::Path;

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let target = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn shared_desktop_operations_smoke_example_workspace() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example/6p08");
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path().join("6p08");
    copy_tree(&source, &root);
    let path = root.to_string_lossy().into_owned();
    let session = WorkspaceSessionStore::default();

    open_workspace(&session, path.clone()).unwrap();
    let report = validate_workspace(&session, path.clone()).unwrap();
    // The sample's text was written for another renderer, so it has known errors. Pin every code
    // and count: a new or vanished error is a behaviour change to review.
    let mut errors = std::collections::BTreeMap::<&str, usize>::new();
    for diagnostic in &report.diagnostics {
        if diagnostic.severity == lokate_core::Severity::Error {
            *errors.entry(diagnostic.code.as_str()).or_default() += 1;
        }
    }
    let expected = std::collections::BTreeMap::from([
        // Rows `loc-bake` rejects: the same key twice in a table (Intent, Spell x2).
        ("gabkit_duplicate_key", 3),
        // Item1179 (x2 rows, 5 languages) uses an argument the source does not.
        ("gabkit_json_argument_mismatch", 10),
        // Curse2041, Perk1049 and Perk1072 lose an icon in zh-Hans and zh-Hant.
        ("gabkit_icon_mismatch", 6),
        // Translator rows written for another renderer: `{name}` slots and stray tags.
        ("gabkit_invalid_tag", 24),
        ("gabkit_unbalanced_tag", 14),
        ("gabkit_unsupported_tag", 18),
        ("gabkit_unescaped_character", 10),
        // References the sample's JSON and tables do not hold.
        ("missing_json_path", 34),
        ("missing_key", 2),
    ]);
    assert_eq!(errors, expected);

    let original = serde_json::to_value(
        get_row(
            &session,
            path.clone(),
            "general".into(),
            "available-class".into(),
        )
        .unwrap(),
    )
    .unwrap();
    let original_translation = original["values"]["French(fr)"].as_str().unwrap();
    update_translator_cell(
        &session,
        path.clone(),
        "general".into(),
        "available-class".into(),
        "available-class".into(),
        "41388138479865856".into(),
        "French(fr)".into(),
        "Smoke translation".into(),
    )
    .unwrap();
    undo_last(&session, path.clone()).unwrap();
    let restored = serde_json::to_value(
        get_row(
            &session,
            path.clone(),
            "general".into(),
            "available-class".into(),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(restored["values"]["French(fr)"], original_translation);

    assert!(generate_workspace(&session, path.clone(), None).is_err());
    let result = generate_workspace(&session, path, Some(true)).unwrap();
    assert!(result
        .generated_files
        .iter()
        .any(|file| file.kind == "gabkit_localization"));
}
