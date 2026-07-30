## Context

Lokate already parses CSV references such as `[keyword#106]` and `[item#1012]` from configured format tables. `FileMetadata.keyword` and `StringTable.keyword` also preserve an optional output path from `loc.json`, but generation does not currently read or write that path.

The `example/6p08` workspace has hand-maintained wide CSV link data, but the new
runtime contract is a normalized model:

```json
{
  "source": { "type": "item", "id": "1001" },
  "targets": [
    { "type": "item", "id": "1002" },
    { "type": "buff", "id": "201" }
  ]
}
```

Another project may expose `buff`, `quest`, or `character` link types, and
format-row key conventions vary (`Item1002_des`, `spell_des_14`,
`intent_104_name`). The design therefore needs explicit project metadata
rather than hard-coded table names or ID parsing.

Workspace CSV/JSON files remain canonical. `.json` link companions are generated
artifacts, use the existing snapshot and atomic-write behavior, and do not
change Lokate Syntax v1.

## Goals / Non-Goals

**Goals:**

- Let each project declare arbitrary link types and the table aliases that expose them.
- Extract an owning source ID from project-specific format-row keys.
- Discover direct, typed CSV references across every configured format table.
- Produce normalized `.json` manifests deterministically, including source elements with no links.
- Produce one deterministic aggregate `LokateLinks.g.cs` with optimized
  type-and-integer source lookup.
- Integrate link generation and diagnostics into the existing Generate action.
- Keep existing hand-maintained `keyword/*.csv` files untouched.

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
    "idSource": "key"
  }
}
```

- `type` is the project-defined stable relationship namespace.
- `idSource` is `key` or `id`; it defaults to `key`. A reference always resolves the row by key, then emits either that key or the row's `Id`.
- Multiple aliases may expose the same type, but they must agree on ID-source settings.

A format table that owns source elements gains `linkSource` metadata:

```json
{
  "key": "ItemLocalize",
  "path": "format/ItemFormat.csv",
  "output": "final/ItemLocalize.csv",
  "linkSource": {
    "type": "item",
    "idPattern": "^Item(?P<id>[0-9]+)(?:-[0-9]+)?_(?:name|des)$"
  }
}
```

`idPattern` is a regular expression with one required named capture group, `id`. It both selects element-owned rows and extracts their source ID. This handles the different conventions already present in sample projects without adding project names to Lokate.

`lokate-core` uses the Rust `regex` crate to compile these patterns once per loaded workspace/index build.

Explicit metadata is preferred because presentation and gameplay-link semantics
are independent. For backward compatibility, however, a non-translator format
entry with a legacy `keyword` CSV path is inferred as a link source and a
`stylize: true` alias is inferred as a linkable target. Source IDs are read from
the legacy CSV's first column and matched longest-first against format-row keys;
if the CSV is missing or empty, the first numeric ID in the row key is used.
Explicit `linkable` and `linkSource` settings override inference. Legacy CSV
files are never overwritten.

Alternatives considered:

- Hard-code `keyword`, `item`, and `buff`: rejected because the requested model is project-defined.
- Infer source IDs from digits in row keys: rejected because keys can contain several numbers and use different layouts.
- Put all settings in a new root configuration file: rejected because source metadata already belongs to the corresponding `loc.json` table entries.

Numeric inference is retained only as a compatibility fallback when neither an
explicit pattern nor legacy ID list is available.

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

### 3. Emit one deterministic normalized JSON companion per configured source table

For an output at `final/ItemLocalize.csv`, generation writes
`final/ItemLocalize.link.json` with this schema:

```json
{
  "version": 1,
  "entries": [
    {
      "source": { "type": "item", "id": "1001" },
      "targets": [
        { "type": "item", "id": "1002" },
        { "type": "buff", "id": "201" }
      ]
    }
  ]
}
```

Rules:

- `version` is `1`.
- `entries` follow the first matching format-row occurrence.
- Every entry repeats its source type so entries remain independently usable.
- Targets are unique and follow their first direct-reference occurrence.
- An element without links has an empty `targets` array.
- JSON is pretty-printed with a trailing newline for readable, stable diffs.
- The `.json` path replaces the localization output's final extension while
  preserving its base name. A table without an `output` does not produce a
  companion file.

Normalized JSON was chosen over a wide CSV because arbitrary project types do
not require schema columns and every relationship is represented by the same
source/target structure. Existing hand-maintained wide CSVs are not migrated or
overwritten.

### 4. Treat configuration and target-integrity problems as validation diagnostics

Blocking errors include:

- invalid `linkable.type` or reserved type `id`;
- invalid or missing `idPattern`/`id` capture;
- conflicting definitions for the same link type or alias;
- duplicate derived `.json` output paths;
- a link reference whose target table or row cannot be resolved;
- `idSource: "id"` resolving to an empty ID;
- a derived link output path that collides with a configured source or localization output.

Warnings include:

- `linkSource` present without a localization `output` path;
- a linkable reference on a row that is not owned by the source pattern;
- an exact self-reference that is omitted.

Normal generation is blocked by errors, consistent with current validation. When the user explicitly chooses Generate Despite Errors, localization outputs may still be generated, but a manifest with link-related errors is skipped rather than replacing a valid file with incomplete data. Skips are returned as warnings.

### 5. Integrate manifests into the existing generation transaction boundary

`lokate-core::generation` generates localization CSV bytes and link-manifest bytes from the same loaded workspace and validation report. Each `.json` link-manifest file is snapshotted if present and written atomically using existing helpers. `GenerateResult.generated_files` is extended with a file kind (for example, `localization` or `keyword_links`) so callers can distinguish output classes without parsing paths.

The desktop backend continues to expose one Generate command. Its response lists both output kinds, and the UI notification reports localization-file and link-manifest counts separately. Session invalidation remains scoped to generated outputs; generated link files are not canonical workspace inputs unless separately listed in configuration.

### 6. Keep the link index derived and cache-compatible

The index is pure derived data based on `loc.json` and configured format/target CSVs. Initial implementation may build it during validation/generation using `TextTokenCache`. If profiling justifies persistence later, it can become a schema-versioned derived cache with the same content fingerprints; the manifest itself is not a cache.

### 7. Generate one optimized C# aggregate

Generation also writes `final/LokateLinks.g.cs` from every valid in-memory
manifest. It does not read the generated JSON back from disk. The generated
file contains:

- a project-derived `LinkType` enum;
- one private `LinkEntry` per valid integer source;
- one private static readonly target-ID array per project link type;
- one `Range` per entry and target type; and
- direct methods such as
  `ReadOnlySpan<string> GetKeywordTargets(LinkType sourceType, int sourceId)`.

The implementation uses generated enum and integer switches rather than
dictionaries, LINQ, public source lookup, or runtime JSON parsing. `LinkEntry`
and its ranges are private implementation details. Target arrays are separated
by type, so `GetKeywordTargets` returns IDs such as `106` and
`vaccum_name` without repeating the `keyword:` prefix. It resolves the source
through generated enum/integer switches and returns
`KeywordTargets.AsSpan()[entry.KeywordTargets]`, which is a zero-copy range
slice. Source IDs that parse as signed 32-bit integers become lookup keys.
Sources that cannot be converted are omitted with warnings while valid sources
continue to generate. Duplicate source/type pairs merge and deduplicate
targets.

C# arrays cannot be `const`; private `static readonly` arrays plus public
read-only spans provide immutable consumer access without lookup allocations.
Enum-name collisions after converting types such as `perk-curse` to
`PerkCurse` and collisions at `final/LokateLinks.g.cs` are blocking
diagnostics. Non-integer source IDs are non-blocking skip warnings. Generate
Despite Errors skips the aggregate rather than replacing a previously valid
generated file only when blocking C# diagnostics remain.

## Risks / Trade-offs

- [Regex configuration can be difficult to author] → Validate patterns at workspace load, document examples for existing key styles, and include table/key context in diagnostics.
- [A broad pattern can group unrelated rows under an element] → Make source IDs and collected edges visible in tests and future inspection APIs; do not infer IDs outside the configured pattern.
- [Direct-only scanning can miss links hidden in nested templates] → Document direct-reference semantics and require the linkable reference in the owning format row when a gameplay link is intended.
- [Downstream consumers must parse a new JSON contract] → Include an explicit version and stable normalized source/target fields.
- [Generate Despite Errors could produce inconsistent output sets] → Never overwrite an affected manifest when link validation has errors, and report every skip.
- [Two link systems may temporarily coexist] → Never overwrite legacy `keyword/*.csv`; projects can migrate consumers to generated `.json` manifests independently.

## Migration Plan

1. Add optional serde-defaulted metadata so current `loc.json` files continue loading.
2. Add the `regex` dependency and validate all configured source patterns before scanning rows.
3. Add `linkable` declarations to aliases intended as target types.
4. Add `linkSource` declarations to format tables with localization outputs.
5. Generate `.json` companions and migrate downstream consumers independently
   from legacy wide CSV files.
6. Keep snapshots of overwritten `.json` link-manifest files through the existing snapshot
   mechanism.

Rollback consists of removing `linkable`/`linkSource` metadata and deleting or
restoring generated `.json` companions. Localization generation and legacy
keyword CSVs remain unaffected.

## Open Questions

None required for implementation. Only direct references in configured format
tables represent gameplay links.
