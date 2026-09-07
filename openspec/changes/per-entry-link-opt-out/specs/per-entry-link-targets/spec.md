## ADDED Requirements

### Requirement: Canonical per-entry Link state
The system SHALL read and write an optional `IsLink` boolean column on translator CSV rows and SHALL treat missing or blank values as inheriting the effective linkable table default.

#### Scenario: Existing linkable table has no column
- **WHEN** a translator table is linkable and its CSV has no `IsLink` column
- **THEN** every row remains an eligible link target and unrelated row edits do not add the column

#### Scenario: Explicit row values load
- **WHEN** a linkable translator CSV contains blank, case-insensitive `true`, and case-insensitive `false` `IsLink` values
- **THEN** blank and true rows are eligible targets and only the false row is opted out

#### Scenario: Invalid value loads safely
- **WHEN** an `IsLink` cell is neither blank nor a case-insensitive boolean
- **THEN** the row inherits linked status and workspace loading reports a warning

#### Scenario: Column is preserved
- **WHEN** a translator table already has an `IsLink` column
- **THEN** later table writes retain it after the language and optional `Dynamic` columns while keeping inherited cells blank

### Requirement: Effective alias linkability
The system SHALL expose Link state only when a canonical translator table is effectively linkable through any configured alias, including legacy `stylize` inference.

#### Scenario: Later alias provides linkability
- **WHEN** multiple aliases share one translator CSV and a non-canonical alias is configured as linkable
- **THEN** the canonical table and all of its rows expose effective Link state

#### Scenario: Link configuration is removed
- **WHEN** a table retains `IsLink` cells but no alias is effectively linkable
- **THEN** the cells do not make the table a link provider and Link editing is unavailable

### Requirement: Atomic Link mutations
The system SHALL set Link state for one or more effectively linkable translator keys atomically and integrate the mutation with desktop undo and redo.

#### Scenario: Batch contains a missing key
- **WHEN** a Link batch includes any key that does not exist
- **THEN** no row is changed and no CSV write occurs

#### Scenario: First explicit edit adds the column
- **WHEN** a developer changes Link state in a table without an `IsLink` column
- **THEN** Lokate writes the column once and stores the selected rows' explicit values

#### Scenario: Row lifecycle preserves intent
- **WHEN** an inherited row is created, a row is renamed or duplicated, or a row is deleted
- **THEN** creation inherits linked status, rename and duplication preserve the override, and deletion removes it with the row

### Requirement: Opted-out targets are absent from generated relationships
The system SHALL omit opted-out translator rows from normalized link targets and every derived C# target collection without changing source ownership or ordinary localization output.

#### Scenario: Opted-out target is referenced
- **WHEN** a link-source row directly references an existing target whose effective Link state is false
- **THEN** the target is absent from the JSON target list and generated C# data without an unresolved-target diagnostic

#### Scenario: Source loses its only target
- **WHEN** every linkable target referenced by a valid source is opted out
- **THEN** the normalized manifest retains the source with an empty target list

#### Scenario: Same target is referenced through aliases
- **WHEN** multiple linkable aliases resolve to the same opted-out canonical row
- **THEN** no alias contributes that row to generated relationship targets

### Requirement: Unity-style inspector properties
The Strings inspector SHALL display Dynamic and Link state through accessible immediate-save checkboxes for single and multiple selections.

#### Scenario: Single linkable row is selected
- **WHEN** a user selects one row in an effectively linkable translator table
- **THEN** the inspector shows Dynamic and Link properties before AI actions, with Link reflecting the row's effective state

#### Scenario: Multiple rows share a value
- **WHEN** all selected rows have the same effective property value
- **THEN** its checkbox is checked for all true or empty for all false

#### Scenario: Multiple rows have mixed values
- **WHEN** selected rows contain both true and false values
- **THEN** the checkbox displays an indeterminate dash and exposes an accessible mixed state

#### Scenario: Mixed value is clicked
- **WHEN** a developer clicks an empty or mixed property checkbox
- **THEN** the property is enabled for every selected row in one undoable batch

#### Scenario: Checked value is clicked
- **WHEN** a developer clicks a checked property checkbox
- **THEN** the property is disabled for every selected row in one undoable batch

#### Scenario: Translator inspects properties
- **WHEN** the active role cannot edit row structure
- **THEN** the current property states remain visible but disabled
