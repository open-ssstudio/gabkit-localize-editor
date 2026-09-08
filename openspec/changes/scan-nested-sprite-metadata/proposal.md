## Why

Lokate only inspects files directly inside `sprites/`, so Unity and
TexturePacker atlases organized into subdirectories are absent from sprite
browsing and localization validation. Cache fingerprints also omit those
nested files, allowing stale catalog results after they change.

## What Changes

- Discover supported `.png.meta` and `.tpsheet` metadata at any directory depth
  beneath the workspace `sprites/` directory.
- Include nested PNG images in sprite catalog cache dependencies so atlas
  dimension changes invalidate cached results.
- Preserve deterministic catalog ordering, Unity-over-TexturePacker merging,
  and workspace-relative forward-slash paths for nested entries.
- Traverse physical directories only; do not follow filesystem symlinks or
  junctions.
- Update user and system documentation with nested sprite layout examples.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sprite-metadata`: Expand supported metadata discovery and cache invalidation
  from files directly under `sprites/` to files in all physical descendants.

## Impact

- Changes recursive file discovery in `lokate-core` and exposes the discovered
  dependency paths for desktop cache fingerprinting.
- Changes desktop sprite cache inputs without changing the Tauri response or
  frontend behavior.
- Requires no workspace migration and remains compatible with existing flat
  sprite layouts.
- Does not add sprite formats, change tag syntax, follow linked directories, or
  scan outside `sprites/`.
