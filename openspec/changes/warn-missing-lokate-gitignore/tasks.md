## 1. Git-ignore Policy

- [x] 1.1 Add the Git-compatible ignore dependency and a public, fail-open `.lokate/.gitignore` inspector.
- [x] 1.2 Cover missing, canonical, equivalent, partial, broad-ignore, malformed, and non-mutating cases with focused core tests.
- [x] 1.3 Seed new starter workspaces with the canonical file and verify they pass inspection.

## 2. Desktop Warning Flow

- [x] 2.1 Add the optional structured warning to the workspace-open result with stable serialized reason values.
- [x] 2.2 Show and replace the notice only during explicit workspace activation, leaving internal refresh behavior unchanged.
- [x] 2.3 Extend the notification stack with the persistent accessible warning, explicit OK action, and responsive code/path layout.
- [x] 2.4 Create a missing file from OK with create-new safety, loading feedback, and recoverable errors while preserving existing files.

## 3. Documentation And Verification

- [x] 3.1 Document the `.lokate/.gitignore` policy and canonical snippet in the usage and system guides.
- [x] 3.2 Run focused Rust tests, desktop checks, and the frontend build.
- [x] 3.3 Perform one bounded desktop/compact visual and keyboard review and apply at most one correction pass.
- [x] 3.4 Run strict OpenSpec validation and `git diff --check`, then write the implementation handoff.
