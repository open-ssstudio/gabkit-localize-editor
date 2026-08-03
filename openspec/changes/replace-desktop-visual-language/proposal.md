## Why

Lokate exposes a broad localization workflow through a dense two-row navigation shell and a permanently divided editor, making routine work harder to scan than it needs to be. A Focus Rail shell can preserve every existing capability while giving the active task, its state, and its context a clearer hierarchy across full-size and compact desktop windows.

## What Changes

- Replace the two-row application navigation with an adaptive, accessible Focus Rail.
- Consolidate workspace identity, history navigation, global command search, and workspace actions into one top bar.
- Recompose the Strings and Formats workspaces around a searchable index, dominant editor, and progressively disclosed context.
- Apply the same shell, action hierarchy, high-contrast text treatment, and compact-window behavior to Overview, Quality, Review, Tools, and Settings.
- Preserve every Tauri command, shortcut, role restriction, workspace format, theme choice, and canonical storage behavior.
- Non-goals: changing localization logic, AI request content, database storage, workspace schemas, or release formats.

## Capabilities

### New Capabilities

- `desktop-focus-rail`: Adaptive application navigation, progressive context disclosure, responsive work-canvas behavior, and contrast requirements for the Lokate desktop UI.

### Modified Capabilities

None.

## Impact

The change affects the Svelte application shell, shared icon vocabulary, editor composition, responsive styling, user-facing usage documentation, and frontend build verification. It does not change Rust APIs, Tauri commands, persisted workspace data, or require migration for existing workspaces.
