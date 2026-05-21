# Task 005 Handoff: Changes Content Baseline

## Branch / Worktree

- Branch: `codex/changes-content-hashing`
- Worktree: `D:\WS\lotake-worktrees\codex-changes-content-hashing`

## What Changed

- Added `lokate-core::changes` for compact semantic content indexes, tracked
  `.lokate/history/content_index.json`, exact old-value shards under
  `.lokate/history/content_values/`, summary diffing, visible-row value
  hydration, and reconciliation.
- Extended history initialization to create the content scan baseline.
- Added Tauri commands:
  - `changes_summary`
  - `changes_row_values`
  - `changes_reconcile`
- Updated Changes UI to use backend summaries, virtualize grid rows, hydrate
  exact before/now values for visible rows, and expose working-scan modes.
- Added explicit scanned-baseline UX:
  - `Update all baseline` treats current CSV content as reviewed/current.
  - `Update cell` accepts one changed cell from its grid card.
  - `Select`/`Unselect` marks reviewed cells, then `Update selected baseline`
    accepts only those cells.
  - Publish modal includes `Update scanned baseline after publishing`.
- Merged latest `origin/main` (`8601d42`) into the feature worktree. The
  untracked local `example/6p05` copy was discarded first at the user's request,
  so the tracked version from `main` could land cleanly.

## Files / Areas Touched

- `.agent/TASKS.md`
- `.agent/tasks/task-005-changes-content-baseline.md`
- `crates/lokate-core/src/changes.rs`
- `crates/lokate-core/src/history.rs`
- `crates/lokate-core/src/lib.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`

## Verification

- `cargo test -p lokate-core` - passed.
- `cargo check -p lokate-desktop` - passed.
- `npm.cmd run build` from `crates/lokate-desktop` - passed.
- Browser-only Vite preview started on `http://127.0.0.1:1421/` because
  `1420` was already in use.
- In-app browser smoke verified the preview loads and reports no console
  errors.

## Known Risks / Follow-Ups

- Manual smoke testing in the actual desktop app is still recommended,
  especially direct CSV edit -> Refresh -> Update scanned baseline -> Refresh.
- `example/6p05/` is now tracked from `origin/main`.
