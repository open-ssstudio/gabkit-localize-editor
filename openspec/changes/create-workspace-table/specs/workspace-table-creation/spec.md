## ADDED Requirements

### Requirement: Safe table source creation
The system SHALL create a table only at a new safe workspace-relative CSV path and SHALL NOT overwrite or register an existing source file.

#### Scenario: Create translator source
- **WHEN** a developer submits a valid translation-table request
- **THEN** the system creates an empty CSV headed `Key`, `Id`, and every configured workspace language in order

#### Scenario: Create format source
- **WHEN** a developer submits a valid format-table request
- **THEN** the system creates an empty CSV headed `Key` and `Format`

#### Scenario: Unsafe or occupied source
- **WHEN** the path is absolute, traverses outside the workspace, is not a CSV, conflicts with another configured source, or already exists
- **THEN** the system reports an actionable error and leaves canonical files unchanged

### Requirement: Compatible `loc.json` registration
The system SHALL append the created table configuration to `loc.json` while preserving existing entries and unknown fields.

#### Scenario: Common configuration
- **WHEN** creation succeeds
- **THEN** the appended object contains the key, path, type marker when needed, and any nonempty output selected by the user

#### Scenario: BOM-prefixed configuration
- **WHEN** an otherwise valid `loc.json` starts with a UTF-8 byte-order mark
- **THEN** table creation parses and updates it with the same compatibility as normal workspace loading

#### Scenario: Generated output opt-in
- **WHEN** a developer turns on Generated output
- **THEN** the dialog reveals an editable suggested output path and includes it in `loc.json`, while leaving the toggle off omits the output field

#### Scenario: Advanced configuration
- **WHEN** optional style, linkable, or link-source settings are enabled in the desktop creation dialog
- **THEN** only those configured fields are appended using the existing `loc.json` wire names

#### Scenario: Legacy settings remain out of the creation flow
- **WHEN** a developer expands Advanced settings
- **THEN** the dialog does not offer legacy keyword or stylized-reference controls, while existing workspace entries using those fields remain compatible

#### Scenario: Invalid configuration
- **WHEN** the key conflicts case-insensitively, a style is missing, link target metadata is invalid, or a link-source expression is invalid or lacks an `id` capture
- **THEN** creation fails before either canonical file changes

### Requirement: Failure-safe multi-file mutation
The system SHALL snapshot the previous `loc.json` and SHALL NOT leave a new unregistered CSV when configuration persistence fails.

#### Scenario: Configuration write failure
- **WHEN** the CSV was created but replacing `loc.json` fails
- **THEN** the newly created CSV is removed and the original `loc.json` remains available

### Requirement: Desktop creation flow
The table browser SHALL expose creation to developers and guide successful creation into the matching editing workflow.

#### Scenario: Open from a table browser
- **WHEN** the developer activates New table from Editor or Formats
- **THEN** one accessible dialog opens with the matching type preselected, editable conventional path suggestions, and advanced disclosure

#### Scenario: Successful activation
- **WHEN** table creation completes
- **THEN** the app refreshes the workspace, navigates to Editor or Formats, selects the new table, and opens the existing first-row composer

#### Scenario: Locked or translator workflow
- **WHEN** the workspace is write-locked or the app is in Translator mode
- **THEN** New table remains unavailable and explains why

#### Scenario: Validation or command failure
- **WHEN** creation cannot complete
- **THEN** the dialog remains open with its entered values and an actionable inline error

#### Scenario: Activation failure after creation
- **WHEN** the CSV and `loc.json` entry are created but refreshing, navigating, or opening the first-row composer fails
- **THEN** the dialog closes and the app reports that creation succeeded with instructions to reopen the workspace

### Requirement: Responsive and accessible interaction
The creation dialog and table-browser action SHALL preserve Lokate's semantic theme, focus, keyboard, and compact-window behavior.

#### Scenario: Keyboard and compact use
- **WHEN** the flow is operated by keyboard or shown in a compact window
- **THEN** every field and action remains reachable, dialog focus is managed, and content scrolls without clipping outside the viewport
