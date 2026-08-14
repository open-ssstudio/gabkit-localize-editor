## Why

Adding a localization table currently requires users to create a correctly shaped CSV and then edit `loc.json` by hand. A safe in-app creation flow removes that repetitive setup while preserving repository-owned CSV and JSON files as the canonical workspace data.

## What Changes

- Add a developer-only New table action to the Editor and Formats table browser.
- Create a translator or format CSV with the canonical header and append its configuration to `loc.json` without overwriting existing files.
- Expose common table settings first and keep style and normalized link metadata behind advanced disclosure; legacy metadata remains configuration-only.
- Refresh and navigate to the created table, then open the existing first-row composer.
- Document the new workflow while retaining manual configuration for advanced edits.

## Capabilities

### New Capabilities

- `workspace-table-creation`: Defines safe canonical file creation, configuration validation, and immediate desktop activation.

### Modified Capabilities

None.

## Impact

- Adds pure table-creation behavior and tests to `lokate-core`.
- Adds one Tauri command and response contract to `lokate-desktop`.
- Extends the existing Svelte table browser and modal system.
- Updates the usage guide; existing workspaces require no migration.
