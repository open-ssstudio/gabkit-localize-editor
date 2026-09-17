## MODIFIED Requirements

### Requirement: Projects can declare linkable element types
The system SHALL allow configured table aliases to declare a project-defined
link type and SHALL identify every resolved target by its referenced CSV row
key.

#### Scenario: Target key is emitted
- **WHEN** a linkable alias references a row whose key is `keyword_400_name` and whose `Id` cell is `400`
- **THEN** the normalized target ID is `keyword_400_name`

#### Scenario: Legacy identity property is present
- **WHEN** linkable metadata still contains `idSource: "id"`
- **THEN** the workspace loads, the property is ignored, and the target row key is emitted

### Requirement: Projects can declare link sources
The system SHALL allow a configured format table to declare a project-defined
source type and SHALL derive each source ID from the first contiguous ASCII
digit sequence in its format-row key.

#### Scenario: Name, description, and variant rows share a source
- **WHEN** a source table contains `perk_1002_name`, `perk_1002_des`, and `perk_1002_des_1`
- **THEN** all three rows contribute to source `perk:1002`

#### Scenario: First numeric sequence wins
- **WHEN** the source row key is `Item1001-1_des`
- **THEN** its source ID is `1001`

#### Scenario: Linkable reference has no numeric owner
- **WHEN** a source row has no ASCII digit sequence and directly references a linkable alias
- **THEN** the system reports `unowned_link_reference` and skips the row without blocking other valid sources

#### Scenario: Unowned ordinary row
- **WHEN** a source row has no ASCII digit sequence and no direct linkable reference
- **THEN** the row is ignored without a diagnostic

#### Scenario: Legacy pattern property is present
- **WHEN** link-source metadata still contains `idPattern`
- **THEN** the workspace loads, the property is ignored, and first-number extraction determines the source ID

### Requirement: Generate exposes an optimized aggregate C# API
The system SHALL preserve integer source lookup and string target IDs in the
generated aggregate C# API.

#### Scenario: Simplified identities generate C#
- **WHEN** `perk_1002_des` directly references target key `keyword_400_name`
- **THEN** `LokateLinks.GetKeywordTargets(LinkType.Perk, 1002)` returns a span containing `keyword_400_name`
