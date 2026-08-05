## Why

The Strings tab only lets users act on one localization row at a time, which
makes drafting or deleting a deliberate set of related strings slow and
repetitive. A familiar mailbox-style selection flow will let users assemble a
batch without losing the existing fast single-row editing workflow.

## What Changes

- Add Windows-style row selection to the Strings list, including plain-click
  replacement, Ctrl/Cmd toggling, Shift ranges, reversible drag selection, and
  a toolbar select-visible checkbox with mixed-state feedback.
- Keep single-row navigation and editing direct while making selected rows
  visually distinct and the inspected row strongest within a selected range.
- Replace Translation details with a bulk-action workspace when two or more
  strings are selected.
- Let users choose an AI model and one target language or all target languages,
  preview the request context, and generate reviewable AI drafts for the
  selected rows.
- Let users delete selected strings through one confirmed, undo-grouped batch
  action, with partial-failure reporting.
- Clear or reconcile selection when the active table, tab, or filtered row set
  changes so stale keys cannot be acted on accidentally.

No breaking changes are introduced. Single-row editing, Formats, Changes, and
the existing AI review/accept flow remain available.

## Capabilities

### New Capabilities

- `strings-bulk-actions`: Defines explicit multi-row selection and safe bulk AI
  draft generation and deletion in the Strings tab.

### Modified Capabilities

None. There are no existing canonical OpenSpec capabilities for Strings-tab
selection or bulk actions.

## Impact

- Primary implementation impact: `crates/lokate-desktop/src/App.svelte` and
  `crates/lokate-desktop/src/style.css`.
- Existing `ai_suggest_batch`, `ai_context_prompt`, `delete_row`, and undo-group
  Tauri commands are reused; no new backend or persistence contract is needed.
- Existing workspace files remain compatible and require no migration.
- Verification covers the frontend build, impacted-tab visual checks in the
  relaunched desktop app, keyboard/accessibility states, the Impeccable
  detector, and strict OpenSpec validation.
