## ADDED Requirements

### Requirement: English is the default language for an activated table
Lokate SHALL select an identifiable English language when a translator table becomes active and that language is available in the table.

#### Scenario: User opens another translator table
- **WHEN** the user activates a translator table containing an English language
- **THEN** Lokate selects that English language for the table

#### Scenario: Previous table used another language
- **WHEN** the user selected a non-English language in one table and then activates another table
- **THEN** Lokate selects English in the newly activated table instead of carrying over the previous table's language

### Requirement: Language defaults have safe fallbacks
Lokate SHALL choose the configured source language when no English language can be identified, and SHALL choose the first table language when neither English nor the source language is available.

#### Scenario: Source language is not English
- **WHEN** a table contains both English and a different configured source language
- **THEN** Lokate selects English

#### Scenario: English is absent but source language is present
- **WHEN** a table does not contain English but contains the workspace source language
- **THEN** Lokate selects the workspace source language

#### Scenario: English is unavailable
- **WHEN** a table contains neither an identifiable English language nor the workspace source language
- **THEN** Lokate selects the table's first available language

### Requirement: Explicit and active selections are preserved when appropriate
Lokate SHALL honor an explicitly requested navigation language and SHALL preserve a valid active language during a workspace refresh.

#### Scenario: Navigation requests a language
- **WHEN** navigation opens a table with a language that the table contains
- **THEN** Lokate selects the requested language instead of the default

#### Scenario: Workspace refresh retains the current table
- **WHEN** workspace metadata refreshes while the active table still contains the selected language
- **THEN** Lokate preserves the selected language
