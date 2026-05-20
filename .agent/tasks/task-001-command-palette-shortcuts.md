# Task 001: Command Palette And Fixed Shortcuts

## Owner

Codex

## Branch

`codex/command-palette-shortcuts`

## Status

Done

## Goal

Add a frontend-only command palette and fixed app shortcuts to the Lokate desktop app.

## Scope

- `Ctrl/Cmd+K` opens a searchable command palette.
- Palette includes app actions, navigation, settings sections, recent workspaces, visible tables, and visible rows.
- Palette also includes workspace objects loaded by the app: CSV references, JSON references/files, sprites, and styles.
- Fixed shortcuts cover search, history navigation, contextual save, new key, generate, and Escape closing behavior.
- No backend command API or shortcut persistence changes.

## Notes

- Worktree: `..\lotake-worktrees\codex-command-palette-shortcuts`.
- Updated from `main` commit `9034d41` before implementation.
- Frontend build and browser-preview checks passed.
- Expanded palette search to cover loaded workspace references, JSON, sprites, and styles.
- Added explicit all-workspace `Keys` search from the reference index and refreshes palette indexes when opened.
- Improved fuzzy matching so multi-term and delimiter-split searches can find workspace objects.
- Added command-palette-specific workspace-object scoring and aliases for refs, JSON refs, sprites, keys, and rows.
- Added live workspace completion suggestions while typing in the palette, so fragments like `indent_` can surface matching keys/references.
- Fixed stale palette state by making Svelte reactive dependencies explicit; commands now rebuild after opening/changing workspaces.
- Fixed duplicate keyed-each crashes for workspaces with stylized/non-stylized aliases that produce identical logical command ids.
- Added command palette category tabs, recent-command ranking, keyboard scroll clipping, no-hover active selection changes, global create-key table selection, and rendered previews in palette rows.
- Virtualized command palette result rendering, routed `Ctrl/Cmd+F` to palette search when open, and documented active-modal search focus behavior.
- Removed per-item type labels from command palette rows, gave rendered previews a dedicated right-side column, increased virtual row height, and resolved row reference/format previews from current rows plus indexed workspace references.
- Compacted command palette rows to 60px and made the `New key` action available in both Actions and Keys categories so it remains searchable after narrowing.
- Removed issue search/results from the command palette and routed key preview snippets through recursive CSV/JSON/format resolution before rich-text rendering.
- Kept command palette rows fixed and compact at 54px with extra padding; rendered preview text is clipped to one line instead of resizing rows.
- Added top-layer input gating so covered views/modals/popups do not receive keyboard, wheel, or pointer input while a higher popup is open.
- Replaced the local fuzzy scorer with `nucleo-matcher-wasm` for table, row, reference, and command palette fuzzy matching; Vite now uses `vite-plugin-wasm` with an `esnext` build target for the Nucleo WASM bundle.
- Fixed create-key table targeting so the current table is auto-filled only when the user is actually viewing a table, and replaced the create modal table select with a Nucleo-backed filterable table picker.
