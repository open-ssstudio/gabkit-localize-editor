## ADDED Requirements

### Requirement: Projects can declare linkable element types
The system SHALL allow a configured table alias to declare a project-defined link type, target ID source, and deterministic column order without hard-coding domain types such as item, keyword, or buff.

#### Scenario: Project declares custom link types
- **WHEN** `loc.json` marks table aliases as linkable types `buff` and `relic`
- **THEN** the system recognizes direct references through those aliases as typed `buff` and `relic` relationship targets

#### Scenario: Link target emits an entry ID
- **WHEN** a linkable alias uses `idSource: "id"` and a format row references a valid key in that table
- **THEN** the system emits the referenced entry's non-empty `Id` value as the target ID

#### Scenario: Existing project has no link metadata
- **WHEN** a workspace contains no `linkable` or `linkSource` metadata
- **THEN** the system loads and generates localization outputs with its existing behavior and does not generate link manifests

### Requirement: Projects can identify source elements from format rows
The system SHALL allow each link-producing format table to declare a source type and an ID pattern containing a named `id` capture.

#### Scenario: Multiple rows belong to one source element
- **WHEN** the configured pattern extracts ID `1002` from both `Item1002_name` and `Item1002_des`
- **THEN** the system groups both format rows under the single source element `item:1002`

#### Scenario: Mixed-purpose format table contains non-element rows
- **WHEN** a format row does not match the configured source ID pattern and contains no linkable reference
- **THEN** the system ignores that row for link-manifest generation

#### Scenario: Source pattern is invalid
- **WHEN** a source ID pattern is invalid or does not contain a named `id` capture
- **THEN** validation reports a blocking configuration error with the affected table

### Requirement: Link discovery scans all configured format tables
The system SHALL inspect every non-translator format table listed in `loc.json` that has complete link-source metadata, rather than scanning only the currently selected desktop table.

#### Scenario: Links exist in several format files
- **WHEN** configured item, spell, and keyword format tables each contain direct references to linkable aliases
- **THEN** one Generate action discovers relationships from all three tables

#### Scenario: Unconfigured file exists in the format directory
- **WHEN** a CSV exists under `format/` but is not listed in `loc.json`
- **THEN** the system does not scan it because it is not part of the configured workspace

### Requirement: Direct typed references create relationships
The system SHALL create a relationship only from a direct CSV-reference token whose referenced table alias is explicitly marked linkable.

#### Scenario: Source links to several element types
- **WHEN** source element `item:1001` directly references `item:1002` and `buff:201`
- **THEN** the discovered relationships for `item:1001` include target `item:1002` and target `buff:201`

#### Scenario: Ordinary localization reference is not linkable
- **WHEN** a format row references a translator or resource alias that is not marked linkable
- **THEN** the system does not add that reference to the link manifest

#### Scenario: Link exists only inside a shared template
- **WHEN** an owning format row references a non-linkable shared template and that template text contains a linkable reference
- **THEN** the system does not recursively attach the template's target to the owning element

#### Scenario: Same-type relationship targets another element
- **WHEN** `item:1001` directly references linkable target `item:1002`
- **THEN** the system retains the same-type relationship

#### Scenario: Exact self-reference is found
- **WHEN** `keyword:102` directly references `keyword:102`
- **THEN** the system omits the self-edge and reports a non-blocking warning

### Requirement: Relationship collection is complete and deduplicated
The system SHALL combine direct linkable references from all rows owned by the same source ID and SHALL emit each typed target at most once.

#### Scenario: Name and description repeat a target
- **WHEN** two rows owned by `item:1002` both reference `keyword:106`
- **THEN** the manifest contains `keyword:106` once for source ID `1002`

#### Scenario: Source element has no links
- **WHEN** a row matches the source ID pattern but none of its owned rows reference a linkable alias
- **THEN** the source ID remains present in the generated manifest with empty link cells

#### Scenario: Linkable reference has no owning source
- **WHEN** a format row contains a direct linkable reference but does not match the table's source ID pattern
- **THEN** validation reports an `unowned_link_reference` warning with the format table and row key

### Requirement: Generated link CSVs have a generic deterministic schema
The system SHALL write one wide CSV to each configured `keyword` output path with `id` as the first column and one column for every project-defined link type.

#### Scenario: Manifest contains multiple targets in one type
- **WHEN** source ID `1004-1` links to keyword IDs `207` and `208`
- **THEN** its `keyword` cell is serialized as `207;208`

#### Scenario: Workspace defines ordered link columns
- **WHEN** link types have different configured orders
- **THEN** every generated manifest uses ascending configured order and then type name for ties

#### Scenario: Generation is repeated without source changes
- **WHEN** Generate runs twice against unchanged configuration and format data
- **THEN** the produced link CSV bytes are identical

#### Scenario: CSV data requires escaping
- **WHEN** a source or target ID contains a character requiring CSV quoting
- **THEN** the generated manifest remains valid CSV and round-trips the original ID

### Requirement: Link configuration and targets are validated before writing
The system SHALL report blocking diagnostics for conflicting link definitions, unsafe or duplicate output paths, unresolved link targets, and empty configured target IDs.

#### Scenario: Referenced target does not exist
- **WHEN** a source row references key `201` through a linkable alias but that key cannot be resolved
- **THEN** validation reports a blocking error identifying the source table, source row, target alias, and target key

#### Scenario: Link output escapes the workspace
- **WHEN** a configured `keyword` path is absolute or resolves outside the workspace root
- **THEN** validation reports a blocking unsafe-output-path error and the system does not write that manifest

#### Scenario: Legacy keyword path lacks source metadata
- **WHEN** a format table has a `keyword` output path but no `linkSource` metadata
- **THEN** validation reports a non-blocking legacy-configuration warning and generation does not overwrite that file

### Requirement: Link manifests are generated with localization outputs
The existing Generate action SHALL generate every valid configured link manifest in the same operation as localization CSV outputs and SHALL classify each returned generated file by output kind.

#### Scenario: Normal generation succeeds
- **WHEN** workspace validation succeeds and the user activates Generate
- **THEN** localization CSVs and all configured link manifests are written atomically and returned in the generation result

#### Scenario: Existing manifest is replaced
- **WHEN** a valid link manifest already exists at its configured output path
- **THEN** the system snapshots the existing file before atomically replacing it

#### Scenario: User generates despite link errors
- **WHEN** the user explicitly generates despite validation errors and one manifest has a link-related error
- **THEN** localization outputs may be generated, the affected manifest is not overwritten, and the result includes a warning that it was skipped

### Requirement: Desktop generation feedback includes link outputs
The desktop application SHALL distinguish localization outputs from link-manifest outputs in Generate results and user feedback.

#### Scenario: Generate creates both output kinds
- **WHEN** generation returns localization files and link manifests
- **THEN** the desktop notification reports the count of each output kind

#### Scenario: A manifest is skipped
- **WHEN** core returns a warning that a link manifest was skipped
- **THEN** the desktop application exposes that warning to the user instead of reporting an unqualified success
