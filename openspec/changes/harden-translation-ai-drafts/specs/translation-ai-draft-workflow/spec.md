## ADDED Requirements

### Requirement: Edit Value language is local
The system SHALL keep the Edit Value language independent from the Translation details language and use it consistently for the modal's editable value, rendered preview, and save destination.

#### Scenario: Change modal preview language
- **WHEN** a user changes Preview language in Edit Value
- **THEN** the editable value and rendered preview switch to that language, Save targets that language, and Translation details remains unchanged until the modal closes

#### Scenario: Switch away and back before saving
- **WHEN** a user edits one language, switches to another language, and then switches back
- **THEN** Edit Value restores the unsaved modal value for the first language without writing either value prematurely

### Requirement: Rendered translation text is readable
The system SHALL render translation preview text slightly larger than surrounding field metadata while preserving the established layout.

#### Scenario: View rendered translation
- **WHEN** a user views rendered text in Translation details or Edit Value
- **THEN** the rendered content uses the enhanced readable text size without clipping its controls

### Requirement: Translation AI generates every target language
The system SHALL generate pending AI drafts for every target language of the active translator table, excluding the source language and cells that already have a pending draft.

#### Scenario: Generate from Translation details
- **WHEN** a user selects Generate all languages in the AI dialog
- **THEN** the system submits the remaining target-language cells through batch generation and lists the resulting drafts by language

### Requirement: Pending drafts remain visible in Review
The system SHALL show pending AI drafts in Review even when their key has no stale, missing, external, or release-diff cell.

#### Scenario: Close AI dialog after generation
- **WHEN** draft generation completes and the user closes the AI dialog and opens Review
- **THEN** Review shows the key and each pending draft cell in the Attention view

### Requirement: Stale-key failures are actionable
The system SHALL identify the operation, table, key, and language when a save or AI draft acceptance cannot find its target row.

#### Scenario: Save an obsolete row selection
- **WHEN** a user saves a row whose key was renamed or deleted since selection
- **THEN** the system reports the full row identity, refreshes the row list, and asks the user to select the current row before retrying

#### Scenario: Accept an orphaned AI draft
- **WHEN** a user accepts a pending draft whose table key no longer exists
- **THEN** the system identifies the draft and row and instructs the user to discard or regenerate it

### Requirement: Saved editor selection is retained
The system SHALL refresh a saved Translation or Format row without clearing its active table, key, or language selection and SHALL inspect the captured saved key rather than mutable editor state.

#### Scenario: Save a translation value
- **WHEN** a user saves an edited Translation cell
- **THEN** the updated value appears while the same table, key, and language remain selected and no post-save key-not-found message is emitted

#### Scenario: Save a format value
- **WHEN** a user saves an edited Format cell
- **THEN** the updated value appears while the same table and key remain selected and no post-save key-not-found message is emitted

#### Scenario: Rename and save a key
- **WHEN** a user changes a key and saves its value
- **THEN** the renamed key remains selected after refresh and an exact-key search follows the new key

### Requirement: Review cells expand as an aligned grid
The system SHALL provide one Expand cells toggle in Working changes instead of a full-text action in every Review cell.

#### Scenario: Expand review cells
- **WHEN** a user enables Expand cells
- **THEN** every filtered Review cell shows its complete selectable text and all cells within each row match the height of that row's longest cell
- **AND** status chips retain their compact intrinsic height at the top of the cell
- **AND** metadata and action controls remain anchored to the bottom of their cell as they are in compact mode

#### Scenario: Return to compact review
- **WHEN** a user disables Expand cells
- **THEN** Review returns to its compact fixed-height virtualized grid for efficient scanning
- **AND** visible value text remains anchored to the top of its cell
