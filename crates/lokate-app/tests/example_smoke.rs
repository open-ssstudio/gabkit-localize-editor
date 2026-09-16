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
    assert!(!report.has_errors());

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

    let result = generate_workspace(&session, path, None).unwrap();
    assert!(!result.generated_files.is_empty());
}
