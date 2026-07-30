# Task 007 Handoff: Blocking AI Operation Overlay

## Branch

`feature/add-ai-sign-in`

## What Changed

- Added a dedicated `runAi` operation controller around every network-backed AI
  generation command.
- Added a full-screen modal progress layer with operation-specific copy,
  provider, model, an indeterminate progress bar, and spinner.
- Added the AI operation as the highest-priority input layer so pointer and
  keyboard actions cannot reach the underlying app.
- Focus moves to the progress dialog when a request starts.
- The operation state clears from a `finally` block on success or failure.
- Added reduced-motion behavior.
- Added disabled states to AI triggers that previously remained semantically
  enabled during a request.

## Covered Actions

- Single translation draft.
- Batched stale/selected translation drafts.
- Glossary creation.
- Glossary translation, both all terms and selected terms.
- Game-context generation.

Local draft acceptance/rejection and AI-context preview do not invoke a model,
so they retain the existing lightweight busy behavior.

## Files Touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `task/AI_LOCALIZATION_WORKFLOW.md`
- `.agent/tasks/task-007-ai-operation-overlay.md`
- `.agent/TASKS.md`

## Verification

- `npm.cmd run build`: passed without accessibility warnings.
- Browser QA at 1280x720 confirmed focus, dialog semantics, centered layout,
  readable content, provider/model metadata, and z-index blocking.
- Source audit confirmed all five generation command families use `runAi`.
