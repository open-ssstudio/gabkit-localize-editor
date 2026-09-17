## MODIFIED Requirements

### Requirement: Generate exposes an optimized aggregate C# API
The system SHALL preserve integer source lookup in the generated aggregate C#
API. For each project target type, the system SHALL expose integer target IDs
when the type has at least one emitted target and every emitted target ID can be
represented by a signed 32-bit integer; otherwise it SHALL preserve target IDs
as strings.

#### Scenario: Numeric target type generates integers
- **WHEN** every emitted `keyword` target ID parses as a signed 32-bit integer
- **THEN** `LokateLinks.GetKeywordTargets` returns `ReadOnlySpan<int>` backed by an `int[]`

#### Scenario: Mixed target type remains strings
- **WHEN** one emitted `spell` target ID is numeric and another is nonnumeric
- **THEN** `LokateLinks.GetSpellTargets` returns `ReadOnlySpan<string>` and preserves both original IDs

#### Scenario: Out-of-range target type remains strings
- **WHEN** a target ID cannot be represented by a signed 32-bit integer
- **THEN** that target type uses string storage and preserves the original ID

#### Scenario: Target type has no values
- **WHEN** a project link type is present but no valid source emits a target of that type
- **THEN** its generated accessor retains `ReadOnlySpan<string>` because no numeric value type can be inferred

#### Scenario: Simplified nonnumeric identities generate strings
- **WHEN** `perk_1002_des` directly references target key `keyword_400_name`
- **THEN** `LokateLinks.GetKeywordTargets(LinkType.Perk, 1002)` returns a string span containing `keyword_400_name`
