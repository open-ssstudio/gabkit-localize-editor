## ADDED Requirements

### Requirement: Dynamic translator opt-in
The system SHALL treat a translator table as a dynamic localization source only when its workspace metadata sets `isdynamic` to `true`.

#### Scenario: Ordinary workspace remains unchanged
- **WHEN** no translator metadata sets `isdynamic` to `true`
- **THEN** generation produces no new dynamic schema artifact

#### Scenario: Non-translator attempts to opt in
- **WHEN** metadata sets `isdynamic` to `true` without `istranslator` set to `true`
- **THEN** validation reports a blocking configuration error

### Requirement: Deterministic aggregate schema
The system SHALL generate exactly one JSON-formatted `.additionalfile` for all valid opted-in tables, ordered by stable table and entry identifiers.

#### Scenario: No analyzer name is configured
- **WHEN** dynamic tables do not configure `dynamicAnalyzer`
- **THEN** generation writes `final/LokateDynamic.additionalfile` and does not write `LokateDynamic.schema.json`

#### Scenario: Entry contains dynamic placeholders
- **WHEN** an opted-in source entry is `Deal {10.0} damage in {3} times.`
- **THEN** the schema entry contains its key, the value `Deal {0} damage in {1} times.`, and two ordered parameters

#### Scenario: Entry contains no placeholders
- **WHEN** an opted-in source entry contains no brace placeholders
- **THEN** the entry is omitted from the dynamic schema

#### Scenario: Placeholder is repeated
- **WHEN** the same source placeholder token occurs more than once in a value
- **THEN** every occurrence uses the same positional index and the schema contains one parameter for that distinct token

### Requirement: Parameter type inference
The system SHALL infer dynamic parameter types from trimmed source placeholder sample literals using the schema version 1 type rules.

#### Scenario: Supported samples are inferred
- **WHEN** samples are signed 32-bit whole numbers, finite decimal or exponent numbers, or case-insensitive boolean literals
- **THEN** their `dataType` values are respectively `int`, `float`, or `bool`

#### Scenario: Unsupported sample remains visible
- **WHEN** a sample does not match a supported version 1 type
- **THEN** its `dataType` is `unknown`, its original `sourceToken` is retained, and validation reports a non-blocking warning

### Requirement: Dynamic schema validation safety
The system MUST NOT publish a schema that is invalidated by errors in an opted-in dynamic table.

#### Scenario: Translation placeholders mismatch
- **WHEN** a target-language value is missing a source placeholder or has malformed brace syntax
- **THEN** validation reports an error and generation withholds the affected aggregate schema even when forced generation is requested

#### Scenario: Source value is missing
- **WHEN** an opted-in entry lacks a source-language value needed for analysis
- **THEN** validation reports an error and generation withholds the aggregate schema

### Requirement: Unity Roslyn additional-file publication
The system SHALL use Unity's analyzer-specific additional-file naming convention when `dynamicAnalyzer` is configured.

#### Scenario: Analyzer name is configured
- **WHEN** all configured dynamic analyzer names agree and are valid filename suffixes
- **THEN** generation writes only `final/LokateDynamic.[AnalyzerName].additionalfile` and removes the generic and legacy schema artifacts

#### Scenario: Analyzer names conflict
- **WHEN** opted-in metadata specifies more than one analyzer name
- **THEN** validation reports a blocking configuration error

### Requirement: Dynamic artifact lifecycle
The system SHALL avoid stale generated dynamic metadata when dynamic localization is disabled.

#### Scenario: Last dynamic opt-in is removed
- **WHEN** a workspace previously generated dynamic artifacts and then contains no `isdynamic: true` metadata
- **THEN** the next generation clears the legacy schema plus generic and analyzer-specific additional-file artifacts
