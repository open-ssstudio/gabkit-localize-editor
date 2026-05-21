# Task 002: Cache-First Stability Refactor

## Owner

Codex

## Branch

current workspace

## Status

In Progress

## Goal

Implement the cache-first refactor plan: add agent-facing architecture docs,
core cache primitives, a desktop workspace session cache, and performance-focused
backend/frontend boundaries without changing canonical workspace storage.

## Scope

- Add `system_design.md`.
- Add `.lokate/cache/v1` cache infrastructure in `lokate-core`, excluding
  whole-workspace persistence.
- Add Tauri workspace session caching in `lokate-desktop/src-tauri`.
- Move repeated read-only commands away from repeated `Workspace::load`.
- Keep command names and user-visible workflows stable.
- Preserve current syntax as `Lokate Syntax v1`.

## Verification

- `cargo test -p lokate-core` - passed
- `cargo test -p lokate-ai` - passed
- `cargo test -p lokate-db` - passed
- `cargo check -p lokate-desktop` - passed
- `npm.cmd install` - passed after sandbox escalation for the user npm cache
- `npm.cmd run build` - passed
- `npm.cmd run tauri -- build` - passed after sandbox escalation for
  `target\release` writes

## Notes

- Existing sample workspace/output changes are unrelated and must not be
  reverted.
- Cache files are disposable, schema-versioned, content-addressed, and ignored
  by Git.
- Added `system_design.md` as the architecture source of truth.
- Added `lokate-core::cache` with content-addressed JSON cache primitives,
  atomic writes, schema keys, file fingerprints, and pruning.
- Added desktop `WorkspaceSessionStore` and cache-backed read paths for
  workspace open, validation, rows, row detail, previews, refs, JSON files,
  completions, stale report, releases/history, and AI context/draft reads.
- Removed the persistent `workspace_load` path. Session cold load now uses
  `Workspace::load` directly.
- Added lightweight session freshness snapshots using relative path, existence,
  file length, and modified time. Full content fingerprints are now computed
  only when persistent derived caches need them.
- Added session-only `TextTokenCache`, now populated lazily from hot paths and
  reused by validation, reference graph generation, preview/resolve,
  generation, and AI context creation. Profiling showed eager full-workspace
  token indexing added substantial open-time cost on the sample workspace.
- Added persistent cache entries for `completion_index`, `reference_graph`,
  `json_path_index`, `sprite_catalog`, `history_index`, and `stale_report`.
- Added conservative refresh scopes for mutating desktop commands. The current
  implementation invalidates whole sessions for table/JSON/style writes; finer
  partial refresh remains a follow-up.
- Started the frontend architecture split with `src/lib/api/tauriClient.js`,
  `src/lib/utils/fuzzy.js`, `src/lib/utils/virtualList.js`, and
  `src/lib/utils/jsonEditor.js`, and `src/lib/components/NotificationStack.svelte`.
- Removed remaining avoidable `Workspace::load` calls from desktop commands.
  Direct workspace loading now happens at session load only; mutating commands
  clone the current session workspace and refresh after canonical writes.
- JSON editor navigation now uses backend path line hints before falling back to
  local text scanning.
- Fixed release blank-window risk by allowing WASM in the Tauri production CSP
  and making the Nucleo matcher lazy with a JS fallback.
- Verified `npm.cmd run tauri -- build` passes and launched the rebuilt release
  executable; it stayed running after startup.
- Recent performance pass moved validation, completion, and JSON loading off
  the blocking workspace-open path; command-palette completion queries are now
  bounded; row inspection and Changes row details use batched backend commands.
- Remaining large phases: full frontend component/store extraction,
  command/state store extraction, and deeper in-app performance measurement
  with `LOKATE_PERF_LOG=1`.
