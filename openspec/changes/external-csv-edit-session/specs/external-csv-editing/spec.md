## ADDED Requirements

### Requirement: Open the active canonical CSV
Lokate SHALL provide an `Open CSV` action in the shared Translation and Formats toolbar that opens the active table's configured source path with the operating system's associated application. Lokate MUST NOT open the table's generated output path through this action.

#### Scenario: Open a translation source
- **WHEN** a user selects `Open CSV` for a translation table with an existing configured source path
- **THEN** Lokate opens that source CSV and enters an external-edit session

#### Scenario: Open a format source
- **WHEN** a user selects `Open CSV` for a format table with both source and generated output paths
- **THEN** Lokate opens the source path and does not open the generated output

#### Scenario: Opening fails
- **WHEN** the source path is missing, invalid, or has no launchable association
- **THEN** Lokate reports the actionable error and does not retain an external-edit lock

### Requirement: Resolve unsaved row work before launch
Lokate SHALL detect unsaved key or value changes for the selected row before opening its CSV and SHALL offer Save and open, Discard and open, and Cancel choices.

#### Scenario: Save before opening
- **WHEN** the user chooses Save and open
- **THEN** Lokate saves through its existing canonical row workflow before launching the CSV

#### Scenario: Discard before opening
- **WHEN** the user chooses Discard and open
- **THEN** Lokate restores the loaded row values before launching the CSV

#### Scenario: Cancel opening
- **WHEN** the user chooses Cancel
- **THEN** Lokate retains the draft and does not start an external-edit session

### Requirement: Freeze Lokate during external editing
Lokate SHALL keep the loaded workspace frozen while an external-edit session is active. Read-only navigation and inspection SHALL remain available, while commands that write the current workspace or its metadata MUST be rejected by the backend and unavailable in the interface.

#### Scenario: Intermediate external save
- **WHEN** the external editor saves the CSV before the user completes the session
- **THEN** Lokate continues serving the previously loaded workspace without refreshing

#### Scenario: Attempt a workspace mutation
- **WHEN** a button, shortcut, command-palette action, or direct command attempts to mutate the locked workspace
- **THEN** Lokate rejects the mutation and keeps the external-edit session active

#### Scenario: Continue inspecting data
- **WHEN** the user navigates among read-only views during the external session
- **THEN** Lokate displays data from the frozen workspace session

#### Scenario: Attempt to switch workspaces
- **WHEN** the user tries to open another workspace during the external session
- **THEN** Lokate keeps the current workspace open and instructs the user to finish external editing first

### Requirement: Explicitly complete and reload
Lokate SHALL expose a persistent top-bar external-edit status with the CSV identity, a Reopen action, and an explicit completion action. Lokate MUST reload only when the user invokes completion, not on window focus or intermediate file changes.

#### Scenario: Reload a changed valid CSV
- **WHEN** the user confirms the CSV is closed and the workspace parses successfully
- **THEN** Lokate replaces the frozen session, clears the external-edit lock and undo/redo history, and announces success

#### Scenario: Reload an unchanged CSV
- **WHEN** the user confirms completion without changing the CSV
- **THEN** Lokate successfully reloads and exits external-edit mode

#### Scenario: Reopen the CSV
- **WHEN** the user selects Reopen during the external-edit session
- **THEN** Lokate opens the same configured source path without creating another session

### Requirement: Recover from reload failures
Lokate SHALL retain the frozen workspace and external-edit lock when completion cannot parse the current workspace. The interface SHALL identify the affected CSV and provide Reopen and Try reload actions.

#### Scenario: Malformed CSV
- **WHEN** completion encounters malformed CSV content
- **THEN** Lokate keeps read-only external-edit mode, displays the parse error, and allows the CSV to be reopened and retried

#### Scenario: Deleted CSV
- **WHEN** completion finds that the configured CSV no longer exists
- **THEN** Lokate keeps read-only external-edit mode and explains that the file must be restored before retrying

### Requirement: Preserve useful view state after reload
Lokate SHALL preserve the active tab, table, language, searches, and selected row key when those entities remain available, and SHALL refresh all CSV-dependent derived UI state.

#### Scenario: Selected row still exists
- **WHEN** a successful reload still contains the active table and row
- **THEN** Lokate restores that selection and refreshes its row, preview, references, completions, validation, change, stale, and AI draft data

#### Scenario: Selected row was removed
- **WHEN** a successful reload no longer contains the selected row
- **THEN** Lokate clears the inspector without selecting stale data

#### Scenario: Shared source aliases
- **WHEN** multiple logical tables use the externally edited source path
- **THEN** Lokate reloads the whole workspace so every alias reflects the canonical CSV
