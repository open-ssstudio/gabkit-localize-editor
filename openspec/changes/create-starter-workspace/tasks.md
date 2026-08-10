## 1. Starter Workspace Core

- [x] 1.1 Add the embedded Pocket Garden template with two translator CSVs, one JSON reference, one flat style, and configured outputs.
- [x] 1.2 Implement safe parent/name validation, same-parent staging, canonical loader verification, and atomic destination publication.
- [x] 1.3 Add focused core tests for valid contents, JSON/style/placeholder resolution, the intentional gap, invalid names, unavailable parents, and occupied destinations.

## 2. Desktop Creation Flow

- [x] 2.1 Add and register the Tauri starter-creation command and serializable path result.
- [x] 2.2 Refactor workspace activation so open and create share initialization, recents, and navigation behavior.
- [x] 2.3 Add the accessible chooser hero actions and creation dialog with parent selection, loading, cancellation, inline errors, focus restoration, and guided row selection.
- [x] 2.4 Add theme-safe responsive styling for the starter summary, path field, modal states, and compact windows.

## 3. Documentation And Verification

- [x] 3.1 Update the usage and system guides for in-app creation, generated files, reference/style examples, and manual setup.
- [x] 3.2 Run `cargo test -p lokate-core`, `cargo check -p lokate-desktop`, and `npm.cmd run build`.
- [x] 3.3 Perform one bounded desktop/compact visual and keyboard pass, apply one batched correction pass if needed, and confirm the functional Tauri creation flow.
- [x] 3.4 Run `openspec.cmd validate create-starter-workspace --strict`, `git diff --check`, and write the implementation handoff.
