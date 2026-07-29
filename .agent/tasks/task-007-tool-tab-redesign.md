# Task 007: Tool Tab Redesign

## Owner

Codex

## Branch

`feature/improve-frontend`

## Status

Done

## Goal

Give Formats, References, JSON data, and Sprites one obvious purpose and one
clear primary action while preserving their full specialist functionality.

## Scope

- Apply a consistent tool header and workspace pattern.
- Reframe labels around user goals instead of data structures.
- Group supporting controls near the work they affect.
- Move technical metadata, recursive analysis, and destructive actions behind
  intentional disclosure.
- Improve empty states and first-use guidance.
- Preserve commands, keyboard behavior, and backend contracts.

## Verification

- `npm.cmd run build` - passed without Svelte warnings.
- Browser preview at the default desktop width - passed.
- Browser preview at 900 x 700 - passed.
- Formats, References, JSON data, and Sprites empty states - passed.
- Tools menu closes after navigation - passed.
- Browser console error check - no errors.
- `git diff --check` - passed.

## Notes

- This task builds on the progressive-mastery shell from task 006.
- No localization data format or backend behavior should change.
- Browser-only QA cannot render loaded workspace data; selected-file,
  selected-format, reference-results, and selected-sprite states should receive
  an interactive Tauri smoke test.
