# Task 019: Create Key Fields

## Owner

Codex

## Branch

`feature/improve-ui`

## Status

Done

## Goal

Simplify the Create Key composer by removing the optional ID input and placing
the new key field in the row previously occupied by ID.

## Scope

- Keep the table picker first.
- Put the Key field on the following full-width row.
- Remove ID only from Create Key.
- Preserve ID editing for existing non-format rows.

## Verification

- `npm.cmd run build` - passed.
- `git diff --check` - passed.

## Notes

- Table and Key now each occupy a full-width row in Create Key.
- ID remains available when editing an existing non-format row.
