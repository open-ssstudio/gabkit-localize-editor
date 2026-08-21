## Why

Dynamic localization is currently enabled for an entire translator table, even when only a few keys are consumed through generated dynamic APIs. This produces unnecessary schema entries and makes the opt-in difficult to inspect or maintain beside the strings it affects.

## What Changes

- Replace table-level `isdynamic` behavior with an optional `Dynamic` boolean column on translator CSV rows.
- Expose single-key and bulk Dynamic controls in the desktop Strings workflow.
- Aggregate every marked key across the workspace into exactly one deterministic `LokateDynamic*.additionalfile`.
- Include marked keys without placeholders with an empty parameter list while retaining payload schema version 1.
- Retain analyzer-specific naming through `dynamicAnalyzer`, but consider only tables containing marked keys.
- Remove `isdynamic` from the supported workspace contract without migration or fallback.

## Capabilities

### New Capabilities

- `per-key-dynamic-localization`: Canonical per-key opt-in, editing, validation, and aggregate metadata generation.

### Modified Capabilities

None. The completed table-level capability remains historical; this change replaces its behavior through a new versioned contract.

## Impact

- `lokate-core`: CSV parsing/writing, row models and mutations, validation, dynamic schema generation, starter data, and tests.
- `lokate-desktop`: undoable backend command plus inspector, row badge, filter, and bulk actions.
- User and system documentation: row authoring, schema version 1, analyzer naming, and removal of `isdynamic`.
- Existing `isdynamic` fields become ignored metadata; no automatic migration is performed.
