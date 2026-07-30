# Task 018: Shell Seam And Modal Layering

## Owner

Codex

## Branch

`feature/improve-ui`

## Status

Done

## Goal

Reconnect the primary workflow navigation to the Lokate header and ensure the
Formats source editor modal covers the complete application shell.

## Scope

- Remove the visible margin between the header and primary navigation.
- Preserve clear header/navigation separation without overlap.
- Raise composer and nested modal backdrops above shell navigation.
- Keep desktop and narrow layout heights stable.

## Verification

- `npm.cmd run build` - passed.
- `git diff --check` - passed.
- Browser geometry checks at `1280x820` and `390x844` - passed.
- Header/navigation gap measured at `0px` in both layouts.
- No horizontal page overflow at either width.

## Notes

- Replaced the detached 56px navigation row with a connected 48px desktop row
  and 46px compact row.
- Raised composer backdrops above the header and navigation stacking levels.
- Kept command palette and nested dialogs above the base composer layer.
