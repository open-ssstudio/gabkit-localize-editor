## Context

`loc.json` declares translator aliases as linkable, while translator CSV rows own canonical key identity. Link generation currently accepts every resolved row in a linkable table. The desktop already has a proven per-row `Dynamic` mutation and undo path, but its multi-selection UI uses separate buttons instead of a mixed-value property control.

## Goals / Non-Goals

**Goals:**

- Keep linkable tables linked by default while storing explicit row exceptions beside the row.
- Preserve exact inherited versus explicit state through writes and undo/redo.
- Filter both JSON and C# relationship outputs from the same normalized graph.
- Present Dynamic and Link as compact, accessible single- and multi-selection properties.

**Non-Goals:**

- Control `linkSource` format rows or change source-ID ownership.
- Add Link filters or row badges.
- Change the manifest schema, ordinary localization output, or AI behavior.

## Decisions

### Store a tri-state override in `IsLink`

`StringEntry` stores `Option<bool>`: `None` means inherit, `Some(true)` explicitly includes, and `Some(false)` excludes. Missing or blank CSV cells load as `None`; invalid cells warn and also inherit. The writer preserves a present `IsLink` column, appends it after `Dynamic`, and writes inherited cells as blank. A dedicated table flag prevents unrelated edits from adding the column.

A `loc.json` exclusion array was rejected because it separates row state from canonical row identity and complicates rename/delete synchronization. A plain boolean was rejected because it cannot preserve a blank inherited cell through undo and rewrite.

### Derive effective linkability across aliases

Workspace helpers identify whether a canonical loaded table has any configured alias that is explicitly `linkable` or uses legacy `stylize` inference. Row summaries materialize an effective boolean only when the table is linkable; retained `IsLink` values on an unconfigured table are inactive.

Storing only the first loaded alias's flag was rejected because duplicate aliases can share one CSV and a later alias may provide the effective link configuration.

### Filter resolved targets before graph insertion

After a reference resolves to a real target row, link discovery checks the row override. An opted-out row contributes no target and no unresolved-target diagnostic. The owning source remains present under the existing empty-target contract, and C# generation consumes the already-filtered manifest report.

### Reuse atomic row mutation and native mixed checkboxes

Core and Tauri add one batch Link setter mirroring Dynamic: validate the whole selection, write once, refresh once, and record one undo transaction. The inspector uses native checkboxes with the DOM `indeterminate` property. All selected values render checked, none render empty, and mixed render a dash; clicking mixed or empty sets all true, while clicking checked sets all false.

Separate Mark/Unmark buttons were rejected because they consume more inspector space and do not match the requested Unity property behavior.

## Risks / Trade-offs

- External tools may treat a new CSV column as unexpected. → Add it only after an explicit Link edit and keep it after all language and Dynamic columns.
- Invalid values could silently remove runtime links. → Warn and inherit linked=true instead of treating invalid input as false.
- Alias configuration can be inconsistent. → Reuse effective alias resolution and leave existing configuration diagnostics authoritative.
- Checkbox state could be unclear without color. → Use the native check, empty, and indeterminate marks plus textual counts and accessible mixed state.

## Migration Plan

No migration is required. Existing rows have no override and remain linked. Rollback consists of removing the optional `IsLink` column; generated link artifacts return to table-wide behavior on the next Generate action.

## Open Questions

None.
