# Task 021 Handoff: Reconcile Metadata-Only Stale Cells

## Branch / Worktree

- Branch: `feature/improve-ui`
- Worktree: current workspace

## What Changed

- Fixed Update all baseline so it includes non-empty target cells whose
  translated-from source revision is older than the current source revision.
- Kept empty target cells classified as missing.
- Added a regression test where the content baseline already matches but stale
  revision metadata remains.

## Files Touched

- `crates/lokate-core/src/changes.rs`
- `.agent/TASKS.md`
- `.agent/tasks/task-021-reconcile-metadata-stale.md`

## Verification

- Focused reconciliation regression test - passed.
- `cargo test -p lokate-core` - passed, 62 tests.
- `npm.cmd run build` - passed.
- `git diff --check` - passed.

## Root Cause

Bulk reconciliation previously considered only source or target content
differences against the scanned baseline. Metadata-only stale cells had no
content difference, so they were skipped and appeared again after Review
refreshed.
