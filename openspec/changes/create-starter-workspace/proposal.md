## Why

Lokate currently requires first-time users to assemble several JSON files and CSV tables before the application can demonstrate its core localization workflow. A safe in-app starter workspace gives users an immediately loadable example without weakening the repository-owned file model.

## What Changes

- Add a no-workspace action that creates a new child workspace under a user-selected parent folder.
- Generate a small English/Vietnamese Pocket Garden workspace with two translator CSVs, one JSON reference, one flat style definition, configured outputs, and one intentional translation gap.
- Open the created workspace immediately and focus the practice translation so users can edit, validate, and generate through the normal product workflow.
- Reject invalid names and existing destinations without overwriting or partially creating workspaces.
- Document in-app creation while retaining manual workspace setup for advanced users.

## Capabilities

### New Capabilities

- `starter-workspace-creation`: Defines safe starter creation, generated workspace contents, immediate activation, and chooser interaction behavior.

### Modified Capabilities

None.

## Impact

- Adds pure template creation and validation behavior to `lokate-core`.
- Adds one Tauri command and result contract in `lokate-desktop`.
- Updates the no-workspace Home UI, modal styling, and workspace activation flow.
- Updates the usage and system guides and introduces a bundled small starter template.
- Existing workspaces and saved preferences remain compatible; no database or workspace migration is required.
