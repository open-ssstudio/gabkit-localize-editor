## ADDED Requirements

### Requirement: Operate a workspace without the desktop application
Lokate SHALL provide a command-line binary that performs workspace operations without launching the desktop application. The binary MUST build from the Cargo workspace without the Tauri, Node, or MSYS2 toolchains.

#### Scenario: Build without the desktop toolchain
- **WHEN** `cargo build -p lokate-cli` runs on a machine that cannot build `lokate-desktop`
- **THEN** the binary builds successfully

#### Scenario: Operate a workspace with no application running
- **WHEN** a command targets a workspace path while no desktop application is running
- **THEN** the command loads that workspace from disk and completes

### Requirement: Share one orchestration implementation with the desktop application
Lokate SHALL implement workspace orchestration once, in a crate consumed by every frontend. The desktop application and the command-line binary MUST NOT hold separate implementations of the same operation.

#### Scenario: Equivalent results across frontends
- **WHEN** the same operation runs against the same workspace through the desktop application and through the command line
- **THEN** both produce the same workspace changes and the same reported result

### Requirement: Report validation through an exit code
The command line SHALL report validation outcomes through its process exit code. It MUST exit non-zero when the report contains errors and zero when it contains only warnings or nothing.

#### Scenario: Workspace with errors
- **WHEN** validation of a workspace reports at least one error
- **THEN** the command exits non-zero and describes the errors

#### Scenario: Workspace with warnings only
- **WHEN** validation reports warnings and no errors
- **THEN** the command exits zero and describes the warnings

### Requirement: Generate outputs and refuse unsafe generation
The command line SHALL generate configured outputs for a workspace. It MUST refuse to write when validation reports errors, unless generation is explicitly forced.

#### Scenario: Generate a valid workspace
- **WHEN** generation runs on a workspace whose validation reports no errors
- **THEN** Lokate writes the configured localization CSV files, character sets, link manifests, and compiled link data

#### Scenario: Generate a workspace with errors
- **WHEN** generation runs on a workspace whose validation reports errors and no force option is given
- **THEN** Lokate writes no output and reports the blocking errors

#### Scenario: Force generation
- **WHEN** generation runs with the force option on a workspace with validation errors
- **THEN** Lokate generates the outputs it can and reports the ignored errors

### Requirement: Verify generated outputs without writing them
The command line SHALL provide a check mode that regenerates every configured output in a temporary location, compares each result against the file currently in the workspace, and reports any difference. Check mode MUST NOT modify the workspace, and MUST fail when validation reports errors before comparing anything.

#### Scenario: Outputs are current
- **WHEN** check mode runs on a workspace whose committed outputs match what generation produces
- **THEN** the command exits zero and leaves every workspace file unchanged

#### Scenario: Outputs are stale
- **WHEN** a source table changed and its generated output was not regenerated
- **THEN** the command exits non-zero, lists each differing or missing output path, and leaves every workspace file unchanged

#### Scenario: Check on an invalid workspace
- **WHEN** check mode runs on a workspace whose validation reports errors
- **THEN** the command fails on the validation errors and performs no comparison

### Requirement: Distribute the binary with the desktop release
The existing release workflow SHALL build the command-line binary and include it in the artifact it already uploads, so that consumers obtain it without a Rust toolchain.

#### Scenario: Release artifact contents
- **WHEN** the release workflow completes successfully
- **THEN** the uploaded archive contains the command-line binary alongside the desktop executable and its runtime files

#### Scenario: Command-line build failure
- **WHEN** the command-line binary fails to build during the release workflow
- **THEN** the workflow fails and uploads no artifact

### Requirement: Emit machine-readable results
Every command SHALL support machine-readable output containing the same structured result the desktop frontend receives, so that automation does not parse human-facing text.

#### Scenario: Structured validation report
- **WHEN** a validation command runs with the machine-readable option
- **THEN** the command writes the diagnostic report as JSON on standard output and nothing else on that stream

#### Scenario: Human-facing default
- **WHEN** a command runs without the machine-readable option
- **THEN** the command writes a short human summary

### Requirement: Reveal canonical source paths instead of external-edit sessions
The command line SHALL report the canonical source path of a configured table, and SHALL NOT expose the desktop external-CSV-edit session. Each invocation MUST read the workspace from disk rather than reusing a cached session.

#### Scenario: Locate a table source
- **WHEN** a path command names a configured table
- **THEN** Lokate prints that table's configured source path and does not print its generated output path

#### Scenario: Edits made by another tool
- **WHEN** a table CSV is modified by another tool between two invocations
- **THEN** the second invocation observes the modified content

### Requirement: Exchange translator packages headlessly
The command line SHALL export a translator package, preview an import, import a package, and merge a directory of packages, applying the existing stale-source, target-conflict, and unknown-key checks.

#### Scenario: Preview a conflicting package
- **WHEN** an import preview finds stale sources, target conflicts, or unknown keys
- **THEN** the command reports them and exits non-zero without modifying the workspace

#### Scenario: Merge a directory of packages
- **WHEN** a merge command targets a directory of packages and some fail their preview checks
- **THEN** Lokate imports the passing packages, skips the failing ones, and reports both sets

### Requirement: Guard concurrent workspace mutation
Lokate SHALL take an advisory workspace lock before mutating a workspace and SHALL release it when the operation completes. A mutation MUST be refused with an actionable message while another frontend holds the lock, and stale locks MUST be reportable and clearable.

#### Scenario: Mutation while another frontend holds the lock
- **WHEN** a mutation starts on a workspace whose lock is held by another frontend
- **THEN** Lokate refuses the mutation and names the holder

#### Scenario: Read while the lock is held
- **WHEN** a read-only command runs on a locked workspace
- **THEN** the command completes normally

#### Scenario: Clear a stale lock
- **WHEN** a lock is older than the staleness threshold and the unlock command runs
- **THEN** Lokate removes the lock and reports what it removed

### Requirement: Restrict operations that require a desktop session
The command line MUST NOT expose the file-explorer opener, the browser-based ChatGPT sign-in, or the external-CSV-edit session. AI-assisted commands SHALL authenticate from the environment and fail with an actionable message when no credential is available.

#### Scenario: AI command without a credential
- **WHEN** an AI-assisted command runs and no API credential is present in the environment
- **THEN** the command fails with a message naming the missing credential and makes no request

#### Scenario: Desktop-only operation
- **WHEN** a user looks for the explorer opener or browser sign-in on the command line
- **THEN** no such command exists and the documentation states that it is desktop-only
