# Task 009: Progressive Mastery Product Redesign

## Owner

Codex

## Branch

`feature/improve-frontend`

## Status

Done

## Goal

Reorganize the desktop product around the core localization workflow so new
users can understand the next step quickly while regular and expert users keep
fast access to every existing capability.

## Scope

- Replace the feature-flat application chrome with goal-oriented navigation.
- Make workspace context and the current task clearer.
- Turn Home into a useful start/overview experience.
- Keep supporting tools discoverable in a dedicated expandable tool group.
- Move dense batch operations behind intentional disclosure where appropriate.
- Preserve keyboard shortcuts, command palette access, themes, role switching,
  and all existing workflows.
- Document the screen-by-screen product rationale.

## Verification

- `npm.cmd run build` - passed.
- Browser preview at the default desktop width - passed.
- Browser preview at 900 x 700 - passed.
- Tools disclosure and grouped Settings navigation - passed.
- Browser console error check - no errors.
- `git diff --check` - passed.

## Notes

- This pass does not change backend commands, canonical workspace data, or AI
  request behavior.
- Existing features remain accessible through contextual actions, the workspace
  menu, navigation, settings, or the command palette.
- Browser-only QA covers the empty workspace, Tools menu, compact layout, and
  Settings. A loaded workspace still requires an interactive Tauri smoke test.
