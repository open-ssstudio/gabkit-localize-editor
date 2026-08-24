# Simplify Link Identity Configuration

- Branch: `codex/simplify-link-identity`
- OpenSpec change: `simplify-link-identity`

## What changed

- Reduced `LinkableMetadata` and `LinkSourceMetadata` to their project-defined `type` only.
- Made target identity always use the referenced translator-row key.
- Made source identity use the first contiguous ASCII numeric segment in each format-row key.
- Removed ID-source and ID-pattern controls, validation, and payload fields from table creation.
- Kept legacy JSON loadable through Serde unknown-field tolerance while ignoring old identity fields.
- Updated the 6p08 example, README, system/usage guides, system design, and keyword-link design notes.
- Added coverage for type-only serialization, legacy fields, target-key behavior, source grouping/warnings, and deterministic JSON/C# generation.

## Areas touched

- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-core/src/table_creation.rs`
- `crates/lokate-core/src/link_manifest.rs`
- `crates/lokate-desktop/src/App.svelte`
- `example/6p08/loc.json`
- Link configuration documentation and OpenSpec artifacts

## Verification

- `cargo test -p lokate-core` — passed, 111 tests.
- `cargo check -p lokate-desktop` — passed.
- `npm.cmd run build` in `crates/lokate-desktop` — passed.
- `cargo fmt --all -- --check` — passed.
- `openspec validate simplify-link-identity --strict` — passed.
- `git diff --check` — passed; Git reported only expected LF-to-CRLF notices.
- Frontend browser-only smoke check — loaded without console warnings or errors.
- Impeccable UI source detector — no findings.

## Risks and follow-up

- Existing custom `idPattern` and `idSource: "id"` behavior is intentionally removed; old properties are inert compatibility input.
- The browser-only preview cannot open the Tauri-backed workspace table dialog, so the dialog change was verified through source inspection, frontend compilation, and the UI detector.
- Unrelated historical OpenSpec changes were not modified.
