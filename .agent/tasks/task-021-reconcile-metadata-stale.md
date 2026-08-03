# Task 021: Reconcile Metadata-Only Stale Cells

## Owner

Codex

## Branch

`feature/improve-ui`

## Status

Done

## Goal

Make Review's Update all baseline action clear target cells that are stale only
because their stored translated-from source revision is older than the current
source revision.

## Scope

- Include metadata-only stale, non-empty target cells in `all_current`
  reconciliation.
- Preserve missing cells as missing.
- Add a regression test covering a current content baseline with older
  translation revision metadata.
- Verify the frontend refresh path remains unchanged.

## Verification

- Focused `lokate-core` reconciliation regression test - passed.
- `cargo test -p lokate-core` - passed, 62 tests.
- `npm.cmd run build` - passed.
- `git diff --check` - passed.

## Notes

- `all_current` now reconciles non-empty target cells when their stored source
  revision differs from the current source revision, even if the content
  baseline already matches.
- Missing translations remain missing because empty target cells are excluded
  from metadata-only stale reconciliation.
- Review already refreshes `changes_summary` after reconciliation; no frontend
  refresh change was required.
