## MODIFIED Requirements

### Requirement: Generate exposes an optimized aggregate C# API

The system SHALL preserve integer source lookup in the generated aggregate C#
API. For each project target type, the system SHALL expose integer target IDs
when no target IDs are emitted or when every emitted target ID can be
represented by a signed 32-bit integer; otherwise it SHALL preserve target IDs
as strings.

#### Scenario: Target type has no values

- **WHEN** a project link type is present but no valid source emits a target of
  that type
- **THEN** `LokateLinks.g.cs` generates an `int[]` for that target type
- **AND** its accessor returns `ReadOnlySpan<int>`
- **AND** an empty lookup returns `ReadOnlySpan<int>.Empty`

#### Scenario: Numeric target type generates integers

- **WHEN** every emitted target ID for a project link type parses as a signed
  32-bit integer
- **THEN** that target type uses `int[]` storage and a `ReadOnlySpan<int>`
  accessor

#### Scenario: Non-integer target type remains strings

- **WHEN** any emitted target ID for a project link type is mixed, nonnumeric,
  or outside the signed 32-bit integer range
- **THEN** that complete target type uses string storage and a
  `ReadOnlySpan<string>` accessor
- **AND** every original target ID is preserved

#### Scenario: Normalized JSON remains unchanged

- **WHEN** link outputs are generated for empty, numeric, or string target types
- **THEN** normalized `.link.json` source and target IDs remain strings
