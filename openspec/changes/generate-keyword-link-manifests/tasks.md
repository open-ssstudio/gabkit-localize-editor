## 1. Configuration Model

- [ ] 1.1 Add serde-defaulted `linkable` and `linkSource` metadata models to `lokate-core`, including link type, `key`/`id` target ID source, column order, source type, and source ID pattern.
- [ ] 1.2 Add the Rust `regex` dependency, compile source patterns with the required named `id` capture, and add configuration parsing/compatibility tests for old and new `loc.json` files.
- [ ] 1.3 Preserve link metadata through workspace tables, summaries, alias handling, session freshness dependencies, and desktop response models without changing existing localization behavior.

## 2. Link Discovery

- [ ] 2.1 Add a core link-index module with typed source/target IDs, provenance, deterministic insertion order, and a registry of linkable table aliases.
- [ ] 2.2 Scan all configured link-source format rows through `TextTokenCache`, extract source IDs, collect direct linkable CSV references, and ignore ordinary or recursively nested references.
- [ ] 2.3 Resolve `key`/`id` target identities, merge rows by source ID, deduplicate repeated edges, retain same-type cross-element links, omit exact self-links, and retain sources with no links.
- [ ] 2.4 Add focused discovery tests covering item-to-item, item-to-buff, multiple owned rows, mixed-purpose tables, repeated references, self-links, and project-defined type names.

## 3. Validation and Serialization

- [ ] 3.1 Add diagnostics for invalid patterns/types, conflicting aliases/types, unresolved or empty target IDs, unowned link references, legacy incomplete metadata, and exact self-link omission.
- [ ] 3.2 Validate link output paths for workspace containment and collisions before generation, including collisions with localization outputs and other manifests.
- [ ] 3.3 Serialize deterministic wide CSVs with `id` first, globally ordered link-type columns, source first-occurrence order, unique target first-occurrence order, semicolon-separated cells, empty source rows, and standard CSV escaping.
- [ ] 3.4 Add validation and byte-stability tests, including malformed configuration, unsafe paths, unresolved targets, empty `Id` targets, output collisions, and repeated unchanged generation.

## 4. Generation Integration

- [ ] 4.1 Extend generated-file results with an output kind and generate valid link manifests from the same workspace and validation report as localization outputs.
- [ ] 4.2 Reuse snapshot and atomic-write helpers for manifest replacement and ensure legacy or invalid manifests are never overwritten.
- [ ] 4.3 Implement Generate Despite Errors behavior that skips each affected manifest, preserves its existing file, and returns an explicit warning while allowing valid localization outputs.
- [ ] 4.4 Add generation tests for combined output kinds, snapshots, partial skips, and unchanged localization CSV behavior.

## 5. Desktop and Project Documentation

- [ ] 5.1 Update the Tauri generation response and session refresh handling to expose localization and keyword-link output kinds and warnings.
- [ ] 5.2 Update the desktop Generate notification to show separate localization/manifests counts and surface skipped-manifest warnings.
- [ ] 5.3 Add `linkable`/`linkSource` examples and generated CSV schema documentation to the workspace docs and configure a sample workspace for regression coverage.

## 6. Verification

- [ ] 6.1 Run `cargo test -p lokate-core` and `cargo check -p lokate-desktop`.
- [ ] 6.2 Run the desktop frontend build and manually compare generated sample manifests with their existing hand-maintained link data, documenting intentional differences.
