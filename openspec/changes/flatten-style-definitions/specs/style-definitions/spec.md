## ADDED Requirements

### Requirement: Flat canonical style collection
Lokate SHALL treat the top level of `style.json` as a single map from style names to style definitions, without requiring or writing a theme wrapper.

#### Scenario: Load a flat style file
- **WHEN** a workspace opens with style definitions keyed directly by style name
- **THEN** Lokate loads those definitions into the workspace style collection

#### Scenario: Save styles
- **WHEN** a user saves style changes in the desktop application
- **THEN** Lokate writes style names directly at the top level of `style.json`

### Requirement: Legacy single-wrapper compatibility
Lokate SHALL load an existing `style.json` containing exactly one legacy wrapper around valid style definitions without treating the wrapper name as a runtime theme.

#### Scenario: Open a legacy workspace
- **WHEN** a workspace opens with one wrapper object whose children are valid style definitions
- **THEN** Lokate exposes the child style definitions as the single workspace style collection

#### Scenario: Reject ambiguous wrappers
- **WHEN** `style.json` contains multiple wrapper objects rather than direct style definitions
- **THEN** Lokate reports that the style file does not match the supported single-collection format

### Requirement: Theme-free style operations
Core generation and the desktop application SHALL look up, preview, navigate to, create, edit, and delete styles by style name only.

#### Scenario: Generate stylized output
- **WHEN** a table selects a named style from the workspace style collection
- **THEN** generation applies that style without consulting a style theme

#### Scenario: Create a style
- **WHEN** a user creates a style in Settings
- **THEN** the desktop application asks only for the style name and adds it to the single collection

#### Scenario: Inspect style metadata
- **WHEN** the desktop application lists or links to a style
- **THEN** it displays and identifies the style by name without a theme label or theme-qualified identifier
