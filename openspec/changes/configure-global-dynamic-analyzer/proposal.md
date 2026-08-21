## Why

Dynamic metadata is one workspace-level artifact, but its analyzer assembly name is currently repeated on contributing table entries. This permits conflicts and leaves workspaces without a Unity-compatible filename when the optional table setting is absent.

## What Changes

- Make `dynamicAnalyzer` a workspace-wide `loc.json` setting with default `Game.LocalizationGenerator`.
- Introduce a canonical object envelope containing `dynamicAnalyzer` and `tables`, while continuing to accept legacy array-form `loc.json` files.
- Remove per-table analyzer behavior and silently ignore legacy per-table fields.
- Always emit the analyzer-specific `final/LokateDynamic.[AnalyzerName].additionalfile`; retain generic-file recognition only for cleanup and collision safety.
- Preserve per-key aggregation and payload `schemaVersion: 1`.

## Capabilities

### New Capabilities

- `global-dynamic-analyzer`: Defines workspace-wide analyzer configuration, compatibility parsing, validation, and deterministic artifact naming.

### Modified Capabilities

- None.

## Impact

- `lokate-core`: `loc.json` parsing, workspace model, dynamic generation and validation, table creation, starter data, and tests.
- `lokate-desktop`: workspace dependency discovery for both supported `loc.json` shapes.
- Documentation: canonical configuration, default analyzer, generated path, and legacy compatibility.
- Existing array-form workspaces are not rewritten and automatically use the default analyzer.
