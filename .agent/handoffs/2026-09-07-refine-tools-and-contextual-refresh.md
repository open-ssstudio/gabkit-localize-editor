# Refine Tools And Contextual Refresh

## Branch / workspace

- Branch: `codex/default-empty-link-targets-to-int`
- Workspace: `D:\Hexpion\lokate - Copy`
- Implemented directly in the current checkout at the user's request; no worktree or integration action was created.

## What changed

- Made the Focus Rail Tools disclosure manually controlled. It now changes state only when its trigger is clicked or when Escape is pressed from inside the disclosure; outside clicks and tool navigation leave it open.
- Added a compact contextual refresh button beside the workspace identity. Translation and Formats refresh the selected table; all other views refresh the workspace.
- Added discard confirmation that lists the unsaved editors affected by the selected refresh scope.
- Added backend `refresh_table` and `refresh_workspace` commands that force disk reloads, preserve undo state, replace cached sessions only after a successful reload, and reject refreshes during an external CSV edit.
- Preserved the selected row, sprite, JSON file, and style file when the refreshed data still contains them, and invalidated/reloaded derived validation and completion data.
- Added an authored refresh icon, accessible labels/loading states, compact-width flyout correction, reduced-motion behavior, documentation, and OpenSpec change `refine-tools-and-contextual-refresh`.

## Main files

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/lib/components/FocusRail.svelte`
- `crates/lokate-desktop/src/lib/components/Icon.svelte`
- `crates/lokate-desktop/src/lib/utils/manualDisclosure.js`
- `crates/lokate-desktop/src/lib/utils/manualDisclosure.test.js`
- `crates/lokate-desktop/src/lib/utils/refreshContext.js`
- `crates/lokate-desktop/src/lib/utils/refreshContext.test.js`
- `crates/lokate-desktop/src/style.css`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `docs/LOKATE_USAGE_GUIDE.md`
- `openspec/changes/refine-tools-and-contextual-refresh/`

## Verification

- `node --test`: passed, 30 tests.
- `npm.cmd run build`: passed, 132 modules transformed.
- `cargo fmt --all -- --check`: passed.
- `cargo check -p lokate-desktop`: passed.
- `cargo test -p lokate-desktop --no-run`: passed; both desktop test executables compiled.
- `cargo test -p lokate-desktop`: blocked before the harness starts by the host Windows loader with `0xc0000139 (STATUS_ENTRYPOINT_NOT_FOUND)`. The same failure was reproduced with an unchanged pre-existing desktop test, so this is not specific to the new tests.
- `openspec validate refine-tools-and-contextual-refresh --strict`: passed.
- `git diff --check`: passed (only Git's existing LF-to-CRLF warnings).
- Impeccable detector: passed without findings.
- Browser interaction smoke test: verified manual open, persistence through outside/navigation clicks, Escape dismissal with focus restoration, and full flyout visibility at wide and 720 px layouts.

## Known risks / follow-up

- The Tauri desktop tests need to be executed on a Windows environment where the WebView loader can start the test binary; compilation succeeds here, but runtime assertions could not execute.
- The browser-only preview cannot invoke Tauri commands, so the refresh button's live workspace path was verified through unit/backend coverage and compilation rather than an end-to-end native-app smoke test.
- No unrelated user or agent changes were reverted, and no commit or push was performed.
