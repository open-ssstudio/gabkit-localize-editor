## Why

Lokate's translation and format workspaces expose closely related browsing controls with inconsistent hierarchy, while key creation and review make common localization tasks harder to scan and copy than necessary. This refinement aligns the shared tool structure and improves long-text review without changing canonical localization data or workflow behavior.

## What Changes

- Rename the developer-facing Strings destination to Translation and place it first inside the Tools group; keep the translator-facing label as Translate.
- Align Translation and Formats browsing controls so table/group selection, entry count, and search appear in the same reading order and responsive layout.
- Remove the internal input-ID field from create/edit composition and put the key field in its place.
- Tighten the rendered-preview label-to-surface spacing in the edit-value composer.
- Add a compact, selectable long-text treatment in Review with an explicit way to reveal the complete cell value.
- Preserve keyboard navigation, search focus behavior, existing edit/save commands, and workspace file compatibility.

## Capabilities

### New Capabilities

- `translation-tools-review-usability`: Defines navigation placement, shared Translation/Formats browsing hierarchy, composer field presentation, and readable/selectable Review values.

### Modified Capabilities

- None.

## Impact

- Frontend-only changes in `crates/lokate-desktop/src/App.svelte`, `crates/lokate-desktop/src/lib/components/FocusRail.svelte`, and `crates/lokate-desktop/src/style.css`.
- No Tauri command, Rust crate, persistence, CSV/JSON schema, dependency, or workspace migration changes.
- Existing workspaces remain fully compatible.
