## ADDED Requirements

### Requirement: Scoped Git-ignore inspection
Lokate SHALL inspect only `.lokate/.gitignore` when evaluating workspace-local Git hygiene and SHALL use Git-compatible pattern and negation semantics.

#### Scenario: Equivalent patterns are present
- **WHEN** the file protects every required local target and leaves every tracked metadata target visible through equivalent wildcard or negation rules
- **THEN** the inspector reports no warning

#### Scenario: Other ignore sources provide coverage
- **WHEN** a root, repository-global, or user-global ignore source protects the targets but `.lokate/.gitignore` does not
- **THEN** the inspector still reports the local file as missing or incomplete

### Requirement: Tracked and local metadata policy
Lokate SHALL require caches, snapshots, imports, exports, databases, database sidecars, and AI credential files to be ignored while history, releases, and non-secret AI project metadata remain trackable.

#### Scenario: Required local protection is missing
- **WHEN** one or more machine-local targets are not ignored
- **THEN** the warning identifies the unresolved protections and provides the canonical corrective content

#### Scenario: Tracked metadata is broadly ignored
- **WHEN** history, releases, or non-secret AI project metadata is ignored
- **THEN** the warning identifies the incorrectly ignored tracked paths and provides corrective negations

### Requirement: Non-blocking inspection failure
Git-ignore inspection SHALL NOT prevent an otherwise valid workspace from opening.

#### Scenario: File is absent
- **WHEN** `.lokate/.gitignore` does not exist
- **THEN** the workspace opens with a `missing_file` warning and the inspector does not create the file

#### Scenario: File cannot be parsed or read
- **WHEN** the file contains an invalid pattern or cannot be read
- **THEN** the workspace opens with an `invalid_or_unreadable` warning

### Requirement: Persistent activation notice
The desktop SHALL show one persistent, non-modal warning after explicit activation when the open result contains Git-ignore guidance.

#### Scenario: User acknowledges the warning
- **WHEN** the user activates OK for an incomplete or unreadable existing file
- **THEN** the notice closes without changing the workspace or `.gitignore`

#### Scenario: User confirms a missing file
- **WHEN** the user activates OK for a `missing_file` warning
- **THEN** Lokate creates `.lokate/.gitignore` with the canonical content, reports success, and closes the notice

#### Scenario: Missing-file creation fails
- **WHEN** the file cannot be created because of permissions, an I/O failure, or a concurrent existing file
- **THEN** Lokate preserves existing content, keeps the notice available, and reports an actionable error

#### Scenario: Workspace is refreshed internally
- **WHEN** undo, redo, or external CSV completion reloads the active workspace
- **THEN** the dismissed notice is not recreated

#### Scenario: Workspace is opened again
- **WHEN** the user explicitly opens a still-noncompliant workspace again
- **THEN** a fresh notice is shown

#### Scenario: Compliant workspace opens
- **WHEN** the explicit open result contains no warning
- **THEN** no Git-ignore notice is shown and any notice from the previous workspace is cleared

### Requirement: Compliant starter workspace
Lokate SHALL include the canonical `.lokate/.gitignore` when creating a new starter workspace.

#### Scenario: Starter workspace is created
- **WHEN** Lokate atomically publishes a new starter workspace
- **THEN** its `.lokate/.gitignore` contains the canonical policy and passes the same inspector used during workspace opening
