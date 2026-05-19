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
- Palette also includes workspace objects loaded by the app: CSV references, JSON references/files, sprites, styles, and validation issues.
- Fixed shortcuts cover search, history navigation, contextual save, new key, generate, and Escape closing behavior.
- No backend command API or shortcut persistence changes.

## Notes

- Worktree: `..\lotake-worktrees\codex-command-palette-shortcuts`.
- Updated from `main` commit `9034d41` before implementation.
- Frontend build and browser-preview checks passed.
- Expanded palette search to cover loaded workspace references, JSON, sprites, styles, and issues.
- Added explicit all-workspace `Keys` search from the reference index and refreshes palette indexes when opened.
- Improved fuzzy matching so multi-term and delimiter-split searches can find workspace objects.
- Added command-palette-specific workspace-object scoring and aliases for refs, JSON refs, sprites, keys, rows, and issues.
- Added live workspace completion suggestions while typing in the palette, so fragments like `indent_` can surface matching keys/references.
- Fixed stale palette state by making Svelte reactive dependencies explicit; commands now rebuild after opening/changing workspaces.
- Fixed duplicate keyed-each crashes for workspaces with stylized/non-stylized aliases that produce identical logical command ids.
- Added command palette category tabs, recent-command ranking, keyboard scroll clipping, no-hover active selection changes, global create-key table selection, and rendered previews in palette rows.
- Virtualized command palette result rendering, routed `Ctrl/Cmd+F` to palette search when open, and documented active-modal search focus behavior.
- Removed per-item type labels from command palette rows, gave rendered previews a dedicated right-side column, increased virtual row height, and resolved row reference/format previews from current rows plus indexed workspace references.
- Compacted command palette rows to 60px and made the `New key` action available in both Actions and Keys categories so it remains searchable after narrowing.
