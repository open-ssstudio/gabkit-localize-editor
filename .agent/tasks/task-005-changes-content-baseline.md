# Task 005: Changes Content Baseline

## Status

Done

## Owner

Codex

## Branch / Worktree

- Branch: `codex/changes-content-hashing`
- Worktree: `D:\WS\lotake-worktrees\codex-changes-content-hashing`

## Goal

Make the Changes view detect direct CSV edits from canonical workspace content,
while keeping refresh fast and hydrating exact old values only for visible rows.

## Scope

- Add a compact content index and exact old-value baseline shards.
- Add backend Changes summary, row-value hydration, and reconciliation commands.
- Update the frontend Changes view to use backend-shaped rows and virtualization.
- Preserve existing release/staleness commands for compatibility.

## Dependencies

- Builds on the session/cache architecture from task 002.

## Conflict Areas

- `crates/lokate-core/src/history.rs`
- `crates/lokate-core/src/release.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`

## Touched Areas

- `.agent/TASKS.md`
- `.agent/tasks/task-005-changes-content-baseline.md`
- `crates/lokate-core/src/changes.rs`
- `crates/lokate-core/src/history.rs`
- `crates/lokate-core/src/lib.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`

## Plan

- [x] Read relevant docs and code.
- [x] Implement core content index, baseline shards, summary diff, hydration, and tests.
- [x] Add Tauri session caches and commands.
- [x] Update Changes frontend with virtualized summary rows and value hydration.
- [x] Run focused verification.
- [x] Update task status and handoff notes.

## Progress Log

- 2026-05-21: Created task in requested worktree.
- 2026-05-21: Added content baseline index/value shards, Changes summary/value/reconcile commands, virtualized Changes rows, visible-row value hydration, and explicit scanned-baseline update UX.
- 2026-05-21: Added per-cell and selected-cell baseline updates so reviewed CSV edits can be accepted without moving the whole baseline forward.
- 2026-05-21: Fetched and merged latest `origin/main` (`8601d42`) into the worktree branch after discarding the untracked `example/6p05` copy as requested.

## Verification

- `cargo test -p lokate-core` - passed.
- `cargo check -p lokate-desktop` - passed.
- `npm.cmd run build` from `crates/lokate-desktop` - passed.
- Browser-only Vite preview is running at `http://127.0.0.1:1421/`; in-app browser smoke found the app loaded with no console errors.

## Handoff

- See `.agent/handoffs/2026-05-21-task-005-changes-content-baseline.md`.
