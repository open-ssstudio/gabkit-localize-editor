## MODIFIED Requirements

### Requirement: Split character-set generation
Lokate SHALL generate one deterministic UTF-8 letter file for every configured language and one deterministic shared `character-set/symbol.txt` from fully resolved visible localization output.

#### Scenario: Language text contains letters and symbols
- **WHEN** generation processes resolved text containing Unicode letters, combining marks, numbers, separators, punctuation, or symbols
- **THEN** letters and applicable combining marks appear only in that language's file and all other visible glyphs appear only in `symbol.txt`

#### Scenario: Common symbols are absent from localization text
- **WHEN** generation processes a workspace that does not use every printable ASCII digit or punctuation character
- **THEN** `symbol.txt` still contains space, digits `0` through `9`, and every printable ASCII punctuation and symbol character exactly once

#### Scenario: Multiple languages use the same symbol
- **WHEN** the same non-letter glyph appears in more than one configured language
- **THEN** `symbol.txt` contains it exactly once and no per-language file contains it

#### Scenario: Rich text and invisible formatting are present
- **WHEN** resolved text contains rich-text markup, control characters, format characters, or line breaks
- **THEN** those non-visible characters do not enter a language file or `symbol.txt`

#### Scenario: Language filename collides with the shared filename
- **WHEN** a language's preferred case-insensitive stem is `symbol`
- **THEN** the language file receives the next deterministic numeric suffix and the shared file remains `symbol.txt`

### Requirement: Shared symbol artifact reporting
Lokate SHALL snapshot and atomically replace an existing `symbol.txt` and SHALL report the new file with artifact kind `character_set` and key `symbol`.

#### Scenario: Generation completes
- **WHEN** a workspace has N configured languages
- **THEN** the generation result contains N plus one `character_set` artifacts and the desktop summary includes that count
