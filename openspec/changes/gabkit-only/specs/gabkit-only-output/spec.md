## ADDED Requirements

### Requirement: GabKit is the only output

The system SHALL write only GabKit output on Generate, into `gabkit.output` of
`loc.json` (default `gabkit`), whether or not `loc.json` has a `gabkit` object, and
SHALL NOT write TMP tables, `final/` files, `.additionalfile`, C# link data,
`.link.json` companions or `character-set/` files.

#### Scenario: No gabkit object

- **WHEN** `loc.json` has no `gabkit` object
- **THEN** Generate writes `gabkit/languages.json`, the table files and `styles.json`
- **AND** Validate reports GabKit diagnostics

#### Scenario: Output directory escapes the workspace

- **WHEN** `gabkit.output` is empty, absolute or contains `..`
- **THEN** Validate reports `gabkit_output_invalid` and Generate is blocked

#### Scenario: Malformed value

- **WHEN** `gabkit` in `loc.json` is null, not an object, or its `output` is not a string
- **THEN** loading the workspace fails with a message that names `gabkit`

### Requirement: Output safety rules are kept

The system SHALL keep the output directory dedicated, refuse symbolic links in it,
refuse to write over a workspace-owned file, and remove only files that a previous
run listed in a `languages.json` carrying `"generator": "lokate"`.

#### Scenario: Directory holds workspace files

- **WHEN** `gabkit.output` is `translator`, `resource`, `.lokate`, a JSON source directory
  or a directory of a legacy `output`
- **THEN** Validate reports `gabkit_output_invalid` and nothing is written

#### Scenario: Symlink to a legacy output

- **WHEN** `gabkit/UI.csv` is a symlink to a workspace-owned file
- **THEN** Generate skips it with a `gabkit_output_invalid` warning and leaves the target unchanged

#### Scenario: Stale table file

- **WHEN** a table listed by the previous `languages.json` is no longer exported
- **THEN** Generate removes its `<Name>.csv` and `<Name>.links.json` and no unlisted file

### Requirement: Tables are exported by name

The system SHALL export a table as `<Name>.csv` when its `loc.json` entry has `export`
(letters, digits, `_` and `-`), SHALL accept a legacy `output` as the name (file stem
without `Localize`) when `export` is absent, and SHALL report each legacy `output` and
`dynamicAnalyzer` as a `deprecated_setting` warning without failing the load.

#### Scenario: Legacy workspace

- **WHEN** a table has `"output": "final/UILocalize.csv"` and no `export`
- **THEN** the table exports as `UI.csv` and loading adds one `deprecated_setting` warning

#### Scenario: Name collision

- **WHEN** two tables produce the same export name
- **THEN** Validate reports `gabkit_table_name_collision`

#### Scenario: Dynamic rows without export

- **WHEN** a table without an export name has a row marked dynamic
- **THEN** Validate reports `gabkit_dynamic_table_without_output`
