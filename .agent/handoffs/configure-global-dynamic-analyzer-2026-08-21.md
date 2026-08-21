# Configure Global Dynamic Analyzer Handoff

- Branch: `feature/dynamic-localize`
- Worktree: `D:/Hexpion/lokate - Copy`
- OpenSpec: `configure-global-dynamic-analyzer`

## What changed

- Added the canonical `loc.json` object envelope with a workspace-wide `dynamicAnalyzer` and `tables` array.
- Defaulted missing configuration and legacy array-form workspaces to `Game.LocalizationGenerator`.
- Removed analyzer state from table metadata; legacy per-table analyzer fields are ignored by deserialization.
- Switched dynamic metadata generation to exactly one analyzer-specific file and retained schema version 1.
- Kept generic and previous analyzer artifacts recognizable for collision validation and stale cleanup.
- Updated table creation and desktop cache dependency discovery for both `loc.json` shapes.
- Converted the starter workspace and updated README, usage guide, system design, and OpenSpec documentation.

## Main areas touched

- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-core/src/dynamic_schema.rs`
- `crates/lokate-core/src/generation.rs`
- `crates/lokate-core/src/table_creation.rs`
- `crates/lokate-core/src/starter_workspace.rs`
- `crates/lokate-core/templates/starter/loc.json`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `README.md`, `docs/LOKATE_USAGE_GUIDE.md`, and `system_design.md`
- `openspec/changes/configure-global-dynamic-analyzer/`

## Verification

- `cargo test -p lokate-core` — passed, 108 tests.
- `cargo check -p lokate-desktop` — passed.
- `cargo test -p lokate-desktop --no-run` — passed and produced both test executables.
- `cargo test -p lokate-desktop` — compiled, but the Windows test process could not start (`0xc0000139`, `STATUS_ENTRYPOINT_NOT_FOUND`).
- `npm.cmd run build` in `crates/lokate-desktop` — passed.
- `cargo fmt --all -- --check` — passed.
- `git diff --check` — passed.
- `openspec validate configure-global-dynamic-analyzer --strict` — passed.

## Notes

- The worktree already contained the per-key dynamic localization implementation and its OpenSpec change; this change builds on it and does not revert it.
- The existing untracked starter `.lokate/` generated metadata directory was left untouched.
