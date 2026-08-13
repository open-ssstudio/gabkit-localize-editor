# Headless CLI Plan Handoff

Planning only. No source code was written, no crate was added, and no existing file outside `openspec/changes/add-headless-cli/` was modified.

## Branch

- `feature/headless-cli`, branched from `main` at `156c7eb`.
- Worktree: `D:\6p08-agents\lokate-worktrees\headless-cli`, created from the clone at `D:\6p08-agents\lokate`.
- Pull request: https://github.com/Hexpion/lokate/pull/37
- Commits: `999dba6` (proposal) and `319d45a` (review answers).

## What Changed

- Added the `add-headless-cli` OpenSpec change: `proposal.md`, `design.md`, `tasks.md`, and two capability specs, `headless-cli` and `persistent-undo-history`.
- Planned the extraction of the orchestration layer from `crates/lokate-desktop/src-tauri/src/lib.rs` into a new `crates/lokate-app`, with `lokate-desktop` reduced to a macro-generated `#[tauri::command]` shim.
- Planned `crates/lokate-cli` over that crate: `validate`, `generate`, `generate --check`, `path`, `rows`, `get`, `preview`, `stale`, and the four `package` subcommands, with `--json` on every command and validation errors driving the exit code.
- Planned an advisory workspace lock and a persisted undo/redo stack, both under the already-ignored `.lokate/cache/`.
- Recorded the plan as four sections in `tasks.md`, each intended to land as its own stacked pull request. Sections 3 and 4 can be dropped without invalidating 1 and 2.

## Findings That Drove The Plan

Measured on `156c7eb`, and worth re-checking before implementing if the desktop crate has moved:

- `crates/lokate-desktop/src-tauri/src/lib.rs` is 4571 lines: 72 `#[tauri::command]`, 76 `State<'_, …>`, and three lines of real Tauri (`Builder`, `generate_handler`, `generate_context`). No `AppHandle`, `Manager`, `Emitter`, or window handle appears anywhere in it. The extraction is therefore mechanical.
- The test module begins at line 3869. Roughly 700 lines of tests move with the code and are the proof that the move is behavior-preserving.
- `grep undo` across `lokate-core` and `lokate-db` returns nothing. Undo exists only as `Mutex<BTreeMap<PathBuf, UndoSession>>` in the desktop crate and does not persist. Command-line undo is a new feature, not an exposure of an existing one.
- The external-CSV-edit lock is likewise a process-local map with no on-disk representation, so it cannot span a command-line invocation that exits. It is replaced by a `path` command rather than ported.
- `main.rs` declares no `windows_subsystem` attribute, so `lokate-desktop.exe` is console-subsystem and its standard output would reach a caller. Argv dispatch inside that binary was still rejected, because `tauri.conf.json` sets `beforeBuildCommand: npm run build` with `frontendDist: ../dist`; building it requires Node, WebView2, and on Windows MSYS2, and the release job ships `WebView2Loader.dll` beside it.
- `.lokate/cache/` is already covered by `REQUIRED_PATTERNS` in `crates/lokate-core/src/gitignore.rs`. Persisting undo there avoids adding a required pattern, which would make every existing workspace report a missing-pattern warning after the check that shipped in #36.

## Verification

- `openspec validate add-headless-cli --strict` — passed, run after both commits.
- No build or test command was run, and none applies: the change adds documentation only.
- The measurements above were taken by reading the files at `156c7eb`; none of them has been confirmed by compiling anything.

## Open Questions

None. Both questions raised in review are answered in `design.md`: the binary ships from the existing `release-build.yml` artifact, and `generate --check` is specified as a requirement.

## Next Step

Implement section 1 of `tasks.md` — the `lokate-app` extraction — on a branch stacked on `feature/headless-cli`. Keep it a pure move: the moved tests must compile and pass with no edits, and any test that needs changing is a review item rather than something to fix in place.

## Known Risks / Skipped Checks

- Section 1 moves roughly 3800 lines. Reviewing it as a rename depends on it staying free of behavior changes; mixing the command-line work into the same pull request would make the diff unreadable.
- Whether `codex_app_server.rs` moves with the orchestration or stays in the desktop crate has not been decided. It depends on whether it needs Tauri process or window behavior, which was not investigated.
- The desktop application was not launched, so the claim that phase 1 leaves the graphical behavior unchanged is a design intention, not an observation. Task 1.7 exists to check it.

## Preserved Work

No unrelated user or agent files were edited or reverted. The `openspec/changes/` directories of other changes were not touched.
