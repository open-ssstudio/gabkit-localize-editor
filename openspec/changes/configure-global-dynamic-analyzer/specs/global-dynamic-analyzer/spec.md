## ADDED Requirements

### Requirement: Workspace-wide analyzer configuration

The system SHALL resolve one analyzer assembly name for the workspace from global `loc.json` configuration and default it to `Game.LocalizationGenerator`.

#### Scenario: Canonical object configures an analyzer
- **WHEN** `loc.json` contains `dynamicAnalyzer` and a `tables` array
- **THEN** every marked key uses that one analyzer name

#### Scenario: Global setting is omitted
- **WHEN** canonical `loc.json` omits `dynamicAnalyzer`
- **THEN** the workspace resolves it as `Game.LocalizationGenerator`

#### Scenario: Legacy array loads
- **WHEN** `loc.json` is a legacy array of table entries
- **THEN** it loads without rewriting and uses `Game.LocalizationGenerator`

#### Scenario: Per-table legacy fields remain
- **WHEN** table entries contain conflicting legacy `dynamicAnalyzer` fields
- **THEN** those fields are ignored silently and the global value is authoritative

#### Scenario: Explicit setting is invalid
- **WHEN** the global value is blank or contains an unsafe filename character or path separator
- **THEN** validation reports a blocking `dynamic_analyzer_invalid` diagnostic

### Requirement: Analyzer-specific aggregate publication

The system SHALL publish the single dynamic aggregate as `final/LokateDynamic.[AnalyzerName].additionalfile` while preserving payload schema version 1.

#### Scenario: Default analyzer generates
- **WHEN** at least one key is marked and the default analyzer is in use
- **THEN** generation writes only `final/LokateDynamic.Game.LocalizationGenerator.additionalfile`

#### Scenario: Custom analyzer generates
- **WHEN** the global analyzer is `Studio.Project.Generator`
- **THEN** generation writes only `final/LokateDynamic.Studio.Project.Generator.additionalfile`

#### Scenario: Generic artifact is stale
- **WHEN** `final/LokateDynamic.additionalfile` exists before generation
- **THEN** generation removes it and retains only the selected analyzer-specific artifact

### Requirement: Compatible loc.json mutation and dependency discovery

The system SHALL support canonical object and legacy array forms wherever table metadata is read or appended.

#### Scenario: Table is created in canonical config
- **WHEN** a table is added to object-form `loc.json`
- **THEN** it is appended to `tables` without changing global or unknown properties

#### Scenario: Table is created in legacy config
- **WHEN** a table is added to array-form `loc.json`
- **THEN** the array form is preserved

#### Scenario: Desktop scans canonical config
- **WHEN** workspace dependencies are collected from object-form `loc.json`
- **THEN** every configured table path is included
