# Codex Handoff

## Current State

The current work has moved from AI workflow polish into the cache/session
stability refactor. The latest checked commit at the start of this refactor was:

```text
580ab95 ongoing: ai intergration
```

The previous handoff about theme presets is stale. The app now has the main AI
localization pieces in place, with the desktop app as the primary workflow and
no active CLI requirement. Agents should also read `system_design.md` before
changing architecture.

## What Was Built

- Added task `001`: command palette and fixed shortcut support for the Tauri/Svelte desktop app.
- The command palette is frontend-only, opens with `Ctrl/Cmd+K`, and includes app actions, navigation, settings sections, recent workspaces, visible tables/rows, keys, CSV references, JSON references/files, sprites, and styles.
- Palette search uses `nucleo-matcher-wasm` for fuzzy matching, with Vite WASM support via `vite-plugin-wasm` and `build.target = 'esnext'`.
- Added fixed shortcuts for current-view search, navigation history, contextual save, new key, generate, and Escape close behavior.
- Create-key is available from any view; when the user is actively viewing Editor/Formats it auto-fills the current table, and the table field is filterable for large workspaces.
- Added top-layer input gating so covered views, modals, and popups cannot read keyboard, wheel, or pointer input while a higher popup is open.
- Added core history, release, staleness, glossary, and AI context support.
- Added tracked `.lokate/history`, `.lokate/releases`, and `.lokate/ai` data while keeping local db/cache/import/export/snapshot/credential files ignored.
- Added OpenAI-backed AI draft generation through `lokate-ai`.
- Switched AI generation to compact batched requests with no automatic retry.
- Kept AI payloads anonymous: workspace context plus request rows with source text and stale target cells only.
- Added app settings for AI credentials, base URL, model dropdown, glossary, game context, appearance, and styles.
- Added OpenAI API key helper UI.
- Reworked Changes into a compact grid view with fixed language columns and a sticky key column.
- Added stale/missing language previews for changed keys.
- Added AI update for stale changed cells and review controls to keep selected cells, a whole key, or all generated drafts.
- Added publish flow as a separate button that opens a modal.
- Added duplicate CSV path alias handling for `loc.json` tables that share the same output file.
- Adjusted `stylize` handling so it does not change the logical localization value.
- Added `system_design.md` and `.agent/tasks/task-002-cache-refactor.md`.
- Added `lokate-core::cache` for content-addressed JSON derived caches.
- Added a Tauri-managed `WorkspaceSessionStore` so read-heavy commands reuse a
  loaded workspace instead of repeatedly calling `Workspace::load`.
- Removed persistent `workspace_load`; session cold load reads canonical files
  directly, and only derived indexes stay persistent.
- Replaced per-command content hashing with a lightweight session freshness
  snapshot based on relative path, existence, file length, and modified time.
- Added session-only `TextTokenCache`, deduplicated by raw text hash, and wired
  it through validation, reference analysis, preview/resolve, generation, and
  AI context creation.
- Persistent derived caches currently cover `completion_index`,
  `reference_graph`, `json_path_index`, `sprite_catalog`, `history_index`, and
  `stale_report`.

## Files And Areas To Inspect

- `crates/lokate-core/src/history.rs`
- `crates/lokate-core/src/release.rs`
- `crates/lokate-core/src/staleness.rs`
- `crates/lokate-core/src/glossary.rs`
- `crates/lokate-core/src/ai_context.rs`
- `crates/lokate-core/src/cache.rs`
- `crates/lokate-core/src/token_cache.rs`
- `crates/lokate-core/src/generation.rs`
- `crates/lokate-core/src/references.rs`
- `crates/lokate-core/src/validation.rs`
- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-ai/src/lib.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `README.md`
- `todo.md`
- `task/AI_LOCALIZATION_WORKFLOW.md`

## Verification From The AI Work

The implementation was verified during the session with:

```powershell
cargo test -p lokate-core
cargo test -p lokate-ai
cargo test -p lokate-db
cargo check -p lokate-desktop
npm.cmd run build
npm.cmd run tauri -- build
```

The final Tauri build passed after approval for `target\release` writes; the
first sandboxed attempt failed with Windows access denied on
`target\release\.cargo-lock`.

## Open Follow-Ups

1. Run a real interactive desktop smoke test with `LOKATE_PERF_LOG=1` and
   verify repeated validation, references, preview, resolve, and AI context
   paths show token hits and no `workspace_load` cache read/write.
2. Continue the frontend component/store extraction described in
   `system_design.md`.
3. Consider narrower refresh scopes after mutation once performance logs show
   the session reload path is a bottleneck.
4. Test the compact batched AI payload with a real OpenAI key after quota/rate-limit concerns are clear.

