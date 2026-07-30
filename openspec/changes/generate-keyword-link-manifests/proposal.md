## Why

Lokate can resolve cross-table references while generating localized output, but it does not turn those references into machine-readable gameplay relationships. Projects therefore maintain linked-keyword files by hand, even though the configured format tables already contain the source-of-truth links between items, keywords, buffs, and other project-defined element types.

## What Changes

- Add project-level link metadata that declares which configured table aliases represent linkable element types and how format-row keys map to owning element IDs.
- Scan every configured localization format table and collect references to linkable elements, including links between elements of the same type.
- Generate deterministic normalized JSON containing source elements and typed target elements.
- Generate a `.link.json` companion as part of the existing Generate action for each format table configured as a link source, preserving the localization output's base name (for example, `final/ItemLocalize.csv` becomes `final/ItemLocalize.link.json`).
- Aggregate every valid manifest into `final/LokateLinks.g.cs`, exposing direct type-specific methods such as `GetKeywordTargets(LinkType.Item, 1001)` over internal `LinkEntry` range slices without runtime JSON parsing.
- Validate malformed link configuration, source IDs that cannot be extracted, unresolved link targets, ambiguous aliases, and unsafe output paths before writing generated files.
- Report generated manifest paths and link-generation warnings through the same backend result and desktop notification flow as localized CSV outputs.
- Preserve existing localization syntax and final localization CSV behavior; this change adds derived output without changing how localized text is resolved.

## Capabilities

### New Capabilities

- `keyword-link-manifests`: Configure project-defined linkable element types, discover typed relationships from localization format references, validate them, and generate manifests with localized output.

### Modified Capabilities

None.

## Impact

- `loc.json` gains optional linkable-target and link-source metadata; existing `keyword` CSV paths remain untouched.
- `lokate-core` gains configuration parsing, link discovery/indexing, validation, deterministic serialization, and generation integration.
- The Tauri generation response and desktop Generate feedback include link-manifest and generated C# outputs and diagnostics.
- Sample workspaces and documentation gain a generic configuration example and generated-manifest example.
- `lokate-core` adds a Rust regular-expression dependency for project-defined source-ID patterns; no external service or localization syntax version is required.
