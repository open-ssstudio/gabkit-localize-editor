# Task 020 Handoff: Review Key And Status Filters

## Branch / Worktree

- Branch: `feature/improve-ui`
- Worktree: current workspace

## What Changed

- Added a Review string-key filter matching keys and `table#key`.
- Added cell-status options for All, Stale, Missing, Changed, External edit,
  Needs review, AI candidate, and AI draft.
- Combined the filters with Needs attention, Changed content, and Release diff
  modes.
- Added filtered/result totals and a filter-specific empty state.
- Made `Ctrl/Cmd+F` focus the Review key filter.
- Applied filters before grid virtualization and filtered Review actions.
- Added responsive desktop, tablet, and compact toolbar layouts.

## Files Touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `.agent/TASKS.md`
- `.agent/tasks/task-020-review-key-status-filters.md`

## Verification

- `npm.cmd run build` - passed.
- `git diff --check` - passed.
- Browser preview loaded without console errors or warnings.

## Known Limitation

- Browser-only preview cannot load native Tauri workspace data, so final filter
  behavior with real stale/missing cells should receive an interactive desktop
  smoke test.
