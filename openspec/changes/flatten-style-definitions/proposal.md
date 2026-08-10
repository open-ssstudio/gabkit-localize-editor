## Why

Lokate currently models `style.json` as themes containing styles even though projects use only one style collection. This forces a meaningless default-theme wrapper into workspace data, generation, and the desktop editor.

## What Changes

- Flatten `style.json` so its top-level keys are style names and its values are style definitions.
- Remove style-theme selection, labels, identifiers, and lookup parameters from the desktop editor.
- Resolve generation and previews directly from the workspace style collection.
- Accept a legacy file containing one theme wrapper when loading, then write the flat format the next time styles are saved.
- Update bundled examples and user documentation to use the flat format.
- **BREAKING**: Files containing multiple style-theme wrappers are no longer a supported canonical format.

## Capabilities

### New Capabilities

- `style-definitions`: Defines the single-collection `style.json` format, legacy single-wrapper loading, style editing, and generation behavior.

### Modified Capabilities

None.

## Impact

- `lokate-core` workspace loading and rich-text generation.
- The Tauri workspace payload and `save_styles` command.
- The Svelte style editor, style references, previews, and command palette items.
- Example workspaces and the desktop usage guide.
