## Context

Lokate currently collects every visible non-control character into each language's `BTreeSet<char>` and writes one sorted file per configured language. The output writer already snapshots existing files and reports them as `character_set` artifacts.

## Goals / Non-Goals

**Goals:**

- Produce deterministic language-only glyph files and one deterministic shared symbol file.
- Preserve decomposed language text by associating combining marks with their preceding glyph class.
- Preserve existing snapshot, atomic-write, filename-collision, and result-reporting behavior.

**Non-Goals:**

- Make generated glyph files canonical inputs or user-editable configuration.
- Change localization CSV generation, syntax resolution, or rich-text behavior.
- Automatically reconfigure external font-atlas tooling.

## Decisions

### Classify with Unicode general categories

Use `unicode-general-category` after rich-text removal. Letters route to the active language set. Combining marks follow the preceding visible glyph class and default to the language set when standalone. Numbers, separators, punctuation, symbols, emoji, and private-use glyphs route to the shared set. Controls, format characters, surrogate categories, and unassigned code points are excluded.

Alternative considered: use `char::is_alphabetic`. Rejected because it does not classify decomposed combining marks and cannot reliably distinguish the requested Unicode categories.

### Seed a complete printable ASCII non-letter baseline

Initialize the symbol set with U+0020, digits U+0030-U+0039, and printable ASCII punctuation/symbol ranges U+0021-U+002F, U+003A-U+0040, U+005B-U+0060, and U+007B-U+007E. Discovered Unicode symbols are then deduplicated into the same ordered set.

### Reserve the shared filename

Reserve the case-insensitive stem `symbol` before assigning language filenames. A colliding language uses the existing `-2`, `-3`, and subsequent deterministic suffixes. Write `symbol.txt` last, snapshotting an existing file before the atomic replacement.

### Keep the existing artifact interface

Report the shared file with `kind: "character_set"` and `key: "symbol"`. This avoids a response-schema migration while making the artifact count equal to configured languages plus one.

## Risks / Trade-offs

- [Existing font atlases read only a language file] -> Document the required combination with `symbol.txt`; regeneration intentionally removes shared glyphs from language files.
- [Unicode marks can modify letters or symbols] -> Route each discovered mark with its preceding visible glyph class and default standalone marks to the language set.
- [A language code resolves to `symbol`] -> Reserve the shared stem and suffix the language filename deterministically.

## Migration Plan

Ship as a generated-output behavior change. Existing canonical workspaces remain compatible. On the next Generate action, Lokate snapshots and rewrites language files and creates `symbol.txt`; downstream font tooling must consume both the desired language file and the shared symbol file.
