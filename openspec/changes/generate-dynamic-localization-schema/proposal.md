## Why

Dynamic localization strings currently lose their sample argument types when Lokate compiles named placeholders to positional placeholders. Downstream Roslyn generators and other tools need a stable, machine-readable artifact that preserves both the compiled source string and inferred parameter metadata.

## What Changes

- Add opt-in `isdynamic: true` metadata for translator tables.
- Generate one deterministic `final/LokateDynamic.additionalfile` JSON artifact containing dynamic entries, compiled source-language values, and ordered parameter metadata.
- Infer `int`, `float`, and `bool` from placeholder sample literals; retain unsupported samples as `unknown` and report warnings.
- Preserve existing blocking validation for malformed placeholders and cross-language placeholder mismatches.
- Add optional `dynamicAnalyzer` metadata that selects Unity's `Filename.[AnalyzerName].additionalfile` naming convention instead of the generic filename.
- Add a starter workspace example, desktop generation summary, documentation, and core tests.
- Existing workspaces remain unchanged unless a translator table opts in; no migration is required.
- This change does not implement a consumer Roslyn source generator or modify generated consumer code.

## Capabilities

### New Capabilities

- `dynamic-localization-schema`: Opt-in discovery, validation, deterministic schema generation, and optional Unity/Roslyn additional-file publication for dynamic localization entries.

### Modified Capabilities

None.

## Impact

- `lokate-core`: workspace metadata, validation, schema model/serialization, and generation pipeline.
- `lokate-desktop`: generated-output summary text.
- Starter templates and user/system documentation.
- Generated output gains one JSON-formatted `.additionalfile` only for opted-in workspaces.
- No new runtime dependencies or breaking API changes are intended.
