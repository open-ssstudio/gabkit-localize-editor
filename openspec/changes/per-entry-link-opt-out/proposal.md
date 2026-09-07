## Why

Marking a translator alias as `linkable` currently makes every row a generated relationship target. Projects need a source-controlled row-level exception for strings that remain valid localization entries but must not appear in runtime link data.

## What Changes

- Add an optional `IsLink` translator CSV column whose missing or blank value inherits the table's existing linked-by-default behavior and whose explicit `false` value opts out one row.
- Exclude opted-out targets from normalized `.link.json` manifests and the derived `LokateLinks.g.cs` output without changing ordinary localization generation.
- Add atomic single- and multi-row Link editing with undo/redo in the desktop inspector.
- Replace the existing Dynamic bulk buttons with compact Unity-style tri-state Dynamic and Link properties above the bulk AI controls.
- Keep `linkSource` format-row behavior unchanged.

Existing workspaces require no migration and remain fully linked until a developer explicitly changes a row. Lokate does not add the column during unrelated edits when it was not already present.

## Capabilities

### New Capabilities

- `per-entry-link-targets`: Canonical per-row link-target overrides, filtered link generation, atomic desktop editing, and mixed-selection inspector behavior.

### Modified Capabilities

None.

## Impact

- `lokate-core`: workspace CSV models and writers, effective alias linkability, row mutations, link-manifest filtering, and tests.
- `lokate-desktop`: Tauri command/undo snapshots plus Svelte inspector state and controls.
- Workspace documentation and the representative `example/6p08` project.
