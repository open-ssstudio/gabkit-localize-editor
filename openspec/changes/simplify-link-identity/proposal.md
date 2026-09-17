## Why

Normalized link configuration currently exposes two identity controls that are
easy to misconfigure: target `idSource` and source `idPattern`. Lokate already
has stable CSV row keys, and generated C# requires numeric source identities, so
the common workflow can be deterministic without project-authored identity
expressions.

## What Changes

- Make `linkable` and `linkSource` type-only metadata.
- Always emit the referenced target row's `Key`.
- Derive a source ID from the first contiguous ASCII digit sequence in each
  format-row key and merge rows that derive the same ID.
- Keep the generated integer-source C# API unchanged.
- Remove identity controls from table creation and document the migration.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `keyword-link-manifests`: Simplifies target and source identity derivation to
  deterministic key-based rules.
- `workspace-table-creation`: Emits type-only normalized link metadata.

## Impact

- Changes `loc.json` link metadata, core link discovery, and table-creation
  request types.
- Removes two fields from the desktop new-table flow.
- Existing `idSource` and `idPattern` JSON properties remain loadable as unknown
  fields but no longer affect output.
- Workspaces that selected CSV `Id` values or custom source captures migrate to
  target keys and first-number source extraction.
