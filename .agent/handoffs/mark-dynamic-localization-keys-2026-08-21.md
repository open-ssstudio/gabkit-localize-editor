# Mark Dynamic Localization Keys

## Branch and worktree

- Branch: `feature/dynamic-localize`
- Worktree: `D:\Hexpion\lokate - Copy`

## What changed

- Replaced table-level dynamic localization opt-in with a persistent per-row `Dynamic` translator CSV column.
- Added atomic single/bulk dynamic-key updates, table-session refresh, and grouped undo/redo through the desktop backend.
- Changed dynamic metadata generation to aggregate only marked keys across the workspace into one schema-version-1 additional file.
- Scoped dynamic validation and forced-generation suppression to marked `(table, key)` pairs and shared dynamic configuration.
- Added the Strings inspector checkbox, row badge, counted filter, and bulk mark/unmark controls with Developer/Translator permissions.
- Updated the starter workspace, README, usage guide, system design, and the new OpenSpec change.

## Main areas touched

- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-core/src/dynamic_schema.rs`
- `crates/lokate-core/src/generation.rs`
- `crates/lokate-core/src/validation.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `crates/lokate-core/templates/starter/`
- `openspec/changes/mark-dynamic-localization-keys/`

## Verification

- `cargo test -p lokate-core`: passed, 104 tests.
- `cargo check -p lokate-desktop`: passed.
- `cargo test -p lokate-desktop --no-run`: passed.
- `cargo test -p lokate-desktop`: binary failed to start on this Windows host with `STATUS_ENTRYPOINT_NOT_FOUND (0xc0000139)` before running tests.
- `npm.cmd run build`: passed.
- Impeccable detector on `App.svelte` and `style.css`: passed with no findings.
- Native Tauri smoke: passed for badge, counted filter, immediate single toggle, bulk mark/unmark, notifications, and selection stability.
- `openspec validate mark-dynamic-localization-keys --strict`: passed.
- `git diff --check`: passed.

## Known notes

- `cargo fmt --all -- --check` still reports two pre-existing wrapping differences in `crates/lokate-core/src/changes.rs`; unrelated lines were not reformatted.
- The first native smoke attempt opened the repository starter directly and created `crates/lokate-core/templates/starter/.lokate/`. Cleanup was denied by the approval reviewer, so the generated untracked directory was intentionally left untouched.
- A separate disposable smoke workspace remains under the Codex visualization root; it is outside the repository.
- The optional stale Impeccable design sidecar was not refreshed.
