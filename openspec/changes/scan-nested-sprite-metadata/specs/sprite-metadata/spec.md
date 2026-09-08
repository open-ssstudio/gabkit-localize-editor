## MODIFIED Requirements

### Requirement: Discover supported sprite metadata
Lokate SHALL recursively discover sliced sprite entries from `.tpsheet` and
Unity `.png.meta` files in physical directories at any depth beneath the
workspace `sprites/` directory. Lokate SHALL NOT follow filesystem symlinks or
junctions during discovery.

#### Scenario: Nested Unity multi-sprite atlas
- **WHEN** `sprites/ui/icons/atlas.png.meta` declares `spriteMode: 2` and valid entries under `TextureImporter.spriteSheet.sprites`
- **THEN** Lokate includes each valid sprite name and rectangle with `sprites/ui/icons/atlas.png` as its image

#### Scenario: Nested TexturePacker atlas
- **WHEN** a valid `.tpsheet` and its referenced image are stored in a subdirectory beneath `sprites/`
- **THEN** Lokate includes the sheet's sprite entries with workspace-relative metadata and image paths

#### Scenario: Unsupported Unity metadata
- **WHEN** a `.png.meta` file is malformed, declares a non-multiple sprite mode, or contains incomplete sprite records
- **THEN** Lokate ignores the unsupported data without preventing the workspace from loading

#### Scenario: TexturePacker compatibility
- **WHEN** a workspace contains only valid top-level `.tpsheet` metadata
- **THEN** Lokate exposes the same sprite catalog data as before this change

#### Scenario: Linked nested directory
- **WHEN** an entry beneath `sprites/` is a filesystem symlink or junction to another directory
- **THEN** Lokate does not traverse that linked directory

### Requirement: Use one catalog across Lokate
Lokate SHALL use shared recursive metadata discovery for desktop sprite
browsing, localization sprite-name validation, and sprite-cache invalidation.

#### Scenario: Nested Unity-only sprite reference
- **WHEN** localization text references a sprite name present only in valid Unity metadata beneath a `sprites/` subdirectory
- **THEN** workspace validation does not report that reference as missing and the desktop catalog can display it

#### Scenario: Nested Unity metadata changes
- **WHEN** a nested `.png.meta` file changes after a sprite catalog was cached
- **THEN** the cache fingerprint changes and Lokate rebuilds the catalog

#### Scenario: Nested atlas image changes
- **WHEN** a nested PNG used for atlas dimensions changes after a sprite catalog was cached
- **THEN** the cache fingerprint changes and Lokate rebuilds the catalog
