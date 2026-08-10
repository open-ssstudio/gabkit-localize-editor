# Create Starter Workspace Handoff

## Branch

- `codex/create-starter-workspace`
- Working directory: `D:\Hexpion\lokate`

## What Changed

- Added the `create-starter-workspace` OpenSpec change with proposal, design, requirements, and completed tasks.
- Added safe atomic starter creation to `lokate-core`, including conservative cross-platform/Windows name validation and canonical loader verification.
- Added an embedded Pocket Garden template with English/Vietnamese Basics and Plants CSVs, one `garden_config` JSON reference, one flat `highlight` style, two outputs, and one intentional Vietnamese gap.
- Added and registered the Tauri creation command and a focused command-contract test.
- Added the welcome-screen Create/Open hierarchy, accessible creation dialog, native parent-folder chooser, inline errors, focus restoration, responsive layout, and guided post-create selection.
- Refactored opening and creation to share the same frontend workspace activation path.
- Updated README, usage guide, and system guide.

## Verification

- `cargo test -p lokate-core` — passed, 72 tests.
- `cargo check -p lokate-desktop --tests` — passed.
- `cargo check -p lokate-desktop` — passed.
- `npm.cmd run build` — passed without Svelte warnings.
- `npm.cmd run tauri -- build` — passed; built `target\release\lokate-desktop.exe`.
- `rustfmt --edition 2021 --check` on changed Rust sources — passed.
- `openspec.cmd validate create-starter-workspace --strict` — passed.
- `git diff --check` — passed.
- Browser visual pass at 1440×900 and 520×720 — passed for welcome, modal, keyboard dismissal/focus restoration, and inline error states. One duplicate-toast overlap was fixed and confirmed in one follow-up pass.
- Follow-up create-dialog repair — reduced the modal width and density, replaced the duplicate text close action with the shared close icon, kept summary labels and values aligned on compact windows, reordered Cancel/Create, and prevented the compact backdrop from stretching the dialog to the viewport.
- Follow-up browser confirmation at 1440×900 and 520×720 — no horizontal overflow, no form-panel scrolling in the normal state, compact modal shrinks to 626px content height, and Escape restores focus to `Create starter workspace`.
- Follow-up `cargo test -p lokate-core starter_workspace` — passed, 3 focused tests. An initial parallel run encountered a transient Windows temp-directory rename lock; the isolated test and full focused set both passed immediately afterward.
- Impeccable detector over `App.svelte` and `style.css` — no findings.

## Known Limitations

- `cargo test -p lokate-desktop --lib starter_workspace_tests` compiles but the Windows GNU test executable exits before the harness with `STATUS_ENTRYPOINT_NOT_FOUND`. The same target passes `cargo check --tests`, the command delegates to the fully tested core function, and the release Tauri application builds successfully.
- Browser preview cannot invoke the native Tauri folder dialog; the dialog failure path was used for visual error-state verification, while real filesystem creation/generation is covered by the core tests.

## Preserved Work

- Existing untracked `.worktrees/` entries were not modified.
- Existing large example workspaces were left unchanged.
