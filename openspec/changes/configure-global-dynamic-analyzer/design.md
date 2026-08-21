## Context

`loc.json` is currently a bare array of table metadata, while dynamic localization produces one workspace aggregate. The analyzer name therefore belongs to workspace configuration rather than `FileMetadata`. Existing workspaces and helper paths assume the array form, so the new contract must be additive at load time and preserve raw JSON during table insertion.

## Goals / Non-Goals

**Goals:**

- Configure one analyzer assembly name for the entire workspace.
- Default every workspace to `Game.LocalizationGenerator`.
- Always use Unity's analyzer-specific additional-file filename.
- Preserve legacy array loading without automatic migration.

**Non-Goals:**

- Configure the `LokateDynamic` filename base.
- Add analyzer settings to the desktop UI.
- Change the dynamic payload schema or per-key selection behavior.

## Decisions

### Use a backward-compatible object envelope

The canonical document is `{ "dynamicAnalyzer": "...", "tables": [...] }`. An untagged parser also accepts the legacy table array. Missing global configuration resolves to the default. Table creation recognizes both shapes and preserves their original shape plus unknown root and entry fields.

### Store only the resolved global value

`Workspace` stores the resolved analyzer name; `FileMetadata` no longer owns it. Legacy per-table fields deserialize as unknown fields and are ignored silently. This removes conflicts by construction.

### Validate explicit global configuration

An omitted value uses the default. An explicitly blank or unsafe value is a blocking `dynamic_analyzer_invalid` diagnostic at `loc.json`. Forced generation with this shared configuration error withholds only the dynamic artifact under existing generation safety rules.

### Always publish the analyzer-specific artifact

Marked keys generate `final/LokateDynamic.[AnalyzerName].additionalfile`. The generic path is never selected, but remains a known stale artifact and protected collision path because cleanup could otherwise delete a configured localization output.

## Risks / Trade-offs

- Existing per-table custom analyzer names stop taking effect; the global default wins unless the workspace adopts the envelope and sets an override.
- Supporting two document shapes adds parser and table-insertion branches; focused compatibility tests cover both.

## Migration Plan

Existing array files continue loading unchanged with the default. Projects needing a custom analyzer may manually wrap their entries under `tables` and set the global field. Rollback restores array-only parsing and generic fallback behavior; generated files remain derived.
