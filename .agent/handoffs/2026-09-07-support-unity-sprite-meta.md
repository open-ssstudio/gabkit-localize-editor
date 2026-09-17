# Unity Sprite Metadata Support Handoff

## Branch / Workspace

- Branch: `feature/support-unity-meta`
- Workspace: `D:\Hexpion\lokate - Copy`
- OpenSpec change: `support-unity-sprite-meta`

## What Changed

- Added a shared `lokate-core` sprite catalog that reads existing TexturePacker
  `.tpsheet` files and sliced Unity `.png.meta` sidecars.
- Scoped Unity parsing to direct `TextureImporter.spriteMode: 2` and
  `TextureImporter.spriteSheet.sprites` fields.
- Associated `atlas.png.meta` with `atlas.png`, read PNG IHDR dimensions, and
  fell back to maximum slice bounds for missing or invalid PNG headers.
- Normalized lexical path components before merging and made Unity metadata
  authoritative for the same image/name while preserving unique entries.
- Reused the core catalog for sprite validation and the Tauri desktop catalog
  without changing the serialized frontend payload.
- Added `.png.meta` to sprite cache dependencies and a regression that checks
  metadata edits change the fingerprint.
- Documented both metadata formats and their coexistence behavior.

## Files / Areas Touched

- `crates/lokate-core/src/sprites.rs`, core exports, and sprite validation.
- Desktop sprite catalog/cache integration in `crates/lokate-desktop/src-tauri`.
- Sprite sections of the usage and system guides.
- `openspec/changes/support-unity-sprite-meta/`.

## Verification

- `cargo test -p lokate-core`: passed, 120 tests.
- `cargo check -p lokate-desktop`: passed.
- `cargo test -p lokate-desktop --no-run`: passed; both test executables built.
- `cargo test -p lokate-desktop`: unable to execute on this host. Windows exits
  the desktop test binary before Rust test discovery with `0xc0000139
  STATUS_ENTRYPOINT_NOT_FOUND`. The failure is reproducible, including with the
  `webview2-com-sys` x64 loader placed first in the child process PATH.
- `cargo fmt --all -- --check`: passed.
- `openspec validate support-unity-sprite-meta --strict`: passed.
- `git diff --check`: passed (Git emitted existing LF-to-CRLF conversion
  warnings only).
- `cargo clippy -p lokate-core -p lokate-desktop --all-targets -- -D warnings`:
  blocked by 15 pre-existing warnings in unrelated core modules; no reported
  warning was in the new sprite code.

## Risks / Follow-up

- The focused parser intentionally supports Unity's generated multi-sprite
  TextureImporter subset, not arbitrary YAML or `spriteMode: 1` textures.
- Run `cargo test -p lokate-desktop` on a Windows GNU environment where the
  desktop test binary can start to execute the two new desktop regressions.

## Preserved Work

- The checkout was clean at baseline; no unrelated user or agent changes were
  modified.
- Existing example sprite assets were used as fixtures and were not changed.
