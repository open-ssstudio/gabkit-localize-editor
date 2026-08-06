## ADDED Requirements

### Requirement: Explicit Strings row selection
The desktop application SHALL provide Windows-style multi-row selection in the
Strings tab and SHALL retain a list-toolbar checkbox for visible select-all and
mixed-state feedback.

#### Scenario: Select rows without changing tabs
- **WHEN** a user selects two or more visible string rows
- **THEN** the rows remain selected in the active table and the Translation
  details pane changes to a bulk workspace showing the selected count

#### Scenario: Plain-click a row
- **WHEN** a user clicks a row without Ctrl/Cmd or Shift
- **THEN** the application clears the previous multi-selection, selects that
  row, and opens it in the single-row inspector

#### Scenario: Toggle one row
- **WHEN** a user Ctrl/Cmd-clicks a row
- **THEN** the application toggles that row without changing the membership of
  other selected rows

#### Scenario: Select an anchored range
- **WHEN** a user Shift-clicks a visible row after establishing an anchor
- **THEN** the application replaces the selection with the contiguous visible
  range from the anchor to that row

#### Scenario: Add an anchored range
- **WHEN** a user Ctrl/Cmd+Shift-clicks a visible row after establishing an
  anchor
- **THEN** the application adds that contiguous visible range to the current
  selection

#### Scenario: Drag across visible rows
- **WHEN** a user presses a row and drags across other visible rows
- **THEN** the application toggles the starting row and every crossed row once,
  selecting unselected rows and deselecting selected rows without changing rows
  outside the visible list

#### Scenario: Select all visible filtered rows
- **WHEN** a user activates the list-header checkbox while a search filter is
  active
- **THEN** the application selects the visible matching rows and exposes checked
  or mixed state accurately

### Requirement: Filter actionable Strings rows
The desktop application SHALL let users filter the Strings list by missing
localization across any language or by source content changed in the current
session, and SHALL compose that filter with search and visible-row selection.

#### Scenario: Find incomplete rows
- **WHEN** a user chooses Missing localization
- **THEN** the Strings list contains only rows with at least one absent or blank
  language cell, regardless of the currently selected language

#### Scenario: Find source edits from this session
- **WHEN** a user chooses Changed this session
- **THEN** the Strings list contains rows whose source-language cell changed in
  an active session transaction and rows created in the current session

#### Scenario: Undo a session change
- **WHEN** the user undoes the transaction responsible for a row appearing in
  Changed this session
- **THEN** that transaction no longer makes the row match the filter

#### Scenario: Select all under a status filter
- **WHEN** a status filter and optional search query are active and the user
  activates the list-header checkbox
- **THEN** only rows matching both the filter and search query are added to the
  current selection

#### Scenario: Leave the active table
- **WHEN** a user changes the active table or leaves the Strings tab
- **THEN** the application clears the table-scoped row selection before any
  later bulk action can run

### Requirement: Scoped bulk AI draft generation
The bulk workspace SHALL let the user choose the effective AI model and either
one target language or all target languages, SHALL show the resulting cell
count, and SHALL generate pending drafts through the existing reviewable batch
workflow.

#### Scenario: Generate for one language
- **WHEN** a user selects multiple rows, chooses one non-source language, and
  activates Generate drafts
- **THEN** the application requests drafts for each selected row in that
  language and leaves the results pending for review

#### Scenario: Generate for all target languages
- **WHEN** a user selects multiple rows, chooses All target languages, and
  activates Generate drafts
- **THEN** the application requests drafts for every selected row and every
  non-source language available to the active table

#### Scenario: Pending draft already exists
- **WHEN** the requested batch contains a row-language cell with an existing
  pending AI draft
- **THEN** the application skips that cell rather than creating a duplicate
  request

#### Scenario: Preview representative context
- **WHEN** a user activates Preview context for a selected batch
- **THEN** the application shows a clearly labeled representative effective AI
  context together with the full row and language scope of the batch

### Requirement: Safe bulk deletion
The bulk workspace SHALL require explicit confirmation before deleting selected
rows, SHALL group successful deletions into one undoable action, and SHALL
report partial failures.

#### Scenario: Confirm bulk deletion
- **WHEN** a user confirms deletion of multiple selected strings
- **THEN** the application deletes each valid row, refreshes the Strings list,
  and records the successful changes as one undo group

#### Scenario: Cancel bulk deletion
- **WHEN** a user declines the count-specific deletion confirmation
- **THEN** no row is deleted and the current selection remains unchanged

#### Scenario: One selected row fails to delete
- **WHEN** one row in a confirmed batch cannot be deleted
- **THEN** the application preserves that row in the selection, reports the
  failure, and retains successful deletions in the undo group

### Requirement: Accessible and responsive bulk state
The selection and bulk workspace SHALL expose programmatic checked, mixed,
selected, count, and disabled states and SHALL remain usable at the supported
compact desktop breakpoints.

#### Scenario: Keyboard selection
- **WHEN** keyboard focus reaches a row or the toolbar checkbox
- **THEN** the user can activate the row or change the visible select-all state
  and receives a visible focus indicator

#### Scenario: Compact window
- **WHEN** the Strings tab is displayed at a compact supported width with two or
  more rows selected
- **THEN** the bulk controls reflow without hiding the selection count, language
  scope, model, generate action, or delete action
