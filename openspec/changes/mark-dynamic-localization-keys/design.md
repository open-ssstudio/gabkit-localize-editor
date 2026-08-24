## Context

Translator CSVs are canonical localization data and already own key identity, source text, and translations. `loc.json` describes table-level file behavior. Dynamic selection is row-level product data, while `dynamicAnalyzer` remains a table-level output integration setting. The generator already writes one aggregate additional file and clears stale variants.

## Goals / Non-Goals

**Goals:**

- Keep each key's Dynamic state beside that key in its canonical translator CSV.
- Make single and bulk changes atomic, undoable, keyboard accessible, and visible in dense lists.
- Preserve one deterministic workspace-level additional file.
- Limit dynamic validation and forced-generation suppression to marked keys.

**Non-Goals:**

- Migrate or preserve table-level `isdynamic` behavior.
- Add SQLite state or a separate dynamic metadata file.
- Change ordinary localization CSV outputs or analyzer filename conventions.
- Redesign the Strings workspace beyond the controls needed for this feature.

## Decisions

### Store an optional `Dynamic` CSV column

The loader accepts missing or blank values as false and case-insensitive `true`/`false`. Invalid values produce a warning and behave as false. The writer appends `Dynamic` after language columns and preserves the column once present. New rows default false, rename preserves the value, duplication copies it, and deletion removes it with the row.

A `dynamicKeys` array in `loc.json` was rejected because it separates row identity from row configuration and requires extra rename/delete synchronization. SQLite was rejected because the flag affects source-controlled build output.

### Use a dedicated atomic batch mutation

Core and Tauri expose one set operation accepting a table, a list of keys, and the target boolean. All keys are validated before mutation, the CSV is written once, and the desktop records one undo transaction containing every changed row. Single-key toggles use the same operation.

### Make explicit marking authoritative

Every marked key appears in the schema. Keys without placeholders use their resolved source value and `params: []`; unmarked keys never appear. The generated payload retains `schemaVersion: 1` for compatibility with existing consumers despite this semantic expansion.

### Retain one aggregate artifact and analyzer configuration

Only translator tables containing marked keys contribute schema tables. Their matching `dynamicAnalyzer` values select the analyzer-specific filename and must agree. No marked keys means no artifact and triggers stale-artifact cleanup.

### Scope validation to marked keys

The report tracks marked `(table, key)` identities. Dynamic-only placeholder severity and forced-generation suppression use those identities. Shared analyzer or output-collision errors still suppress the aggregate. Unrelated errors continue to block ordinary generation unless the existing force option is used.

### Use an inspector checkbox plus scan and bulk affordances

The selected-key inspector contains a labeled immediate-save checkbox, marked rows display a textual Dynamic badge, the existing filter includes Dynamic with a count, and multi-selection exposes Mark/Unmark actions. Translator mode can see the state but cannot edit it.

## Risks / Trade-offs

- Adding a reserved CSV column can affect external tools that assume a fixed input width; appending it after languages minimizes disruption and generated localization CSVs remain unchanged.
- Old `isdynamic` workspaces stop generating dynamic metadata until rows are marked; this is intentional and documented.
- Existing schema version 1 consumers must tolerate marked entries with an empty `params` list.

## Rollback

Remove the `Dynamic` column and regenerate. Lokate will clear known dynamic additional files when no marked keys remain. Restoring table-level behavior would require reverting this change rather than a data migration.
