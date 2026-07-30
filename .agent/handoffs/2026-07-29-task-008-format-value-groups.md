# Task 008 Handoff: Grouped Format Value Editing

## Branch / Worktree

- Branch: current workspace
- Worktree: `D:\Hexpion\lokate - Copy`

## What Changed

- The format-table Edit Value composer now parses every top-level format call
  in a cell instead of treating the full multiline value as one call.
- Each detected call is displayed as an ordered source group with its own
  source reference, source preview, and argument values.
- Added controls to add and remove source groups.
- The canonical format value is rebuilt by joining the ordered calls with
  newlines, and the existing preview resolver receives that complete value so
  Rendered updates after source, argument, add, or remove changes.
- The composer Rendered box now grows with the resolved output's explicit
  newline count instead of retaining a single-line minimum height.
- The Rendered preview and language controls now appear above the editable
  fields and remain sticky while the composer body scrolls.
- Text mode remains available for values that should be edited as raw text.

## Files Touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `.agent/TASKS.md`
- `.agent/tasks/task-008-format-value-groups.md`
- `.agent/handoffs/2026-07-29-task-008-format-value-groups.md`

## Verification

- `npm.cmd run build` - passed.
- `git diff --check` - passed.

## Risks / Follow-up

- No interactive Tauri smoke test was run; the production frontend build is
  clean.
- Group mode intentionally applies only when the complete trimmed value is a
  sequence of top-level format calls separated by whitespace. Mixed free text
  remains in Text mode.

## Unrelated Changes Avoided

- Preserved the pre-existing modification to
  `crates/lokate-desktop/src-tauri/Cargo.toml`.
