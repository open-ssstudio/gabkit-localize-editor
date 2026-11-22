## ADDED Requirements

### Requirement: GabKit output is opt-in per workspace

The system SHALL enable GabKit output mode only when `loc.json` contains a `gabkit`
object, and SHALL leave every Unity output byte-identical whether or not it is
present. The object's `output` is a relative directory that defaults to `gabkit`.

#### Scenario: Mode is off

- **WHEN** `loc.json` has no `gabkit` object
- **THEN** Generate writes no GabKit file
- **AND** Validate reports no `gabkit_*` diagnostic

#### Scenario: Unity outputs are unaffected

- **WHEN** the same workspace is generated with and without `gabkit`
- **THEN** every file outside the GabKit output directory is byte-identical

#### Scenario: Output directory escapes the workspace

- **WHEN** `gabkit.output` is empty, absolute or contains `..`
- **THEN** Validate reports `gabkit_output_invalid` and Generate is blocked

### Requirement: Generate writes the GabKit files

In GabKit mode the system SHALL write UTF-8 files without BOM and with LF line endings
into the output directory: `languages.json`, one `<Table>.csv` for each table with an
output, `dynamic.json` when dynamic entries exist, `<Table>.links.json` for each link
source, and `styles.json`.

#### Scenario: Languages

- **WHEN** `language.json` lists `English(en)` then `Vietnamese (Vietnam)(vi-VN)`
- **THEN** `languages.json` has `source` `en` and locales `en` and `vi-VN` with names
  `English` and `Vietnamese (Vietnam)`, source first

#### Scenario: Table files

- **WHEN** a table's output is `final/UILocalize.csv`
- **THEN** `UI.csv` has the header `Key,<code>...` in language order and RFC 4180 quoting

#### Scenario: Missing and empty cells

- **WHEN** a translation is empty and the source text is not
- **THEN** its cell is empty, meaning missing
- **WHEN** the source text and the translation are both empty
- **THEN** its cell is `\e`, meaning an intentionally empty string

#### Scenario: Dynamic schema

- **WHEN** a table marks entries dynamic
- **THEN** `dynamic.json` has the version 1 schema with each `output` set to the GabKit
  table file and each `value` in GabKit rich text

#### Scenario: Drift check

- **WHEN** a generated GabKit file differs from or is missing in the workspace
- **THEN** `generate --check` lists it as changed or missing and exits non-zero

### Requirement: Cells are converted to GabKit rich text

The system SHALL convert each resolved cell to GabKit rich text and SHALL keep Lokate
styles as `<style=name>`.

#### Scenario: Sprites, breaks and case

- **WHEN** a cell contains `<sprite name=X>`, `<br>` and `<uppercase>text</uppercase>`
- **THEN** the result contains `<icon=X/>`, a newline and the upper-cased text with no
  case tag

#### Scenario: Escapes

- **WHEN** prose contains a literal `<`, `{` or `\`
- **THEN** the result writes `\<`, `\{` or `\\`

#### Scenario: Game directives

- **WHEN** a cell contains `[[prediction:slot]]`
- **THEN** it is kept as plain text

### Requirement: Validate reports unsupported GabKit text per cell

In GabKit mode the system SHALL report an error with a code, the table, key, language and
a message for each of: an unsupported tag, an unbalanced tag, an unknown style, an
argument index above 9, a malformed tag value, and a `{`-placeholder or unclosed `<` that
needs escaping. Style definitions GabKit cannot carry SHALL be warnings.

#### Scenario: Unsupported tag

- **WHEN** a cell contains `<u>x</u>`
- **THEN** Validate reports `gabkit_unsupported_tag` at that cell and Generate is blocked
  unless errors are ignored

#### Scenario: Unknown style

- **WHEN** a cell uses a style missing from `style.json`
- **THEN** Validate reports `gabkit_unknown_style` naming the style
