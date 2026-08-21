## ADDED Requirements

### Requirement: Canonical per-key Dynamic state

The system SHALL read and write an optional `Dynamic` boolean column on translator CSV rows, defaulting each key to false when the column or value is absent.

#### Scenario: Marked and unmarked rows load
- **WHEN** a translator CSV contains `true`, `false`, and blank Dynamic values
- **THEN** only the `true` row is marked and the others are unmarked

#### Scenario: Invalid value loads safely
- **WHEN** a Dynamic cell is neither blank nor a case-insensitive boolean
- **THEN** the key is treated as unmarked and workspace loading reports a warning

#### Scenario: Column is preserved
- **WHEN** a translator table has a Dynamic column and every row is unmarked
- **THEN** a later table write retains the column with false values after the language columns

### Requirement: Atomic Dynamic mutations

The system SHALL set Dynamic state for one or more translator keys atomically and integrate the mutation with desktop undo and redo.

#### Scenario: Batch contains a missing key
- **WHEN** a batch includes any key that does not exist
- **THEN** no row is changed and no CSV write occurs

#### Scenario: Row lifecycle preserves intent
- **WHEN** an unmarked row is created, a marked row is renamed or duplicated, or a row is deleted
- **THEN** creation defaults false, rename preserves the flag, duplication copies it, and deletion removes it

### Requirement: One deterministic aggregate

The system SHALL generate exactly one version 1 dynamic additional file containing all and only marked translator keys, ordered deterministically by table and key.

#### Scenario: Marked keys span tables
- **WHEN** multiple keys in multiple translator tables are marked
- **THEN** one `LokateDynamic*.additionalfile` contains all of them in deterministic order

#### Scenario: Marked key has no placeholders
- **WHEN** a marked source value contains no placeholders
- **THEN** its entry contains the resolved value and an empty `params` array

#### Scenario: Unmarked key has placeholders
- **WHEN** an unmarked source value contains placeholders
- **THEN** it is omitted from the dynamic additional file

#### Scenario: Last mark is removed
- **WHEN** no translator key remains marked
- **THEN** generation produces no dynamic file and clears known stale dynamic artifacts

### Requirement: Key-scoped dynamic validation

The system SHALL apply dynamic-specific validation and forced-generation safety only to marked keys and shared dynamic configuration.

#### Scenario: Marked key has a placeholder error
- **WHEN** a marked key has a blocking placeholder error
- **THEN** the dynamic aggregate is withheld even during forced generation

#### Scenario: Unmarked key has an unrelated error
- **WHEN** an unmarked key has an error and forced generation is requested
- **THEN** the valid marked-key aggregate may still be written

#### Scenario: Analyzer configuration conflicts
- **WHEN** marked keys belong to tables with conflicting `dynamicAnalyzer` values
- **THEN** validation reports an error and withholds the aggregate

### Requirement: Desktop Dynamic controls

The Strings workspace SHALL display and edit Dynamic state through accessible single-key and bulk controls.

#### Scenario: Developer selects a key
- **WHEN** a developer selects a translator key
- **THEN** the inspector shows an immediate-save Dynamic localization checkbox and the row shows a Dynamic badge when marked

#### Scenario: Translator selects a marked key
- **WHEN** a translator selects a marked key
- **THEN** the state remains visible but cannot be changed

#### Scenario: Developer selects multiple keys
- **WHEN** a developer has multiple strings selected
- **THEN** Mark dynamic and Unmark dynamic actions update the selection in one undoable batch
