# Git-ignore Warning Handoff

## Branch

`feature/git-ignore-warning` in the current checkout; no worktree or branch change was made.

## What Changed

- Added a Git-compatible, read-only `.lokate/.gitignore` inspector in `lokate-core`.
- New starter workspaces now include the canonical `.lokate/.gitignore` during atomic staging.
- Required local databases, caches, snapshots, imports, exports, and AI credentials to be ignored while preserving tracked history, releases, and non-secret AI metadata.
- Added an optional structured warning to the Tauri workspace-open result.
- Added a persistent, non-modal notification with the canonical snippet and explicit OK dismissal only during explicit workspace activation.
- For missing files, OK now safely creates the canonical file with a disabled loading state and recoverable error handling; existing files are never overwritten.
- Added focused Rust and frontend source-level regression tests.
- Added the OpenSpec change and documented the workspace policy in both guides.

## Areas Touched

- `lokate-core` Git-ignore policy and dependency configuration.
- Desktop Tauri open-result serialization and Svelte notification flow/styles.
- OpenSpec change `warn-missing-lokate-gitignore` and user/system documentation.

## Verification

- `cargo test -p lokate-core --offline` — passed, 81 tests.
- `node --test src/lib/utils/*.test.js` — passed, 11 tests.
- `npm.cmd run build` — passed.
- `cargo check -p lokate-desktop --offline` — passed.
- `cargo test -p lokate-desktop --offline` — compiled successfully, but the test executable could not start in this environment with Windows `STATUS_ENTRYPOINT_NOT_FOUND` (`0xc0000139`).
- Browser preview reviewed at 1280×800 and 520×760; shell, notification region, keyboard semantics, and compact layout remained intact.
- `openspec.cmd validate warn-missing-lokate-gitignore --strict` — passed.
- `git diff --check` — passed.

## Known Risks / Skipped Checks

- The browser-only preview cannot invoke Tauri workspace opening, so the populated native warning was verified through compiled Svelte/CSS plus source-level behavior tests rather than a live native workspace open.
- The desktop Rust unit-test binary still needs execution on a machine whose native Tauri/WebView runtime satisfies the test executable imports.

## Preserved Work

- No unrelated user or agent files were edited or reverted.
