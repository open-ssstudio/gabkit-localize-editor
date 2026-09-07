## Why

The Tools disclosure currently behaves like a transient dropdown, so clicks elsewhere collapse navigation the user may want to keep visible. Lokate also lacks a direct way to reread the active table or workspace from disk without reopening the project.

## What Changes

- Make Tools a manually toggled, persistent Focus Rail disclosure that remains open across outside clicks and tool navigation, while retaining keyboard dismissal.
- Add one contextual refresh control beside the workspace identity: refresh the selected table in Translation or Formats, and refresh the workspace elsewhere.
- Force the desktop backend to rebuild its cached workspace session for explicit refreshes.
- Confirm before a refresh discards unsaved in-memory work, and preserve valid navigation and selection state after reload.
- Document the new shell behavior.
- Do not change workspace formats, localization syntax, table schemas, or role permissions.

## Capabilities

### New Capabilities

- `desktop-shell-refresh-controls`: Persistent Tools disclosure behavior and safe contextual table/workspace refresh from the application shell.

### Modified Capabilities

None.

## Impact

- Desktop Svelte shell, Focus Rail, shared icon component, and focused frontend utilities/tests.
- Tauri workspace-session command surface and backend session tests.
- Lokate usage documentation.
- Existing workspaces require no migration or configuration changes.
