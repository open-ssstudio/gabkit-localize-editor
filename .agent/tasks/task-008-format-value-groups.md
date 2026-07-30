# Task 008: Grouped Format Value Editing

## Owner

Codex

## Branch

current workspace

## Status

Done

## Goal

Make the format-table Edit Value composer detect every top-level format call,
keep each source and its arguments together, and allow groups to be added or
removed while keeping the rendered preview and saved value in sync.

## Scope

- Parse multiple top-level `[:[table#key]::arg: ]` calls from one format cell.
- Model each detected call as its own source/args group.
- Add group add/remove controls to the format composer.
- Rebuild the canonical cell value and rendered preview from the ordered groups.
- Grow the Rendered box to match the resolved output's explicit line count.
- Keep the Rendered preview at the top of the composer and sticky while its
  editable content scrolls.
- Preserve text-mode editing for values that are not a sequence of format calls.

## Verification

- `npm.cmd run build` - passed.
- `git diff --check` - passed.

## Notes

- The existing `crates/lokate-desktop/src-tauri/Cargo.toml` modification is
  unrelated and must not be changed.
