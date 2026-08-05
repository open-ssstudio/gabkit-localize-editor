## ADDED Requirements

### Requirement: Direct safe generation action
The desktop application SHALL expose a standalone green `Generate` action in the top bar for developer workspaces, outside the Workspace menu, and SHALL invoke the existing validation-respecting generation behavior.

#### Scenario: Developer generates valid outputs
- **WHEN** a developer activates `Generate` from the top bar in an open workspace without blocking validation errors
- **THEN** the application generates outputs through the existing generation command

#### Scenario: Workspace has validation errors
- **WHEN** a developer activates the top-bar `Generate` action while blocking validation errors exist
- **THEN** normal generation remains blocked and the explicit generate-despite-errors action remains available from the Workspace menu

#### Scenario: Translator workspace role
- **WHEN** the active workspace role is translator
- **THEN** the top-bar `Generate` action is not shown

### Requirement: Composer JSON path completion
The desktop application SHALL offer segment-aware JSON-path suggestions while a user types a JSON reference in the Edit Value composer or one of its Args fields and SHALL preserve canonical bracketed JSON reference syntax when a suggestion is accepted.

#### Scenario: User types a JSON reference
- **WHEN** a user types a `json.` reference prefix in the Edit Value textarea
- **THEN** matching JSON files or path segments from the existing completion index are shown near the textarea

#### Scenario: User types a JSON argument reference
- **WHEN** a user types a `json.` reference prefix in an Args field
- **THEN** matching JSON files or path segments are shown near that argument field using the shared completion index and the JSON path metadata already loaded by the workspace

#### Scenario: Loaded JSON files are available before the completion index
- **WHEN** the workspace JSON files and their scalar path metadata are loaded but the shared completion index has no JSON entries yet
- **THEN** typing `json.` still shows suggestions derived from those loaded files

#### Scenario: Suggestions open inside Edit Value
- **WHEN** JSON suggestions open for a value or Args field inside the Edit Value modal
- **THEN** the suggestion listbox is painted above the modal backdrop and remains visible at desktop and compact window sizes

#### Scenario: User accepts a completion with the keyboard
- **WHEN** JSON suggestions are open and the user navigates with Arrow keys and accepts with Enter or Tab
- **THEN** the selected segment is inserted, the active option remains visible, and completion continues for branches or closes for a leaf value

#### Scenario: User dismisses completion
- **WHEN** JSON suggestions are open and the user presses Escape or clicks outside the completion surface
- **THEN** the suggestions close without changing the edited value

#### Scenario: User selects a completion with a pointer
- **WHEN** a user activates a JSON suggestion with a pointer
- **THEN** the selected segment is inserted without moving active selection merely from passive pointer hover

### Requirement: Format-group argument preview
The desktop application SHALL render every format-group Args input into its adjacent read-only output using the active workspace and preview language.

#### Scenario: JSON argument is resolved
- **WHEN** a user enters a JSON reference in the editable box of an Args row
- **THEN** the adjacent output box shows the resolved JSON value for the active preview language

#### Scenario: Argument resolution is unavailable
- **WHEN** native preview resolution fails or no workspace is available
- **THEN** the adjacent output remains populated using the local argument rendering fallback
