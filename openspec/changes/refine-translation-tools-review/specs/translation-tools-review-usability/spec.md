## ADDED Requirements

### Requirement: Translation is the leading workspace tool
The application SHALL label the string-editing destination `Translation` and SHALL place it first within the Tools navigation group for every role that can access it.

#### Scenario: Developer opens Translation from Tools
- **WHEN** a developer opens the Tools navigation group
- **THEN** Translation is the first tool and opens the existing string-editing workspace

#### Scenario: Translation remains identifiable in collapsed navigation
- **WHEN** the focus rail is collapsed and Translation is active
- **THEN** Tools indicates the active state and its flyout identifies Translation as the first tool

### Requirement: Translation and Formats share one browsing hierarchy
The application SHALL present the table or format-group selector, visible-entry count, and row search in that order in both Translation and Formats. Translation SHALL additionally expose its language control, while Formats SHALL omit it because format rows are language-independent.

#### Scenario: Compare Translation and Formats toolbars
- **WHEN** a developer switches between Translation and Formats at the same window size
- **THEN** equivalent table, count, search, and create controls retain the same relative position and grouping without an empty language slot in Formats

#### Scenario: Toolbar adapts to compact width
- **WHEN** the middle pane cannot fit the multi-column toolbar
- **THEN** controls reflow in DOM order without overlap, clipping, or a Formats-only alternative layout

### Requirement: Create-key identity is key-first
The application SHALL show the target table and localization key when creating a new string or key and SHALL NOT expose the optional internal ID input in that flow.

#### Scenario: Open create flow from either entry point
- **WHEN** a user invokes New string or New key
- **THEN** the composer presents Table and Key as the identity fields and no Id field is visible

### Requirement: Rendered preview label is visually attached
The application SHALL place the Rendered label and preview controls immediately adjacent to the rendered preview surface in the edit-value composer.

#### Scenario: Edit an existing value
- **WHEN** the Edit Value composer opens
- **THEN** the Rendered label has only the compact local spacing of its preview group before the preview box

### Requirement: Review values support complete reading and copying
The application SHALL keep Review rows compact while allowing users to select visible cell text and open the complete cell content in a readable, selectable surface.

#### Scenario: Select visible review text
- **WHEN** a user drags across text in a Review cell preview
- **THEN** the browser selects the text without toggling the cell's AI or baseline selection state

#### Scenario: Read a truncated value
- **WHEN** a Review cell contains more text than its compact preview can show and the user activates View full text
- **THEN** a dialog shows the full relevant value or comparison values with wrapping, scrolling, text selection, and a copy-all action

#### Scenario: Close full-text review with the keyboard
- **WHEN** the full-text dialog is open and the user presses Escape
- **THEN** the dialog closes and covered Review controls do not handle the keypress
