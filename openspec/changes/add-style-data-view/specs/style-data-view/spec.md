## ADDED Requirements

### Requirement: First-class style data navigation
Lokate SHALL provide a Style data destination in the workspace Tools navigation and command palette when a workspace is open.

#### Scenario: Open from the Focus Rail
- **WHEN** a user activates Style data in the Tools group
- **THEN** Lokate opens the dedicated style data view and marks that destination active

#### Scenario: Open an inline style reference
- **WHEN** a user opens a recognized rich-text style reference
- **THEN** Lokate opens the style data view with that style selected and visible

### Requirement: Searchable style index
The style data view SHALL list the workspace's styles by name, provide search, and preserve keyboard navigation within the visible result set.

#### Scenario: Filter styles
- **WHEN** a user enters text in the style search field
- **THEN** Lokate shows only definitions matching the style name or supported field values

#### Scenario: Focus style search
- **WHEN** a user presses Ctrl/Cmd+F while the style data view is active
- **THEN** Lokate focuses and selects the style search field

### Requirement: Focused style definition editor
The style data view SHALL edit one selected style at a time and expose every supported style field with a live preview.

#### Scenario: Select a style
- **WHEN** a user selects a style from the index
- **THEN** Lokate shows its name, live preview, color, size, bold/italic flags, opening markup, and closing markup

#### Scenario: Modify a style
- **WHEN** a user changes a supported field
- **THEN** the preview updates immediately and the view reports unsaved changes

#### Scenario: No styles exist
- **WHEN** the workspace style collection is empty
- **THEN** Lokate shows a clear empty state and keeps New style available

### Requirement: Style persistence actions
The style data view SHALL create, delete, save, and discard style edits through the existing canonical workspace workflow.

#### Scenario: Save from the header
- **WHEN** a user activates Save changes with valid unsaved style edits
- **THEN** Lokate saves the flat style collection and updates the view to Saved

#### Scenario: Save from the keyboard
- **WHEN** a user presses Ctrl/Cmd+S while style edits are unsaved
- **THEN** Lokate invokes the same save behavior as the header action

#### Scenario: Delete a style
- **WHEN** a user confirms deletion of the selected style
- **THEN** Lokate removes it from the pending style collection and selects another available style or shows the empty state

### Requirement: Responsive style data layout
The style data view SHALL keep search, selection, editing fields, preview, and save status usable at supported desktop and compact widths.

#### Scenario: Compact window
- **WHEN** the application width reaches the compact layout breakpoint
- **THEN** the style index stacks above the editor and both regions remain internally navigable without horizontal page overflow
