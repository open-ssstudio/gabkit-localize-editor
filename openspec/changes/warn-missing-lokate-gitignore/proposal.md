## Why

Lokate creates machine-local databases, caches, package exchange files, snapshots, and AI credentials under `.lokate/`. Workspaces without a suitable `.lokate/.gitignore` can accidentally commit that state, while overly broad rules can hide project-owned history, releases, and AI context that are intended to remain reviewable in Git.

## What Changes

- Inspect `.lokate/.gitignore` whenever a workspace is explicitly opened.
- Create the canonical `.lokate/.gitignore` as part of every new starter workspace.
- Warn without blocking the workspace when required local state is not ignored, tracked metadata is accidentally ignored, or the file cannot be verified.
- Show a persistent notification with a canonical corrective snippet; OK safely creates a missing file and dismisses guidance for existing files.
- Document the expected split between tracked Lokate metadata and machine-local state.

## Capabilities

### New Capabilities

- `lokate-gitignore-guidance`: Defines local Git-ignore inspection, compatibility policy, and the desktop warning behavior.

### Modified Capabilities

None.

## Impact

- Adds read-only Git-ignore policy inspection to `lokate-core`.
- Extends the desktop workspace-open result with an optional warning.
- Extends the notification stack with one persistent, action-bearing notice.
- Adds a Tauri command that creates the canonical file only when it does not already exist.
- Adds one Rust dependency for Git-compatible ignore-pattern evaluation.
- Existing workspaces remain loadable. Lokate modifies one only after the user confirms creation of a missing file, and never overwrites existing Git-ignore content.
