## ADDED Requirements

### Requirement: Persist the undo history across process exit
Lokate SHALL store the undo and redo stacks of a workspace on disk under the workspace's machine-local Lokate folder, so that history survives closing the application or ending a command-line invocation.

#### Scenario: History after restarting the application
- **WHEN** a user edits a row, closes the application, and reopens the same workspace
- **THEN** the edit is still listed in the undo history and can be undone

#### Scenario: History across command-line invocations
- **WHEN** one invocation mutates a workspace and a later invocation requests undo
- **THEN** the later invocation undoes the earlier mutation

### Requirement: Share one history across frontends
The undo history of a workspace SHALL be shared by every Lokate frontend, and each transaction SHALL record which frontend produced it.

#### Scenario: Undo a command-line change in the application
- **WHEN** a command-line mutation is followed by an undo in the desktop application
- **THEN** the application undoes that mutation and identifies it as originating from the command line

#### Scenario: Inspect history origins
- **WHEN** a user lists the undo history
- **THEN** each entry shows its description and the frontend that produced it

### Requirement: Keep the history machine-local and disposable
The persisted history MUST live in an already-ignored machine-local location, MUST NOT be required for workspace correctness, and MUST NOT introduce a new required repository ignore pattern.

#### Scenario: History is not tracked
- **WHEN** a workspace is initialized or regenerated
- **THEN** the persisted history is covered by existing ignore patterns and the missing-pattern warning does not appear

#### Scenario: Missing or malformed history
- **WHEN** the persisted history is absent, empty, or unreadable
- **THEN** Lokate starts from an empty history, reports nothing to undo, and does not fail the operation

### Requirement: Bound the persisted history
Lokate SHALL bound the persisted stack to the existing in-memory limit and MUST discard the oldest transactions first when that limit is exceeded.

#### Scenario: History exceeds the limit
- **WHEN** more transactions are recorded than the configured limit
- **THEN** the oldest transactions are dropped and the newest remain undoable
