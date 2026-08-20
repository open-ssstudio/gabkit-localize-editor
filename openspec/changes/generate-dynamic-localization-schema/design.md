## Context

Lokate already parses brace placeholders and compiles translator source values to positional placeholders while generating CSV output. That compilation currently exists only in the generated CSV, so a build-time consumer cannot discover argument count or types without reparsing localization sources. Unity Roslyn analyzers can consume non-C# inputs, but Unity discovers them only when they are under `Assets` and use the `Filename.[AnalyzerName].additionalfile` convention.

The feature crosses workspace metadata, validation, core generation, starter assets, documentation, and the desktop generation summary. CSV and JSON files remain canonical; no database state is introduced.

## Goals / Non-Goals

**Goals:**

- Opt translator tables into dynamic metadata with `isdynamic: true`.
- Emit a deterministic aggregate JSON contract with each entry's key, compiled source value, and ordered parameters.
- Infer a small, predictable v1 type set from sample literals.
- Let Unity consumers opt into an analyzer-specific `.additionalfile` copy without changing the JSON payload.
- Reuse Lokate's existing placeholder parser and positional compilation behavior.

**Non-Goals:**

- Implement a Roslyn source generator or define its generated C# API.
- Infer domain-specific or arbitrary CLR types.
- Change how ordinary translator tables generate CSV files.
- Make SQLite or desktop state canonical for dynamic localization.

## Decisions

### Use sample literals inside existing brace syntax

`{10.0}`, `{3}`, and `{true}` infer `float`, `int`, and `bool`. This preserves the user's current authoring format and reuses the existing parser. Typed names such as `{damage:float}` were rejected because they introduce a second placeholder grammar and require migrations.

### Emit one versioned aggregate schema

Lokate writes `final/LokateDynamic.schema.json` with `schemaVersion`, `sourceLanguage`, and tables containing `key`, `source`, `output`, and dynamic `entries`. Each entry contains `key`, compiled positional `value`, and `params`; each parameter contains `index`, `sourceToken`, and `dataType`.

An aggregate was chosen over one artifact per table so consumers register one stable input and can validate key identity with table context. Tables and entries are sorted deterministically. Only entries with at least one placeholder are included.

### Share positional compilation with CSV generation

Schema values use the same first-occurrence, distinct-token mapping as generated translator CSV values. Repeated identical sample tokens reuse an index. The value also passes through normal Lokate reference/style resolution so it matches the generated source-language cell.

### Keep v1 inference narrow

- Case-insensitive `true` or `false` becomes `bool`.
- A signed whole literal representable by `i32` becomes `int`.
- A finite decimal or exponent literal representable by `f32` becomes `float`.
- Everything else becomes `unknown` and emits a warning while remaining in the schema.

Unknown values remain visible rather than suppressing the artifact, allowing consumer tools to decide their own fallback. Malformed braces, missing source values, conflicting dynamic configuration, and placeholder mismatches remain errors. When generation is forced with validation errors, Lokate still withholds a schema affected by dynamic-table errors so a consumer never receives a misleading contract.

### Publish Unity input as an optional byte-identical companion

An opted-in entry may set `dynamicAnalyzer` to the analyzer assembly name. All dynamic tables that specify it must agree. Lokate then writes `final/LokateDynamic.[AnalyzerName].additionalfile` with exactly the same JSON bytes as the schema. Keeping JSON as the content format avoids maintaining a second contract; the suffix exists solely for Unity discovery.

A fixed analyzer name was rejected because Lokate cannot know the consumer assembly name. Generating C# as an intermediate trigger was rejected because Roslyn supports additional files directly and JSON remains easier for non-Roslyn tools.

### Generate only for opted-in workspaces

Workspaces without `isdynamic: true` do not gain new output. Removing all opt-ins clears previously generated known dynamic artifacts when their paths can be recovered from the prior schema metadata. This avoids stale code-generation inputs while preserving backward compatibility.

## Risks / Trade-offs

- [Sample values can be ambiguous, especially repeated identical literals] → Match Lokate's existing distinct-placeholder behavior and document it explicitly.
- [A consumer expects `double` or a wider integer] → Keep `schemaVersion: 1`, emit `unknown` outside the narrow contract, and evolve through a future version.
- [Unity analyzer names are configured incorrectly] → Validate the value as a safe filename suffix and document that it must equal the analyzer assembly name exactly.
- [Forced generation could publish invalid metadata] → Suppress dynamic artifacts when errors belong to opted-in tables even if unrelated outputs are forced.
- [A stale optional companion survives an abrupt manual edit] → Record its relative path in the aggregate schema so later generation can identify and clear it.

## Migration Plan

Existing workspaces require no migration. Authors add `isdynamic: true` to selected translator entries and optionally add `dynamicAnalyzer`. Rollback consists of removing those fields and regenerating; Lokate clears the known generated dynamic artifacts. Generated files remain derived output and must not become canonical inputs.

## Open Questions

None for schema version 1. The consuming generator's C# API is intentionally deferred.
