# Per-entry Link Opt-out Handoff

## Branch / Workspace

- Branch: `feature/update-single-link`
- Checkout: `D:\Hexpion\lokate - Copy`
- OpenSpec change: `per-entry-link-opt-out`

## What Changed

- Added optional canonical translator CSV `IsLink` overrides: blank/missing inherits linked status, explicit `true` includes, and explicit `false` excludes.
- Added effective linkability to table/row response models, including configured aliases and legacy `stylize` inference.
- Added atomic core and Tauri Link batch mutations with grouped undo/redo state.
- Filtered opted-out resolved targets from normalized JSON and derived C# link data while retaining empty source entries.
- Replaced bulk Dynamic buttons with accessible Unity-style Dynamic and Link mixed-value checkboxes above Generate AI; added matching single-entry properties.
- Updated `example/6p08`, README, system/usage guides, architecture invariants, and keyword-link documentation.

## Main Areas Touched

- `crates/lokate-core/src/workspace.rs`, `link_manifest.rs`, and related test fixtures.
- `crates/lokate-desktop/src-tauri/src/lib.rs`.
- `crates/lokate-desktop/src/App.svelte`, `style.css`, and entry-property utilities/tests.
- `openspec/changes/per-entry-link-opt-out/`.

## Verification

- `cargo fmt --all -- --check` — passed.
- `cargo test -p lokate-core` — passed, 116 tests.
- `cargo check -p lokate-desktop` — passed.
- `cargo test -p lokate-desktop --lib --no-run` — compiled successfully.
- `cargo test -p lokate-desktop --lib` — the compiled test executable could not launch on this Windows environment (`STATUS_ENTRYPOINT_NOT_FOUND`); no Rust test failure was reported before process startup.
- `node --test src/lib/utils/*.test.js` — passed, 17 tests.
- `npm.cmd run build` — passed.
- Impeccable detector over `App.svelte` and `style.css` — passed with no findings.
- Browser preview rendered the welcome surface. Full `tauri dev` compiled and launched its process, but the environment exposed no targetable desktop window, so the selected-row visual interaction could not be completed.
- `openspec validate per-entry-link-opt-out --strict` — passed.
- `git diff --check` — passed (Git emitted only CRLF normalization warnings).

## Known Risks / Follow-up

- Perform one manual desktop smoke test on a linkable table: single false toggle, multi mixed dash, mixed-to-all-true click, undo/redo, and Generate output inspection.
- The optional `IsLink` column is intentionally appended only after an explicit Link edit or preserved when already present; inherited cells remain blank.

## Preserved Work

- The checkout was clean at start. No unrelated user or agent changes were reverted.
