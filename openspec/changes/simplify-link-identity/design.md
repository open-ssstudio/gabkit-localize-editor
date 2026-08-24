## Context

`linkable` currently selects target IDs from either `Key` or `Id`, while
`linkSource` requires a regex with a named `id` capture. The generated C# API
still accepts an integer source ID, so arbitrary captured strings are skipped
there even though they remain valid in JSON. The configuration surface is more
flexible than the runtime contract and obscures the common key conventions.

## Goals / Non-Goals

**Goals:**

- Reduce explicit link metadata to one project-defined type.
- Make target identity consistently use the referenced row key.
- Keep integer C# lookup by deriving the first decimal number from source keys.
- Preserve direct-reference, grouping, diagnostics, and deterministic output.

**Non-Goals:**

- Changing generated manifest or C# wire shapes.
- Adding arbitrary string source lookup to C#.
- Rewriting existing `loc.json` files automatically.
- Changing which aliases and tables opt into link discovery.

## Decisions

### Use type-only metadata

`LinkableMetadata` and `LinkSourceMetadata` retain only their serialized `type`.
Serde continues to tolerate unknown properties, so old identity properties do
not prevent workspace loading but are inert.

### Derive sources from the first ASCII digit run

Link discovery scans a format-row key left-to-right and returns the first
contiguous `[0-9]+` sequence. This groups keys such as `perk_1002_name`,
`perk_1002_des`, and `perk_1002_des_1` under `1002`; `Item1001-1_des` also maps
to `1001`. The captured spelling is preserved in JSON, and the existing C#
builder remains responsible for signed 32-bit validation and collisions.

A row without digits is ignored when it has no linkable references. If it has a
direct linkable reference, discovery reports `unowned_link_reference` and skips
that row without blocking other valid sources.

### Always use the target key

After resolving a direct CSV reference, discovery emits the trimmed referenced
entry key. The CSV `Id` cell is never consulted, so empty IDs cannot block link
generation and aliases of the same type no longer have identity-source
conflicts.

### Keep legacy opt-in inference

Explicit `linkable` and `linkSource` remain preferred. Legacy `stylize: true`
still marks a target, and a format table with a legacy `keyword` path remains a
source. Both paths use the same new target-key and first-number identity rules;
legacy keyword CSV contents no longer influence source extraction.

## Risks / Trade-offs

- [A project key's first number is not its domain ID] -> The simplified contract
  intentionally standardizes on the first number; such projects must rename
  format keys or remain on an older Lokate version.
- [Old identity fields remain visible in hand-authored JSON] -> Documentation
  marks them inert and examples remove them; tolerant loading avoids a hard
  migration failure.
- [Leading-zero source strings can collide in C#] -> Preserve current collision
  diagnostics after integer parsing.

## Migration Plan

Remove `idSource` and `idPattern` from authored configurations. Verify that each
link-source row key's first number is the desired runtime ID. Regenerate and
review `.link.json` companions and `LokateLinks.g.cs`. Rollback restores the two
metadata fields and the prior discovery implementation.

## Open Questions

None.
