# Keyword and Link System Design

> **Superseded in part.** The `.link.json` companion and the `LokateLinks.g.cs` C# output
> described here were removed with the Unity output. Generate now writes `<Table>.links.json`
> into the GabKit output directory (the source table needs an `export`); discovery and
> normalization below are unchanged. See the README, "GabKit Output".

## Purpose

Lokate derives project-specific relationships from localization format rows.
For example, an item localization row may directly reference another item, a
buff, and a keyword. Generate turns those references into:

- A normalized JSON link manifest beside each generated localization CSV.
- One aggregate, type-safe C# file for allocation-free runtime lookup.

The model is generic. `item`, `keyword`, `buff`, and their identifiers are
project data rather than built-in Lokate concepts.

## Terminology

- **Source element**: The element whose format row owns the references, such as
  item `1001`.
- **Target element**: A referenced element, such as keyword `106`.
- **Link type**: A project-defined category shared by sources and targets,
  such as `item`, `keyword`, or `buff`.
- **Link source**: A non-translator format table that can produce source
  elements.
- **Linkable alias**: A translator alias whose references can become targets.
- **Normalized graph**: The in-memory source-to-target representation used to
  produce both JSON and C# outputs.

## Project Configuration

### Marking a target as linkable

A translator entry becomes a target provider by declaring `linkable`:

```json
{
  "key": "keyword",
  "path": "translator/KeywordTranslator.csv",
  "istranslator": true,
  "linkable": {
    "type": "keyword"
  }
}
```

`type` is the normalized link type. Lokate always uses the referenced CSV row
key as the target ID; the row's `Id` column is not part of link identity.

All rows exposed by a linkable alias are targets by default. A translator CSV
may add an optional `IsLink` column for per-row exceptions:

```csv
Key,Id,English(en),IsLink
106,,Water,false
107,,Fire,
```

Missing and blank values inherit linked status. Case-insensitive `true`
explicitly includes a row, while `false` excludes it from generated target
lists. Invalid values produce a warning and inherit linked status so malformed
project data cannot silently remove runtime links. The row remains available to
ordinary localization and reference resolution.

### Marking a format table as a source

A non-translator entry becomes a source provider by declaring `linkSource`:

```json
{
  "key": "ItemLocalize",
  "path": "format/ItemFormat.csv",
  "output": "final/ItemLocalize.csv",
  "linkSource": {
    "type": "item"
  }
}
```

Lokate uses the first contiguous ASCII number in each format-row key as its
source ID. `Item1001_name`, `Item1001_des`, and `Item1001-2_des` therefore all
belong to item `1001`. This lets multiple localization rows or variants
contribute targets to one source element.

### Legacy compatibility

Existing projects remain supported:

- A non-translator format entry with a `keyword` CSV path is inferred as a
  link source.
- An alias with `stylize: true` is inferred as a linkable target.
- Explicit `linkable` and `linkSource` settings take precedence over inferred
  behavior.
- Old `idSource` and `idPattern` properties are tolerated as unknown JSON fields
  but ignored.

Legacy keyword CSV files remain project inputs and are never overwritten by
link generation.

## Discovery and Normalization

Generate scans the configured non-translator format tables in `loc.json`.
For each row that resolves to a source ID, Lokate collects direct references
to linkable aliases.

After a referenced target resolves, Lokate checks its effective `IsLink` state.
An opted-out target contributes no edge and no unresolved-target diagnostic;
the owning source still remains in the manifest when its target list becomes
empty.

A reference is direct when it appears in:

- The owning format row.
- An argument of a format expression in that row.

Lokate does not recursively follow a separately referenced shared template.
This boundary keeps ownership predictable: a source contains only the links
visible from its own format definition.

Normalization applies these rules:

- Rows with the same source type and ID are merged.
- Duplicate targets are removed.
- A source remains present even when it has no targets.
- An exact self-link, such as `item:1001` to `item:1001`, is omitted.
- A link to another ID of the same type is valid.
- Output order is deterministic.

## Normalized JSON Manifest

Each generated localization CSV gets a JSON companion with the same base name:

```text
final/ItemLocalize.csv
final/ItemLocalize.link.json
```

The JSON schema is:

```json
{
  "version": 1,
  "entries": [
    {
      "source": {
        "type": "item",
        "id": "1001"
      },
      "targets": [
        {
          "type": "item",
          "id": "1002"
        },
        {
          "type": "buff",
          "id": "201"
        },
        {
          "type": "keyword",
          "id": "106"
        }
      ]
    }
  ]
}
```

Both source and target IDs are strings in the normalized model. This preserves
project-defined numeric and nonnumeric identifiers without loss. The manifest
is pretty-printed with deterministic ordering and a trailing newline.

JSON is the canonical generated interchange format. It is useful to tools,
debugging, and consumers that do not compile C#.

## Generated C# Runtime API

The same Generate action aggregates all valid manifests into:

```text
final/LokateLinks.g.cs
```

It uses the namespace `Lokate.Generated` and generates a `LinkType` member for
every project link type. Consumers select the source with a type and integer
ID, then request only the target category they need:

```csharp
using Lokate.Generated;

ReadOnlySpan<int> keywords =
    LokateLinks.GetKeywordTargets(LinkType.Item, 1001);

ReadOnlySpan<int> linkedItems =
    LokateLinks.GetItemTargets(LinkType.Item, 1001);
```

The target method communicates the target type, so each returned span contains
target IDs only. Methods are generated from project types; a project with a
`buff` type also receives `GetBuffTargets`.

If the source does not exist or has no targets of the requested type, the
method returns an empty span.

### Internal layout

The generated implementation keeps a private entry for each source. Every
entry stores a `Range` into each type-specific target array:

```csharp
private readonly struct LinkEntry
{
    internal Range ItemTargets { get; }
    internal Range KeywordTargets { get; }
    internal Range BuffTargets { get; }
}

private static readonly LinkEntry[] Sources = { /* generated entries */ };
private static readonly int[] ItemTargets = { /* generated numeric IDs */ };
private static readonly int[] KeywordTargets = { /* generated numeric IDs */ };
private static readonly int[] BuffTargets = { /* generated numeric IDs */ };
```

A generated enum-and-integer switch maps `(LinkType, sourceId)` to an index in
`Sources`. The requested method then returns a zero-copy slice:

```csharp
return KeywordTargets.AsSpan()[Sources[sourceIndex].KeywordTargets];
```

The `Range` describes positions in the flattened target array, not a sequence
of target IDs. For example, `2..5` means array positions 2, 3, and 4. The IDs
stored at those positions may be `106`, `9007`, and `42`; they do not need to
be consecutive.

`AsSpan()[range]` exposes the existing array storage without copying or
allocating. The arrays are `private static readonly` because C# does not allow
arrays to be declared `const`.

### Why source IDs are integers in C#

The runtime API intentionally uses:

```csharp
GetKeywordTargets(LinkType sourceType, int sourceId)
```

This provides a compact, type-safe, direct switch lookup. A normalized JSON
source whose ID cannot be parsed as a 32-bit integer remains valid in JSON but
is skipped from `LokateLinks.g.cs`. Its targets are not added to the generated
C# target arrays. Other valid sources continue to generate.

Target IDs are inferred independently for each project link type. A type uses
`int[]` and `ReadOnlySpan<int>` when it has no targets or every ID parses as a
signed 32-bit integer. If any ID is nonnumeric or out of range, the whole type
uses strings so every original key remains representable. The normalized JSON
model always keeps the original string spelling.

## Generation Pipeline

```text
loc.json + format/translator CSV files
                   |
                   v
          validate and scan rows
                   |
                   v
        normalized in-memory graph
             /             \
            v               v
per-table JSON manifests   aggregate LokateLinks.g.cs
```

Both output forms come from the same normalized graph, so they represent the
same discovered links.

The Generate result reports JSON companions as `link_manifest` outputs and the
aggregate C# file as a `link_csharp` output. Output replacement follows the
same safe generation behavior as localization files.

## Diagnostics and Failure Behavior

Blocking configuration or graph problems include:

- An unresolved or invalid link target.
- Project link types that collide after conversion to C# enum/member names.
- Generated output path collisions.
- Invalid aggregate dependencies that prevent safe C# generation.

Nonblocking conditions include:

- Exact self-links, which are omitted.
- Direct references with no linkable owner.
- Linkable references in source rows without a numeric source ID, which are
  skipped with `unowned_link_reference`.
- A link source that has no generated output path.
- Source IDs that cannot be represented as a C# `int`; these emit
  `link_csharp_source_skipped`.

When generation is allowed despite validation errors, affected link outputs
are skipped rather than partially replacing a previously valid file.

## End-to-End Example

Assume item `1001` directly references:

- item `1002`
- buff `201`
- keyword `106`

The per-table manifest contains:

```json
{
  "source": { "type": "item", "id": "1001" },
  "targets": [
    { "type": "item", "id": "1002" },
    { "type": "buff", "id": "201" },
    { "type": "keyword", "id": "106" }
  ]
}
```

Game code reads only the target category it needs:

```csharp
ReadOnlySpan<int> keywords =
    LokateLinks.GetKeywordTargets(LinkType.Item, 1001);
// [106]

ReadOnlySpan<int> items =
    LokateLinks.GetItemTargets(LinkType.Item, 1001);
// [1002]

ReadOnlySpan<int> buffs =
    LokateLinks.GetBuffTargets(LinkType.Item, 1001);
// [201]
```

No JSON parsing, dictionary construction, LINQ operation, or per-lookup
allocation is required at runtime.

## Performance Characteristics

- Reference discovery and normalization happen during generation, outside the
  game runtime.
- Source lookup compiles to enum and integer switches.
- Targets are stored in flattened, type-specific arrays.
- A source stores only ranges into those arrays.
- Consumers receive inferred `ReadOnlySpan<int>` or `ReadOnlySpan<string>`
  views over existing storage.
- A successful or empty lookup does not allocate.

The main space tradeoff is that each generated `LinkEntry` has one `Range`
field per project link type. This favors fast direct access and is appropriate
when the number of project link types is modest.

## Current Constraints

- The C# source lookup ID is a signed 32-bit integer.
- Nonnumeric or out-of-range source IDs are available only in JSON.
- Target IDs are returned as strings.
- The generated namespace is `Lokate.Generated`.
- The aggregate output path is `final/LokateLinks.g.cs`.
- Only direct format-row references are collected.
- The generated file is implementation output and should not be hand-edited.
