# Flatten Style Definitions Handoff

## Branch / Worktree

- Branch: `main`
- Worktree: `D:\Hexpion\lokate`
- OpenSpec change: `flatten-style-definitions`

## What Changed

- Replaced the nested style-theme map with one flat style-name map across `lokate-core`, the Tauri payload, and the desktop editor.
- Removed style-theme prompts, labels, qualified command IDs, references, and hard-coded default-wrapper lookups.
- Added validated loading for the flat canonical format and a compatibility path for a legacy file with exactly one wrapper object.
- Kept workspace opening read-only; saving Styles writes the flat format through the existing backup and undo flow.
- Flattened both bundled example `style.json` files and updated the usage and system guides.

## Files / Areas Touched

- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-core/src/generation.rs`
- `crates/lokate-core/src/references.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`
- `example/6p05/style.json`
- `example/6p08/style.json`
- `docs/LOKATE_USAGE_GUIDE.md`
- `docs/LOKATE_SYSTEM_GUIDE.md`
- `openspec/changes/flatten-style-definitions/`

## Verification

- `cargo test -p lokate-core` — passed, 69 tests.
- `cargo check -p lokate-desktop` — passed.
- `npm.cmd run build` in `crates/lokate-desktop` — passed.
- Impeccable detector on `App.svelte` — passed with no reported findings.
- `openspec.cmd validate flatten-style-definitions --strict` — passed.
- `git diff --check` — passed (Git emitted existing line-ending conversion warnings only).
- Repository search excluding retained `.worktrees` found no removed wrapper identifier in active code, examples, docs, or the change artifacts.

## Risks / Follow-up

- A `style.json` with multiple historical theme wrappers is intentionally rejected because the product now supports one style collection.
- A legacy single-wrapper file is normalized only after the user explicitly saves Styles.

## Existing Changes Avoided

- Did not alter the user's existing `example/6p08/format/ItemFormat.csv` changes.
- Did not alter the existing untracked handoff, `.worktrees/`, or `example/6p05/.lokate/history/` content.
