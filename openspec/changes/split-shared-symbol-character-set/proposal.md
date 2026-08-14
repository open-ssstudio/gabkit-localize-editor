## Why

Generated per-language character sets currently duplicate numbers, spaces, punctuation, and symbols while still omitting common glyphs that do not happen to appear in a language's current text. Font-atlas consumers need a stable shared symbol set and a clean language-specific letter set.

## What Changes

- Generate one shared `character-set/symbol.txt` with a printable ASCII baseline and all discovered non-letter glyphs.
- Keep only Unicode letters and their applicable combining marks in each per-language character-set file.
- Report and count the shared file with the existing `character_set` artifact kind.
- Document that font-atlas tooling combines one language file with `symbol.txt`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace-generation`: Splits generated glyphs into language-specific letter sets and one shared symbol set.

## Impact

- Changes character classification and output writing in `lokate-core` and adds one Unicode-category dependency.
- Adds one generated character-set artifact per Generate action without changing the serialized result schema.
- Existing workspaces require no canonical-data migration, but font-atlas consumers must combine the selected language file with `symbol.txt` after regenerating.
- Existing language files are snapshotted and overwritten without duplicated symbols on the next Generate action.
