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

#### Scenario: Malformed value

- **WHEN** `gabkit` in `loc.json` is not an object, or its `output` is not a string
- **THEN** loading the workspace fails with a message that names `gabkit`

### Requirement: The GabKit directory is dedicated to Lokate

The system SHALL reject, as `gabkit_output_invalid`, a `gabkit.output` that is `resource`, is
under `.lokate/`, `character-set/` or `resource/`, or is a directory that directly holds a table
source, a resource table, a Unity output, a link manifest or dynamic file, or a JSON source named
in `ref.json`, compared case-insensitively. A rejected directory SHALL get no GabKit file and
have nothing deleted from it.

#### Scenario: Directory holds Unity outputs or sources

- **WHEN** `gabkit.output` is `final`, `translator`, `resource`, `json` or `.lokate/snapshots`
- **THEN** Validate reports `gabkit_output_invalid` saying the directory must be dedicated to
  Lokate's GabKit output
- **AND** Generate, even with errors ignored, writes no GabKit file and removes nothing

#### Scenario: Subdirectory

- **WHEN** `gabkit.output` is `final/gabkit`
- **THEN** it is accepted

#### Scenario: Symbolic link

- **WHEN** `gabkit.output`, or any existing directory on its path, is a symbolic link (for example `gabkit` linked to `final`)
- **THEN** Validate reports `gabkit_output_invalid` and no GabKit file is written

#### Scenario: A file that resolves to an owned file

- **WHEN** a GabKit file's real path, through a symlink, is a workspace-owned file
- **THEN** that file is not written and Generate warns `gabkit_output_invalid`

### Requirement: Generate writes the GabKit files

In GabKit mode the system SHALL write UTF-8 files without BOM and with LF line endings
into the output directory: `languages.json`, one `<Table>.csv` for each table with an
output, `dynamic.json` when dynamic entries exist, `<Table>.links.json` for each link
source, and `styles.json`.

#### Scenario: Languages

- **WHEN** `language.json` lists `English(en)` then `Vietnamese (Vietnam)(vi-VN)`
- **THEN** `languages.json` has `"generator": "lokate"`, `source` `en` and locales `en` and `vi-VN` with names
  `English` and `Vietnamese (Vietnam)`, source first
- **AND** it has `tables`, the sorted names of the table files written

#### Scenario: Table files

- **WHEN** a table's output is `final/UILocalize.csv`
- **THEN** `UI.csv` has the header `Key,<code>...` in language order and RFC 4180 quoting

#### Scenario: Missing and empty cells

- **WHEN** a translation is empty and the source text is not
- **THEN** its cell is empty, meaning missing
- **WHEN** the source text and the translation are both empty
- **THEN** its cell is `\e`, meaning an intentionally empty string
- **WHEN** a cell is whitespace only
- **THEN** it is kept as written

#### Scenario: Dynamic schema

- **WHEN** a table marks entries dynamic
- **THEN** `dynamic.json` has the version 1 schema with `sourceLanguage` set to the
  language code, each `output` set to the GabKit table file and each `value` in GabKit rich
  text

#### Scenario: Styles

- **WHEN** a style has color `#ffd70080` and size `1.5em`
- **THEN** `styles.json` carries both as written; `#RRGGBB(AA)` and `N%` or `Nem` are accepted

#### Scenario: Drift check

- **WHEN** a generated GabKit file differs from or is missing in the workspace
- **THEN** `generate --check` lists it as changed or missing and exits non-zero

#### Scenario: Renamed table

- **WHEN** the previous `languages.json` in the GabKit directory has `"generator": "lokate"` and lists table `T`, and this run does not produce `T`
- **THEN** Generate removes `T.csv` and `T.links.json` from that directory
- **AND** `generate --check` reports them as stale without removing them

#### Scenario: Table that stops producing links

- **WHEN** the previous marked `languages.json` lists `T`, `T` is still produced, and no `T.links.json` is produced (no link source, or the manifest was skipped for errors)
- **THEN** Generate removes `T.links.json` and `generate --check` reports it as stale

#### Scenario: Nothing else is removed

- **WHEN** the directory holds a file that no marked `languages.json` lists, a symlink, a
  subdirectory file, a name that differs from a new table only in case, or a `languages.json`
  without the Lokate marker
- **THEN** Generate leaves it alone, and it never scans the directory for stale files

#### Scenario: dynamic.json

- **WHEN** no dynamic entries remain and the previous `languages.json` is marked
- **THEN** Generate removes `dynamic.json`
- **WHEN** that `languages.json` is missing or unmarked
- **THEN** it keeps `dynamic.json` and warns `gabkit_stale_kept`

### Requirement: Cells are converted to GabKit rich text

The system SHALL convert each resolved cell to GabKit rich text and SHALL keep Lokate
styles as `<style=name>`.

#### Scenario: Sprites, breaks and case

- **WHEN** a cell contains `<sprite name=X>`, `<br>` and `<uppercase>text</uppercase>`
- **THEN** the result contains `<icon=X/>`, a newline and the upper-cased text with no
  case tag

#### Scenario: Escapes

- **WHEN** prose contains a literal `<` or `{`
- **THEN** the result writes `\<` or `\{`
- **WHEN** the source contains `\<`, `\{` or `\\`
- **THEN** it passes through as that GabKit escape and is not read as a tag
- **WHEN** the source contains any other backslash
- **THEN** the result doubles it

#### Scenario: Colour shorthand

- **WHEN** a cell contains `<#RRGGBB>`, `<#RRGGBBAA>` or `<#RGB>` closed by `</color>`
- **THEN** the result contains `<color=#...>` closed by `</color>`
- **WHEN** the value after `#` is not valid hex of those lengths
- **THEN** Validate reports `gabkit_invalid_tag`

#### Scenario: Case mapping

- **WHEN** a case span contains tags
- **THEN** the span's text is mapped as one string, so a final sigma is right, and tags and
  arguments are not mapped
- **WHEN** the column's language is `tr` or `az`
- **THEN** `i` maps to `İ` and `I` to `ı`

#### Scenario: Closing tags with spaces

- **WHEN** a cell contains `</b >`
- **THEN** it closes `<b>`

#### Scenario: Game directives

- **WHEN** a cell contains `[[prediction:slot]]`
- **THEN** it is kept as plain text

### Requirement: Validate reports unsupported GabKit text per cell

In GabKit mode the system SHALL report an error with a code, the table, key, language and
a message for each of: an unsupported tag, an unbalanced tag, an unknown style, an
argument index above 9, a malformed tag value, and a `{`-placeholder or unclosed `<` that
needs escaping. A format row has one text for every language, so an issue it has in every
language SHALL be reported once, without a language. Style definitions GabKit cannot carry
SHALL be warnings.

#### Scenario: Unsupported tag

- **WHEN** a cell contains `<u>x</u>`
- **THEN** Validate reports `gabkit_unsupported_tag` at that cell and Generate is blocked
  unless errors are ignored

#### Scenario: Unknown style

- **WHEN** a cell uses a style missing from `style.json`
- **THEN** Validate reports `gabkit_unknown_style` naming the style

#### Scenario: Unbalanced tag

- **WHEN** a cell contains `<b>x`
- **THEN** Validate reports `gabkit_unbalanced_tag`

#### Scenario: Argument index

- **WHEN** a cell contains `{10}`
- **THEN** Validate reports `gabkit_argument_index`

#### Scenario: Escaped argument

- **WHEN** a cell contains `\{0}` (a backslash before an argument, also from a numbered placeholder)
- **THEN** Validate reports `gabkit_unescaped_character`, because the text would show `{0}`

#### Scenario: Placeholder name

- **WHEN** a cell contains `{amount}`
- **THEN** Validate reports `gabkit_unescaped_character` and the message says to write `\{` in the source

#### Scenario: Format row issue

- **WHEN** a format row has `<u>` and the workspace has three languages
- **THEN** Validate reports one `gabkit_unsupported_tag` for it, without a language

### Requirement: Every GabKit diagnostic has a stable code

The system SHALL give every GabKit diagnostic one of the documented codes.

#### Scenario: Cell errors

- **WHEN** a cell is rejected
- **THEN** the code is one of `gabkit_unsupported_tag`, `gabkit_unbalanced_tag`,
  `gabkit_unknown_style`, `gabkit_argument_index`, `gabkit_unescaped_character`,
  `gabkit_invalid_tag` or `gabkit_invalid_output`

#### Scenario: Output and structure errors

- **WHEN** the output, languages, tables or dynamic schema cannot be written for GabKit
- **THEN** the code is one of `gabkit_output_invalid`,
  `gabkit_duplicate_language`, `gabkit_invalid_table_name`, `gabkit_table_name_collision`,
  `gabkit_dynamic_table_without_output`, `gabkit_dynamic_parameter_type`,
  `gabkit_serialize` or `gabkit_dynamic_serialize`

#### Scenario: Style diagnostics

- **WHEN** a style name is unusable
- **THEN** it is the error `gabkit_invalid_style_name`
- **WHEN** a style has custom markup, a bad color, an unsupported property or a bad size
- **THEN** it is the warning `gabkit_style_custom_markup`, `gabkit_style_invalid_color`,
  `gabkit_style_unsupported_property` or `gabkit_style_invalid_size`

#### Scenario: Generate warnings

- **WHEN** Generate skips `dynamic.json` because of dynamic errors, removes a stale table file, or keeps an undescribed `dynamic.json`
- **THEN** it reports the warning `gabkit_dynamic_skipped`, `gabkit_stale_removed` or `gabkit_stale_kept`
