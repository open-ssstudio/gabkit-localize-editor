## ADDED Requirements

### Requirement: Persistent manual Tools disclosure
The desktop application SHALL keep the Tools navigation disclosure under explicit user control instead of treating it as a transient outside-click dropdown.

#### Scenario: User opens or closes Tools
- **WHEN** the user activates the Tools summary with pointer or keyboard input
- **THEN** the disclosure toggles between open and closed

#### Scenario: User interacts outside Tools
- **WHEN** Tools is open and the user clicks elsewhere or navigates to a tool destination
- **THEN** Tools remains open

#### Scenario: User dismisses Tools with the keyboard
- **WHEN** Tools is open and focused navigation receives Escape
- **THEN** Tools closes and focus returns to its summary

### Requirement: Contextual explicit refresh
The desktop application SHALL provide one top-bar refresh control that unconditionally reloads canonical data for the current table context or workspace context.

#### Scenario: Refresh from a table view
- **WHEN** Translation or Formats has a selected table and the user activates refresh
- **THEN** Lokate rereads the workspace session from disk and updates the selected table while preserving its language, filters, and selected key when still available

#### Scenario: Refresh from another view
- **WHEN** the user activates refresh outside Translation and Formats
- **THEN** Lokate rereads the full workspace from disk, invalidates derived frontend catalogs, and preserves valid view and selection state

#### Scenario: Refresh is unavailable during external CSV editing
- **WHEN** the workspace is frozen for an external CSV editing session
- **THEN** the contextual refresh control is disabled and backend refresh requests are rejected without replacing the frozen session

### Requirement: Refresh protects unsaved work
The desktop application MUST require confirmation before a refresh replaces affected unsaved in-memory edits.

#### Scenario: Current table contains unsaved edits
- **WHEN** the user requests a table refresh with unsaved row or workflow edits
- **THEN** Lokate offers to discard and refresh or cancel without changing the draft

#### Scenario: Workspace contains unsaved edits
- **WHEN** the user requests a workspace refresh while any in-memory editor is dirty
- **THEN** Lokate identifies the affected work and proceeds only after explicit discard confirmation

#### Scenario: Refresh has no affected unsaved edits
- **WHEN** the user requests refresh and the selected scope has no dirty in-memory state
- **THEN** Lokate refreshes immediately without a confirmation dialog
