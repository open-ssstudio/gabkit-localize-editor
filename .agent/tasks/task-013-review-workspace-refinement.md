# Task 013: Review Workspace Refinement

## Owner

Codex

## Branch

`feature/improve-frontend`

## Status

Done

## Goal

Make Review visually quieter and more task-focused while keeping its status,
selection, release, AI, history, and undo capabilities intact.

## Scope

- Show selection actions only when the relevant selection exists.
- Consolidate view modes and release context into a compact review header.
- Close dropdown-style `details` menus when clicking outside.
- Move key history and session undo into a non-obstructive disclosure.
- Improve top navigation alignment so Overview, Strings, and Review remain clear
  beneath the app header at compact sizes.
- Preserve existing backend commands, keyboard behavior, and review workflows.

## Verification

- `npm.cmd run build` - passed without warnings.
- `git diff --check` - passed.
- Browser QA at `1280x900` and `390x844` - passed.
- Top navigation alignment, responsive workflow layout, and outside-click
  dropdown dismissal - visually and interactively checked.

## Notes

- Builds directly on task 012 and must preserve its uncommitted frontend work.
- Browser-only QA cannot populate a real workspace because native Tauri
  commands are unavailable; the live Review grid should receive a final Tauri
  smoke test with representative localization data.
