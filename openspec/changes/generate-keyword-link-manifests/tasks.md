## 1. Configuration Model

- [x] 1.1 Add serde-defaulted `linkable` and `linkSource` metadata models to `lokate-core`, including link type, `key`/`id` target ID source, source type, and source ID pattern.
- [x] 1.2 Add the Rust `regex` dependency, compile source patterns with the required named `id` capture, and add configuration parsing/compatibility tests for old and new `loc.json` files.
- [x] 1.3 Preserve link metadata through workspace loading and alias handling without changing existing localization behavior.

## 2. Link Discovery

- [x] 2.1 Add a core link-index module with typed source/target IDs, deterministic insertion order, and a registry of linkable table aliases.
- [x] 2.2 Scan all configured link-source format rows through `TextTokenCache`, extract source IDs, collect direct linkable CSV references, and ignore ordinary or recursively resolved template references.
- [x] 2.3 Resolve `key`/`id` target identities, merge rows by source ID, deduplicate repeated edges, retain same-type cross-element links, omit exact self-links, and retain sources with no links.
- [x] 2.4 Add focused discovery tests covering item-to-item, item-to-buff, multiple owned rows, repeated references, self-links, and project-defined type names.

## 3. Validation and Serialization

- [x] 3.1 Add diagnostics for invalid patterns/types, conflicting aliases/types, unresolved or empty target IDs, unowned link references, incomplete metadata, and exact self-link omission.
- [x] 3.2 Derive `.json` paths from localization output paths while preserving base names, and validate collisions with configured sources, localization outputs, and other manifests.
- [x] 3.3 Serialize deterministic normalized JSON with version, source objects, unique ordered target objects, empty target arrays, pretty formatting, and a trailing newline.
- [x] 3.4 Add validation and byte-stability tests, including malformed configuration, unresolved targets, empty `Id` targets, output collisions, and repeated unchanged generation.

## 4. Generation Integration

- [x] 4.1 Extend generated-file results with an output kind and generate valid link manifests from the same workspace and validation report as localization outputs.
- [x] 4.2 Reuse snapshot and atomic-write helpers for manifest replacement and ensure legacy or invalid manifests are never overwritten.
- [x] 4.3 Implement Generate Despite Errors behavior that skips each affected manifest, preserves its existing file, and returns an explicit warning while allowing valid localization outputs.
- [x] 4.4 Add generation tests for combined output kinds, stable replacement, legacy-file preservation, and unchanged localization CSV behavior.

## 5. Desktop and Project Documentation

- [x] 5.1 Expose localization and link-manifest output kinds and warnings through the existing Tauri generation response.
- [x] 5.2 Update the desktop Generate notification to show separate localization/manifests counts and surface warnings.
- [x] 5.3 Add `linkable`/`linkSource` examples and normalized `.json` schema documentation to the workspace docs and configure a sample workspace for regression coverage.

## 6. Verification

- [x] 6.1 Run `cargo test -p lokate-core` and `cargo check -p lokate-desktop`.
- [x] 6.2 Run the desktop frontend build and inspect generated `.json` output while confirming existing hand-maintained keyword CSVs remain unchanged.

## 7. Aggregate C# Code Generation

- [x] 7.1 Generate project-derived `LinkType` members, private `LinkEntry` ranges, and separate target-ID arrays per project type in `final/LokateLinks.g.cs`.
- [x] 7.2 Add direct allocation-free `Get{Type}Targets(LinkType, int)` APIs without public source lookup, dictionaries, LINQ, or runtime JSON parsing.
- [x] 7.3 Skip non-integer source IDs with warnings, validate generated enum-name and output-path collisions, and preserve an existing C# file only for blocking aggregate errors.
- [x] 7.4 Integrate snapshots, generated-file kind `link_csharp`, and separate desktop output counts.
- [x] 7.5 Add deterministic unit, aggregate, sample-workspace, escaping, and generation-transaction coverage.
