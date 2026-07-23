## Context

Lokate already parses CSV references such as `[keyword#106]` and `[item#1012]` from configured format tables. `FileMetadata.keyword` and `StringTable.keyword` also preserve an optional output path from `loc.json`, but generation does not currently read or write that path.

The `example/6p08` workspace demonstrates the intended downstream shape with hand-maintained files such as `keyword/ItemLinkedKeyword.csv`:

```csv
id,keyword,item
1002,106,
1002-1,106,1012
```

Those files are project-specific: another project may expose `buff`, `quest`, or `character` link types, and format-row key conventions vary (`Item1002_des`, `spell_des_14`, `intent_104_name`). The design therefore needs explicit project metadata rather than hard-coded table names or ID parsing.

Workspace CSV/JSON files remain canonical. Link CSVs are generated artifacts, use the existing snapshot and atomic-write behavior, and do not change Lokate Syntax v1.

## Goals / Non-Goals

**Goals:**

- Let each project declare arbitrary link types and the table aliases that expose them.
- Extract an owning source ID from project-specific format-row keys.
- Discover direct, typed CSV references across every configured format table.
- Produce the existing wide-CSV shape deterministically, including source elements with no links.
- Integrate link generation and diagnostics into the existing Generate action.
- Avoid overwriting a hand-maintained link file unless its source table has complete link configuration.

**Non-Goals:**

- Inferring relationships from translated prose, JSON values, icons, placeholders, or naming heuristics without configuration.
- Treating every localization reference as a gameplay link.
- Recursively expanding references through shared templates.
- Adding an editor for manually creating relationships in this change.
- Changing reference resolution, styling, or generated localization CSV contents.
- Making unconfigured files under `format/` part of the workspace; `loc.json` remains the authoritative file list.

## Decisions

### 1. Extend `loc.json` with separate target and source metadata

An alias that is allowed to appear as a relationship target gains `linkable` metadata:

```json
{
  "key": "keyword",
  "path": "translator/KeywordTranslator.csv",
  "istranslator": true,
  "stylize": true,
  "linkable": {
    "type": "keyword",
    "idSource": "key",
    "order": 10
  }
}
```

- `type` is the project-defined output column name and stable relationship namespace.
- `idSource` is `key` or `id`; it defaults to `key`. A reference always resolves the row by key, then emits either that key or the row's `Id`.
- `order` is optional. Columns sort by ascending order and then type name.
- Multiple aliases may expose the same type, but they must agree on ID-source and order settings.

A format table that owns source elements gains `linkSource` metadata and uses its existing `keyword` value as the output path:

```json
{
  "key": "ItemLocalize",
  "path": "format/ItemFormat.csv",
  "output": "final/ItemLocalize.csv",
  "keyword": "keyword/ItemLinkedKeyword.csv",
  "linkSource": {
    "type": "item",
    "idPattern": "^Item(?P<id>[0-9]+(?:-[0-9]+)?)_(?:name|des)$"
  }
}
```

`idPattern` is a regular expression with one required named capture group, `id`. It both selects element-owned rows and extracts their source ID. This handles the different conventions already present in sample projects without adding project names to Lokate.

`lokate-core` uses the Rust `regex` crate to compile these patterns once per loaded workspace/index build.

The existing `stylize` field is not reused as a link marker because presentation and gameplay-link semantics are independent. The existing `keyword` field remains the manifest path for compatibility, but a `keyword` path without `linkSource` is treated as legacy/unconfigured and is not overwritten.

Alternatives considered:

- Hard-code `keyword`, `item`, and `buff`: rejected because the requested model is project-defined.
- Infer source IDs from digits in row keys: rejected because keys can contain several numbers and use different layouts.
- Put all settings in a new root configuration file: rejected because source/output metadata already belongs to the corresponding `loc.json` table entries.

### 2. Build a direct-reference link index from parsed format rows

During validation/generation, core builds an in-memory index:

```text
source type + source id
  -> target type
       -> ordered set of target ids
```

For each configured non-translator format table with `linkSource`:

1. Visit every row in file order.
2. If `idPattern` matches, register the captured source ID even when the row contains no links.
3. Parse the row's format string using the session `TextTokenCache`.
4. For each direct CSV-reference token, look up the referenced table alias in the linkable-alias registry.
5. Resolve and validate the target row, map it through `idSource`, and add the typed edge.
6. Deduplicate repeated edges across name/description rows while preserving deterministic target order.
7. Drop an exact self-edge where source type and ID equal target type and ID. Same-type links to a different ID remain valid.

A linkable reference in a row not matched by `idPattern` produces an `unowned_link_reference` warning because it cannot be assigned to an element. References to aliases that are not marked `linkable` are ordinary localization dependencies and are ignored by this index.

Only direct references are collected. Recursive traversal through referenced template text could attach shared-template dependencies to every consumer and would be difficult for content authors to predict.

### 3. Emit one deterministic wide CSV per configured source table

The generated schema is:

```csv
id,<link-type-1>,<link-type-2>,...
<source-id>,<semicolon-separated-target-ids>,...
```

Rules:

- `id` is always the first header.
- Every globally configured link type gets a column, even when the current source table has no edge of that type. This gives all generated manifests in a workspace a stable schema.
- Link-type columns follow configured `order`, then type name.
- Source rows follow the first matching format-row occurrence.
- Target IDs are unique and follow their first direct-reference occurrence.
- Multiple target IDs in one cell are joined with `;`; empty sets produce empty cells.
- CSV escaping is delegated to the existing `csv` writer.

This shape matches the current sample files and is easy for game runtimes to consume. A normalized edge-list CSV was considered, but it would break the existing `id,keyword,item` consumers and make empty source elements disappear unless represented specially.

### 4. Treat configuration and target-integrity problems as validation diagnostics

Blocking errors include:

- invalid `linkable.type` or reserved type `id`;
- invalid or missing `idPattern`/`id` capture;
- conflicting definitions for the same link type or alias;
- duplicate source IDs within different source tables that write the same manifest;
- a link reference whose target table or row cannot be resolved;
- `idSource: "id"` resolving to an empty ID;
- an absolute, escaping, or duplicate link output path.

Warnings include:

- `keyword` output path present without `linkSource`;
- `linkSource` present without a `keyword` output path;
- a linkable reference on a row that is not owned by the source pattern;
- an exact self-reference that is omitted.

Normal generation is blocked by errors, consistent with current validation. When the user explicitly chooses Generate Despite Errors, localization outputs may still be generated, but a manifest with link-related errors is skipped rather than replacing a valid file with incomplete data. Skips are returned as warnings.

### 5. Integrate manifests into the existing generation transaction boundary

`lokate-core::generation` generates localization CSV bytes and link-manifest bytes from the same loaded workspace and validation report. Each link file is snapshotted if present and written atomically using existing helpers. `GenerateResult.generated_files` is extended with a file kind (for example, `localization` or `keyword_links`) so callers can distinguish output classes without parsing paths.

The desktop backend continues to expose one Generate command. Its response lists both output kinds, and the UI notification reports localization-file and link-manifest counts separately. Session invalidation remains scoped to generated outputs; generated link files are not canonical workspace inputs unless separately listed in configuration.

### 6. Keep the link index derived and cache-compatible

The index is pure derived data based on `loc.json` and configured format/target CSVs. Initial implementation may build it during validation/generation using `TextTokenCache`. If profiling justifies persistence later, it can become a schema-versioned derived cache with the same content fingerprints; the manifest itself is not a cache.

## Risks / Trade-offs

- [Regex configuration can be difficult to author] → Validate patterns at workspace load, document examples for existing key styles, and include table/key context in diagnostics.
- [A broad pattern can group unrelated rows under an element] → Make source IDs and collected edges visible in tests and future inspection APIs; do not infer IDs outside the configured pattern.
- [Direct-only scanning can miss links hidden in nested templates] → Document direct-reference semantics and require the linkable reference in the owning format row when a gameplay link is intended.
- [Wide CSVs require all consumers to share global columns] → Use deterministic global columns so schema changes are explicit in source control; project owners control the set and order.
- [Generate Despite Errors could produce inconsistent output sets] → Never overwrite an affected manifest when link validation has errors, and report every skip.
- [The name `keyword` is overloaded as an output path] → Preserve it for compatibility in this change and document that it means “linked-keyword manifest path”; a future config migration may rename it with backward compatibility.

## Migration Plan

1. Add optional serde-defaulted metadata so current `loc.json` files continue loading.
2. Add the `regex` dependency and validate all configured source patterns before scanning rows.
3. Add `linkable` declarations to aliases intended as target types.
4. Add `linkSource` declarations to format tables that already have `keyword` paths.
5. Run validation and compare generated files with the existing hand-maintained link CSVs before accepting replacements.
6. Keep snapshots of overwritten link CSVs through the existing snapshot mechanism.

Rollback consists of removing `linkable`/`linkSource` metadata and restoring snapshotted or version-controlled link CSVs. Localization generation remains unaffected.

## Open Questions

None required for the initial proposal. The design assumes the current wide CSV is a compatibility constraint and that only direct references in configured format tables represent gameplay links.
