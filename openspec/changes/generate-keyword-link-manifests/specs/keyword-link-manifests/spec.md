## ADDED Requirements

### Requirement: Projects can declare linkable element types
The system SHALL allow a configured table alias to declare a project-defined link type and target ID source without hard-coding domain types such as item, keyword, or buff.

#### Scenario: Project declares custom link types
- **WHEN** `loc.json` marks table aliases as linkable types `buff` and `relic`
- **THEN** the system recognizes direct references through those aliases as typed `buff` and `relic` relationship targets

#### Scenario: Link target emits an entry ID
- **WHEN** a linkable alias uses `idSource: "id"` and a format row references a valid key in that table
- **THEN** the system emits the referenced entry's non-empty `Id` value as the target ID

#### Scenario: Existing project uses legacy link markers
- **WHEN** a workspace has `keyword` paths on format tables and `stylize: true` target aliases but no explicit `linkable` or `linkSource` metadata
- **THEN** the system infers link sources, target types, and source IDs and generates normalized link manifests without overwriting the legacy keyword CSVs

#### Scenario: Existing project has no link markers
- **WHEN** a workspace contains neither explicit link metadata nor legacy `keyword`/`stylize` markers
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

### Requirement: Generated link companions have a normalized deterministic schema
The system SHALL write a normalized `.json` companion for each configured link-source table that has a localization output.

#### Scenario: Manifest contains multiple target types
- **WHEN** source `item:1001` links to `item:1002` and `buff:201`
- **THEN** its entry contains a source object and two target objects with those types and IDs

#### Scenario: Source has no target
- **WHEN** a matching source element has no direct linkable reference
- **THEN** its normalized entry contains an empty `targets` array

#### Scenario: Generation is repeated without source changes
- **WHEN** Generate runs twice against unchanged configuration and format data
- **THEN** the produced `.json` bytes are identical

#### Scenario: Link companion path is derived
- **WHEN** a link-source table generates `final/ItemLocalize.csv`
- **THEN** the system writes its normalized manifest to `final/ItemLocalize.link.json`, preserving the localization output's base name and identifying it as a link manifest

### Requirement: Link configuration and targets are validated before writing
The system SHALL report blocking diagnostics for conflicting link definitions, colliding derived output paths, unresolved link targets, and empty configured target IDs.

#### Scenario: Referenced target does not exist
- **WHEN** a source row references key `201` through a linkable alias but that key cannot be resolved
- **THEN** validation reports a blocking error identifying the source table, source row, target alias, and target key

#### Scenario: Derived link output collides
- **WHEN** two configured outputs derive the same `.json` path or the path collides with a configured workspace file
- **THEN** validation reports a blocking output-collision error and the system does not write that manifest

#### Scenario: Link source lacks localization output
- **WHEN** a format table has `linkSource` metadata but no localization output
- **THEN** validation reports a non-blocking warning and does not generate a `.json` file

### Requirement: Link manifests are generated with localization outputs
The existing Generate action SHALL generate every valid configured link manifest in the same operation as localization CSV outputs and SHALL classify each returned generated file by output kind.

#### Scenario: Normal generation succeeds
- **WHEN** workspace validation succeeds and the user activates Generate
- **THEN** localization CSVs and all configured `.json` manifests are written atomically and returned in the generation result

#### Scenario: Existing manifest is replaced
- **WHEN** a valid link manifest already exists at its configured output path
- **THEN** the system snapshots the existing file before atomically replacing it

#### Scenario: Legacy keyword CSV exists
- **WHEN** a table has an existing `keyword` CSV path and also generates a normalized `.json` companion
- **THEN** generation leaves the legacy keyword CSV unchanged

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

### Requirement: Generate exposes an optimized aggregate C# API
The system SHALL aggregate all valid link manifests into
`final/LokateLinks.g.cs` without requiring runtime JSON parsing, dictionaries,
LINQ, or public source-entry lookup. Internal `LinkEntry` values SHALL retain
zero-copy ranges into separate target arrays for each project link type.

#### Scenario: Consumer gets keyword targets directly
- **WHEN** source `item:1001` has links
- **THEN** generated C# allows `LokateLinks.GetKeywordTargets(LinkType.Item, 1001)` and returns a `ReadOnlySpan<string>` containing target IDs such as `106`

#### Scenario: Consumer gets another target type
- **WHEN** source `item:1001` links to item `1002`
- **THEN** generated C# exposes `LokateLinks.GetItemTargets(LinkType.Item, 1001)` without requiring the consumer to retrieve or pass a `LinkEntry`

#### Scenario: Target range is returned
- **WHEN** a source owns a range in the keyword target array
- **THEN** generated C# slices the array through `AsSpan()[Range]` without copying or allocating

#### Scenario: Source ID is not a C# integer
- **WHEN** a normalized source ID cannot be represented by a signed 32-bit integer
- **THEN** validation reports a non-blocking `link_csharp_source_skipped` warning, omits that source and its targets, and continues generating all valid C# sources

#### Scenario: Target uses a nonnumeric project key
- **WHEN** a target is `spell:vaccum_name`
- **THEN** `GetSpellTargets` preserves and safely escapes target ID `vaccum_name`

#### Scenario: C# aggregate generation succeeds
- **WHEN** all link manifests and C# source IDs are valid
- **THEN** Generate atomically writes and returns `final/LokateLinks.g.cs` with generated-file kind `link_csharp`

#### Scenario: Desktop reports the aggregate
- **WHEN** Generate writes localization files, JSON manifests, and the C# aggregate
- **THEN** desktop feedback reports all three output counts separately
