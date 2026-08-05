## Why

Output generation is hidden inside the Workspace menu even though it is a frequent developer action, while the Edit Value composer loads reference completion data without offering JSON-path suggestions. Making generation direct and JSON references completable reduces friction in two common localization tasks.

## What Changes

- Add a standalone green `Generate` action to the top bar for developer workspaces.
- Remove the normal generation action from the Workspace menu while retaining the explicit generate-despite-errors fallback there.
- Show JSON-path completions in the Edit Value composer and its Args group as the user types a JSON reference.
- Support keyboard and pointer selection of JSON completions without changing the existing save or reference syntax.
- Preserve generated-output behavior, validation safeguards, workspace files, and all other workspace actions.

## Capabilities

### New Capabilities

- `desktop-generation-json-completion`: Covers direct output generation and JSON-reference completion in the desktop value editor.

### Modified Capabilities

None.

## Impact

- Frontend implementation in `crates/lokate-desktop/src/App.svelte` and `crates/lokate-desktop/src/style.css`.
- No Rust, Tauri command, dependency, workspace schema, or generated-output changes.
- Existing workspaces require no migration and retain the same generated files and localization syntax.
