## Why

Lokate discovers sprite names and previews only from TexturePacker `.tpsheet`
files, so Unity projects that keep their sliced atlas data in `.png.meta`
sidecars appear to have no usable sprites. Lokate should understand the Unity
metadata already present in the workspace instead of requiring a duplicate
export format.

## What Changes

- Discover sliced sprites from `sprites/*.png.meta` alongside existing
  `.tpsheet` files.
- Use the associated PNG for atlas dimensions and previews while preserving
  Unity's bottom-left rectangle coordinates.
- Merge both metadata sources deterministically, with Unity metadata winning
  when both describe the same sprite in the same image.
- Use the shared catalog for desktop browsing, validation, and cache
  invalidation.
- Continue treating malformed, unsupported, and single-sprite Unity metadata
  as absent rather than preventing a workspace from loading.

## Capabilities

### New Capabilities

- `sprite-metadata`: Discovery and merging of TexturePacker and Unity sliced-atlas metadata for sprite browsing and validation.

### Modified Capabilities

None.

## Impact

- Adds shared sprite metadata parsing to `lokate-core` and reuses it from the
  desktop backend and validation.
- Preserves the existing Tauri `sprite_catalog` payload and frontend behavior.
- Existing `.tpsheet` workspaces remain compatible and require no migration or
  configuration change.
- No frontend redesign, sprite-tag syntax change, or Unity single-sprite import
  is included.
