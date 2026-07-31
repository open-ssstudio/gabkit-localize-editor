# Task 017 Handoff: JSON Path Autocomplete

## Branch / Worktree

- Branch: current workspace
- Worktree: `D:\Hexpion\lokate - Copy`

## What Changed

- Added JSON-only, cursor-aware completion for localization editor fields.
- Typing either `json.` or `[json.` now opens the workspace JSON path menu.
- Suggestions are hierarchical: files, object keys, and array indexes appear
  one level at a time.
- Branch selection appends a dot and immediately offers its children.
- Scalar selection writes canonical `[json.file.path]` syntax and closes the
  token.
- Leaf rows display the scalar preview already produced by the backend
  completion/render index.
- Keyboard controls support Up, Down, Enter, Tab, and Escape; mouse selection
  is also supported.
- Added focused tests for JSON-only filtering, hierarchical traversal,
  canonical insertion, closing-bracket replacement, and path-case correction.
- Updated segment filtering to include substring matches. Searching `1001`
  now includes keys such as `M01001` and `item_1001`, with matches nearer the
  beginning of the key ranked first.

## Files Touched

- `.agent/TASKS.md`
- `.agent/tasks/task-017-json-path-autocomplete.md`
- `.agent/handoffs/2026-07-31-task-017-json-path-autocomplete.md`
- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `crates/lokate-desktop/src/lib/utils/jsonCompletion.js`
- `crates/lokate-desktop/src/lib/utils/jsonCompletion.test.js`

## Verification

- `node --test src/lib/utils/jsonCompletion.test.js` - passed (5 tests).
- `npm.cmd run build` - passed.
- `git diff --check` - passed.
- The browser-only frontend loaded successfully. It cannot invoke Tauri
  workspace commands, so the workspace-backed interaction was not manually
  exercised in that preview.

## Risks / Follow-up

- A real Tauri desktop smoke test is still useful for visual placement across
  different editor panel sizes.
- The existing unrelated modification to
  `crates/lokate-desktop/src-tauri/Cargo.toml` was intentionally left untouched.
