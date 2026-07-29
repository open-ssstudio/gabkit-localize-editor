# Task 007: Blocking AI Operation Overlay

## Owner

Codex

## Branch

`feature/add-ai-sign-in`

## Status

Done

## Goal

Show an accessible full-screen loading state for every network-backed AI
generation action and prevent other app actions until the request completes or
fails.

## Scope

- Add a dedicated AI operation controller separate from generic app busy state.
- Cover single draft, batch draft, glossary creation, glossary translation, and
  game-context generation.
- Display the current operation, provider, and model.
- Block pointer and keyboard interaction while the operation is active.
- Always release the overlay on both success and failure.
- Respect reduced-motion preferences.

## Verification

- `npm.cmd run build` passed without Svelte accessibility warnings.
- Confirmed all five network-backed generation commands are called inside
  `runAi`.
- Browser QA at 1280x720 confirmed:
  - the dialog receives focus;
  - the correct title, detail, provider, and model are exposed;
  - the blocker is above the existing app and notification layers;
  - the loading card remains centered and readable.
- Confirmed `runAi` clears the operation state in `finally`, including request
  failures.

## Handoff

See `.agent/handoffs/2026-07-29-task-007-ai-operation-overlay.md`.
