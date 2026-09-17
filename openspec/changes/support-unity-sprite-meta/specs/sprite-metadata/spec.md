## ADDED Requirements

### Requirement: Discover supported sprite metadata
Lokate SHALL discover sliced sprite entries from `.tpsheet` and Unity
`.png.meta` files located directly under the workspace `sprites/` directory.

#### Scenario: Unity multi-sprite atlas
- **WHEN** `sprites/atlas.png.meta` declares `spriteMode: 2` and valid entries under `TextureImporter.spriteSheet.sprites`
- **THEN** Lokate includes each valid sprite name and rectangle with `sprites/atlas.png` as its image

#### Scenario: Unsupported Unity metadata
- **WHEN** a `.png.meta` file is malformed, declares a non-multiple sprite mode, or contains incomplete sprite records
- **THEN** Lokate ignores the unsupported data without preventing the workspace from loading

#### Scenario: TexturePacker compatibility
- **WHEN** a workspace contains only valid `.tpsheet` metadata
- **THEN** Lokate exposes the same sprite catalog data as before this change

### Requirement: Resolve atlas dimensions
Lokate SHALL use the associated PNG's IHDR dimensions for Unity sprite entries
and SHALL fall back to the maximum valid sprite bounds when PNG dimensions are
unavailable.

#### Scenario: PNG dimensions are available
- **WHEN** a valid Unity atlas metadata file has an associated PNG with a valid IHDR
- **THEN** every sprite entry reports the PNG width and height as its sheet dimensions

#### Scenario: PNG dimensions are unavailable
- **WHEN** valid Unity slices exist but the associated PNG dimensions cannot be read
- **THEN** Lokate reports sheet dimensions derived from the maximum slice extents

### Requirement: Merge metadata deterministically
Lokate SHALL preserve unique entries from both supported formats and SHALL
prefer Unity metadata for the same sprite name and associated image.

#### Scenario: Both formats describe one atlas
- **WHEN** `.tpsheet` and `.png.meta` files contain the same sprite name for the same PNG
- **THEN** the catalog contains one matching entry using the Unity rectangle and metadata path

#### Scenario: One format has an additional sprite
- **WHEN** a sprite for an atlas occurs in only one supported metadata file
- **THEN** the catalog preserves that sprite regardless of which format supplied it

### Requirement: Use one catalog across Lokate
Lokate SHALL use the shared metadata catalog for desktop sprite browsing,
localization sprite-name validation, and sprite-cache invalidation.

#### Scenario: Unity-only sprite reference
- **WHEN** localization text references a sprite name present only in valid Unity metadata
- **THEN** workspace validation does not report that reference as missing and the desktop catalog can display it

#### Scenario: Unity metadata changes
- **WHEN** a `.png.meta` file changes after a sprite catalog was cached
- **THEN** the cache fingerprint changes and Lokate rebuilds the catalog
