## ADDED Requirements

### Requirement: Safe workspace destination
The system SHALL create a starter workspace as a new child of a user-selected existing parent directory and SHALL NOT overwrite or merge with an existing destination.

#### Scenario: Valid new destination
- **WHEN** the user supplies an existing parent directory and a valid unused workspace name
- **THEN** the system creates exactly one new child workspace at that destination

#### Scenario: Invalid or occupied destination
- **WHEN** the parent is unavailable, the name is invalid, or the destination already exists
- **THEN** the system reports an actionable error and leaves existing filesystem content unchanged

### Requirement: Complete starter contents
The system SHALL generate a loadable English/Vietnamese Pocket Garden workspace containing two translator CSV tables, configured outputs, one registered JSON reference, one flat named style, and one intentional missing Vietnamese translation.

#### Scenario: Starter loads through the canonical loader
- **WHEN** starter creation completes
- **THEN** `Workspace::load` recognizes English as source, Vietnamese as target, the `basics` and `plants` tables, `garden_config`, and the top-level `highlight` style

#### Scenario: Examples resolve
- **WHEN** the starter values are previewed or generated
- **THEN** the JSON example resolves `daily_water` to `3`, the style example renders green bold text, and the placeholder example preserves `{plant}` in both languages

### Requirement: Atomic starter publication
The system SHALL validate the staged starter before publishing it at the requested destination and SHALL remove unpublished staging data after a failure.

#### Scenario: Template validation fails
- **WHEN** staged template files cannot be loaded as a Lokate workspace
- **THEN** the requested destination is not published and no partial workspace remains there

### Requirement: Chooser creation flow
The no-workspace Home screen SHALL offer starter creation as its primary action while retaining existing folder opening, manual-path opening, and recent workspaces.

#### Scenario: Open creation dialog
- **WHEN** the user activates Create starter workspace
- **THEN** an accessible dialog presents the default workspace name, parent-folder chooser, fixed language pairing, template summary, and create/cancel actions

#### Scenario: Cancel creation
- **WHEN** the user cancels the parent-folder chooser or creation dialog
- **THEN** no workspace is created and the user remains on the chooser screen

#### Scenario: Creation error
- **WHEN** creation fails
- **THEN** the dialog remains open with the entered values and an actionable inline error

### Requirement: Immediate first-value activation
The system SHALL open a successfully created starter through the normal workspace activation path and focus the intentional practice translation.

#### Scenario: Successful creation
- **WHEN** the backend publishes the starter workspace
- **THEN** the app adds it to recents, opens the Editor, selects `basics`, Vietnamese, and `ready_to_grow`, and explains the next validation action

### Requirement: Responsive and accessible interaction
The creation flow SHALL preserve Lokate's semantic theme, keyboard, focus, loading, error, and compact-window behavior.

#### Scenario: Keyboard and compact use
- **WHEN** the dialog is operated by keyboard or shown in a compact window
- **THEN** every field and action remains reachable, focus returns to the trigger after closing, and content does not clip outside the viewport
