## Context

The Strings list is a virtualized/searchable operational surface that currently
uses one `selectedRow` for navigation and one Translation details inspector for
editing. Lokate already exposes batch AI draft generation, single-row context
preview, row deletion, and frontend-controlled undo groups, so the feature can
remain inside the desktop UI without changing canonical CSV storage or Tauri
contracts.

The interaction must distinguish the row being inspected from rows selected for
a batch. It must also preserve Formats behavior, existing keyboard navigation,
anonymous AI payloads, and draft review before canonical values are changed.

## Goals / Non-Goals

**Goals:**

- Add explicit, familiar multi-row selection to Strings without weakening the
  existing single-row editor.
- Make bulk scope, target languages, model, context, and consequences visible
  before an AI or delete action runs.
- Reuse existing batch AI, delete, and undo infrastructure and preserve the
  draft-review workflow.
- Keep selection accessible, filter-aware, table-scoped, and visually legible
  across supported desktop widths and themes.

**Non-Goals:**

- Multi-select in Formats or other tabs.
- Directly accepting AI output into CSV files from the bulk pane.
- Adding a new AI prompt/context data model or sending workspace identifiers to
  the provider.
- Cross-table selection or spreadsheet-style cell ranges.

## Decisions

### Use a separate key-indexed selection state

The frontend will store selected row keys separately from `selectedRow`.
Plain row clicks replace the selection and move the inspector. Ctrl/Cmd-click
toggles one row, Shift-click replaces the selection with an anchored visible
range, and Ctrl/Cmd+Shift-click adds that range. The toolbar retains the only
checkbox for visible select-all and mixed-state feedback. Selection is reset on
table/tab changes and reconciled when rows reload.

Pointer dragging begins from the row surface and toggles the starting row plus
each visible row crossed. Each row changes at most once per gesture: unselected
rows become selected and selected rows become deselected. A movement threshold
preserves ordinary click and double-click behavior.

This is preferred over overloading `selectedRow`, which cannot represent a
batch and would make keyboard navigation mutate batch scope unexpectedly.

### Enter bulk mode at two selected rows

One selected row remains compatible with the normal inspector. At two or more
selected rows, the right pane switches to a dedicated bulk workspace with an
explicit count and a compact selected-row summary. Returning to one row restores
its single-row details.

An always-visible bulk action bar was rejected because it would compete with
the localization editor even when no batch exists.

### Compose status filtering before search and selection

The Strings toolbar exposes one compact filter beside Language. Missing
localization is computed from every language column in the core row summary.
Changed-this-session is computed from currently undoable row transactions and
includes source-language edits and created rows. The status filter narrows the
row search input before the visible-row checkbox computes checked and mixed
state, so select-all always acts on the exact list the user can see.

This is preferred over inspecting every row from the frontend, which would add
one command per string, and over tracking only UI clicks, which would drift
after Undo and Redo.

### Generate a Cartesian row/language cell set through the existing batch API

The language scope offers one target language or all target languages for the
active table. The UI expands selected rows into `{table, key, language}` cells
and sends them through the existing `ai_suggest_batch` path, which already
deduplicates pending drafts and keeps internal identifiers out of provider
payloads. Generated output remains pending and is reviewed in Changes.

A new backend command was rejected because it would duplicate stable batching,
provider selection, draft storage, and validation behavior.

### Preview representative effective context without preflighting every cell

Context preview uses the existing `ai_context_prompt` command for the first
selected row and effective target language, labels it as representative, and
shows the selected batch scope alongside it. This proves which workspace,
glossary, language-policy, and source context shape the request without issuing
an expensive context request for every selected cell.

### Delete sequentially inside one undo group

After a count-specific confirmation, selected keys are deleted through the
existing `delete_row` command inside one frontend undo group. Successful keys
are removed from selection and reference completion; failures are retained and
reported. This keeps the operation recoverable while allowing valid deletes to
finish if one row fails.

A transactional backend delete command was deferred because canonical CSV
writes already create snapshots and the existing undo-group mechanism provides
the product-level recovery contract.

## Risks / Trade-offs

- [All-languages scope can create a large AI request] -> Show the resulting cell
  count next to the action and rely on the existing chunked batch command and
  blocking progress modal.
- [A row can disappear after an external edit] -> Reconcile selected keys on
  every row reload and report delete failures rather than acting on stale state.
- [Selected and inspected states can be confused] -> Use a selected-row fill,
  a stronger active-row treatment, correct `aria-selected` state, and explicit
  inspector copy.
- [Representative context is not every cell's full prompt] -> Label it clearly
  and list the full row/language scope; do not imply it is a byte-for-byte batch
  payload preview.

## Migration Plan

No data migration is required. The feature is frontend state layered over
existing commands. Rollback consists of reverting the Svelte/CSS changes; AI
draft and workspace file formats remain unchanged.

## Open Questions

None for this scope. Cross-table and spreadsheet-style cell-range selection can
be evaluated as a separate change if real workflows require them.
