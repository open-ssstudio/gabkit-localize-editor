## 1. Session And Command Boundary

- [x] 1.1 Add process-scoped external CSV session state, canonical table-path validation, and start/status/reopen/finish Tauri commands.
- [x] 1.2 Freeze read commands on the loaded session and guard every workspace mutation while external editing is active.
- [x] 1.3 Force a full reload on completion, retain the lock on errors, and clear undo/redo only after success.
- [x] 1.4 Add focused Rust tests for path resolution, lock state, frozen freshness, mutation rejection, reload success, and error recovery.

## 2. Workbench Interaction

- [x] 2.1 Add dirty-row detection and the Save and open, Discard and open, and Cancel decision flow.
- [x] 2.2 Add the active-table Open CSV toolbar action and persistent top-bar external-edit status controls.
- [x] 2.3 Disable all workspace-mutating controls, shortcuts, dialogs, and command-palette actions while preserving read-only navigation.
- [x] 2.4 Restore valid navigation context after reload and refresh all CSV-dependent frontend state.
- [x] 2.5 Harden compact layout, accessible naming/focus, long paths, repeated actions, and actionable reload errors.

## 3. Documentation And Verification

- [x] 3.1 Document the external CSV workflow and recovery behavior in the usage guide; no sample-workspace update is required because existing configured CSVs exercise the feature.
- [x] 3.2 Run `cargo test -p lokate-desktop --lib`, `cargo test -p lokate-core`, `cargo check -p lokate-desktop`, and `npm.cmd run build`.
- [x] 3.3 Run a bounded Impeccable visual review at wide and compact sizes, apply one batched fix pass, and perform at most one confirmation pass.
- [x] 3.4 Run `openspec.cmd validate external-csv-edit-session --strict` and write the implementation handoff with results and limitations.
