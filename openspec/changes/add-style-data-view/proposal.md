## Why

Rich-text styles are workspace data, but Lokate currently hides their editor inside Settings while JSON references and sprites have first-class workspace tools. Giving styles a dedicated data view makes them easier to discover, search, inspect, and edit in the same workflow as other canonical project assets.

## What Changes

- Add a **Style data** destination to the Focus Rail's Tools group and command palette navigation.
- Present styles in a searchable index beside a focused definition editor, following the JSON data view's browse-and-edit structure.
- Expose every supported style field, a live text preview, saved/unsaved status, creation, deletion, and the existing save/undo behavior.
- Route inline style references and style command results to the new view.
- Remove the duplicate Styles section from Settings.
- Preserve the existing flat `style.json` format and Tauri command contract; no workspace migration is required.

## Capabilities

### New Capabilities

- `style-data-view`: Defines navigation, browsing, editing, keyboard behavior, responsive layout, and persistence for the dedicated style workspace tool.

### Modified Capabilities

None.

## Impact

- `crates/lokate-desktop/src/App.svelte` navigation, state, commands, keyboard shortcuts, and view markup.
- `crates/lokate-desktop/src/lib/components/FocusRail.svelte` and `Icon.svelte`.
- `crates/lokate-desktop/src/style.css` responsive workspace-tool styling.
- Desktop usage documentation; no Rust API, dependency, or canonical data-format changes.
