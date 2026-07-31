# Task 020: Review Key And Status Filters

## Owner

Codex

## Branch

`feature/improve-ui`

## Status

Done

## Goal

Let users narrow the Review grid by string key and cell status while preserving
the existing review modes and actions.

## Scope

- Add a key/table search field to Review.
- Add status filters for stale, missing, changed, external, review, AI
  candidates, and AI drafts.
- Apply filters before virtualization and downstream Review actions.
- Make `Ctrl/Cmd+F` focus the Review key filter.
- Preserve responsive behavior.

## Verification

- `npm.cmd run build` - passed.
- `git diff --check` - passed.
- Browser preview loaded without console errors or warnings.

## Notes

- Key search matches both `table#key` and the key itself.
- Cell status and existing Review mode filters are combined.
- Filtering happens before virtualization, AI actions, and selected baseline
  actions are derived.
- `Ctrl/Cmd+F` focuses the key filter in Review.
