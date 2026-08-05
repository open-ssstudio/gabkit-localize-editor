## Why

Bulk localization work is sometimes faster in a dedicated CSV editor, but Lokate currently only reveals a source file in the file explorer and can silently refresh its session while that file is being changed. Users need an explicit external-edit handoff that keeps Lokate read-only and stable until they deliberately reload the canonical CSV.

## What Changes

- Add an `Open CSV` action for the active Translation or Formats source table.
- Start an exclusive external-edit session that freezes Lokate's loaded workspace and blocks workspace mutations until the user confirms the CSV is closed.
- Reopen or explicitly reload the external CSV from a persistent top-bar status control.
- Preserve the active view and selection after a successful reload, while retaining the lock and recoverable UI if parsing fails.
- Record resulting differences through the existing direct-CSV-edit review workflow without creating Lokate undo entries or snapshots.
- Keep generated output CSV files, automatic focus-based refresh, live file watching, and configurable editor executables out of scope.

## Capabilities

### New Capabilities

- `external-csv-editing`: Defines launching a canonical table CSV, the frozen read-only session, explicit completion and reload, failure recovery, and refreshed UI behavior.

### Modified Capabilities

- None.

## Impact

- Adds Tauri commands and process-scoped session state in `lokate-desktop`.
- Updates the shared Svelte Translation/Formats workbench, global mutation affordances, and top-bar status UI.
- Reuses the existing OS opener plugin and workspace reload/change-review behavior; no new dependency is required.
- Existing workspaces and CSV schemas remain compatible with no migration.
