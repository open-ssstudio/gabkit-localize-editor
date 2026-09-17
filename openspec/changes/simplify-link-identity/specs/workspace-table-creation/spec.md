## MODIFIED Requirements

### Requirement: Compatible `loc.json` registration
The system SHALL append created table configuration while preserving existing
entries and SHALL emit normalized link settings with only their project-defined
type.

#### Scenario: Type-only link target
- **WHEN** a developer creates a translator table with normalized link targets enabled
- **THEN** its `linkable` object contains only `type`

#### Scenario: Type-only link source
- **WHEN** a developer creates a format table with normalized link sources enabled
- **THEN** its `linkSource` object contains only `type`

#### Scenario: Invalid link type
- **WHEN** a configured target or source type is empty or invalid
- **THEN** creation fails before canonical files change
