## Context

Sprite discovery is currently split between `lokate-core` validation, which
extracts names from `.tpsheet` files, and the desktop backend, which separately
parses the same files into preview rectangles. Unity projects also persist
sliced atlas data in `<image>.png.meta`; the repository's 6p05 example contains
both representations of the same atlas. The Tauri payload and frontend already
have all fields needed to display Unity rectangles.

## Goals / Non-Goals

**Goals:**

- Parse Unity multi-sprite atlas names and rectangles from `.png.meta` files.
- Share one catalog implementation between validation and desktop previews.
- Preserve `.tpsheet` behavior and make mixed-source merging deterministic.
- Invalidate the persistent sprite cache when Unity metadata changes.

**Non-Goals:**

- Supporting Unity `spriteMode: 1` single-sprite textures.
- Recursively scanning outside the immediate `sprites/` directory.
- Changing the Tauri response, frontend rendering, or localization tag syntax.
- Fully implementing YAML beyond the stable Unity fields Lokate consumes.

## Decisions

### Keep sprite parsing in `lokate-core`

Core will expose the reusable sprite catalog entry and loading API. Validation
will derive its known-name set from this catalog, while the desktop command
will serialize the same entries unchanged. Keeping separate parsers was
rejected because it could make a sprite valid in localization while absent
from the browser, or vice versa.

### Parse only the Unity TextureImporter subset

The parser will recognize `TextureImporter.spriteMode` and the entries under
`TextureImporter.spriteSheet.sprites`, extracting each non-empty `name` and
complete non-negative `rect` (`x`, `y`, `width`, `height`). It will tolerate
unrelated Unity fields and discard malformed or incomplete records. A general
YAML dependency was rejected because Lokate needs a small, predictable subset
of Unity's generated file and Unity metadata can include dialect-specific
constructs outside that subset.

### Derive image and atlas dimensions from the sidecar pair

For `atlas.png.meta`, the image path is `atlas.png`. Core will read the PNG
signature and IHDR width/height directly. If that header is unavailable, it
will fall back to the maximum `x + width` and `y + height` across valid slices.
Coordinates stay in Unity's bottom-left system because the existing frontend
already converts that system into CSS background offsets.

### Merge at the sprite-within-image boundary

Entries are keyed by normalized associated image path plus sprite name.
`.tpsheet` entries load first and Unity entries overlay matching keys, so Unity
metadata is authoritative while unique entries from either source survive.
The final catalog remains deterministically sorted by name, image path, and
metadata path. Broader global-name collision policy is unchanged because
localization tags do not currently identify a sheet.

### Treat unsupported metadata as non-fatal

Missing sprite directories produce an empty catalog. Unsupported single-sprite
metas, malformed files, and incomplete records contribute no entries rather
than blocking workspace loading. Readable valid metadata continues to load.

## Risks / Trade-offs

- [A future Unity version changes indentation or field layout] -> Keep parsing
  scoped to key paths and cover representative layout variants with tests.
- [PNG dimensions cannot be read] -> Use slice bounds so validation and basic
  catalog data remain available; the missing image already prevents previewing.
- [Two sheets reuse one global sprite name] -> Preserve the existing catalog
  contract and deterministic ordering rather than introduce a breaking sheet
  namespace.

## Migration Plan

No workspace migration is required. Deploying enables `.png.meta` discovery;
rollback restores `.tpsheet`-only discovery without modifying workspace files.

## Open Questions

None.
