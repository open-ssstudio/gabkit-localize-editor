# WIP Handoff: Git-Aware Changes and Localization Conflict Resolution

Date: 2026-08-03
Status: Incomplete, uncommitted implementation preserved in a separate worktree

## Repository Boundary

The implementation was started before the active repository changed in this
session.

- WIP repository: `D:\Hexpion\lokate - Copy`
- WIP worktree: `D:\Hexpion\lokate-worktrees\codex-git-aware-conflicts`
- WIP branch: `codex/git-aware-conflicts`
- WIP base commit: `9f9f16a21709e4cb749f6ed9d065f93ae024c703`
- Newly active repository: `D:\Hexpion\lokate`
- Newly active `main` at handoff: `6a7b840`

The WIP branch belongs to the `lokate - Copy` Git repository and is not listed
as a worktree of `D:\Hexpion\lokate`. Do not assume it can be merged directly
into the newly active repository. Inspect the history relationship first, then
either resume in the WIP worktree or port the changes onto a fresh worktree from
the current `main`.

## New Coordination Requirement

The current `AGENTS.md` replaces the legacy `.agent/TASKS.md` workflow with
OpenSpec. Before continuing:

1. Read `README.md`, `CODEX_HANDOFF.md`, `system_design.md`, and
   `openspec/config.yaml` in `D:\Hexpion\lokate`.
2. Run `openspec.cmd list` on Windows (the PowerShell `openspec` shim is blocked
   by the local execution policy).
3. Create a new OpenSpec change for this work and move the problem statement,
   design decisions, requirements, and checklist into its proposal/design/specs/
   tasks files.
4. Treat the WIP edits to `.agent/TASKS.md` and
   `.agent/tasks/task-019-git-aware-conflicts.md` as legacy coordination changes;
   migrate their useful content to OpenSpec rather than continuing that index.
5. Run `openspec.cmd validate <change-name> --strict` before final handoff.

Existing active OpenSpec changes observed at handoff were all marked complete:
`replace-desktop-visual-language`, `polish-desktop-application`, and
`generate-keyword-link-manifests`.

## Product Goal

Implement a lightweight, translation-focused sync model rather than a second
version-control system:

- When opening or returning to a workspace, detect CSV changes made outside
  Lokate.
- In Git-tracked workspaces, compare Changes against `HEAD` automatically.
- During a real Git merge conflict, auto-merge independent row/language edits.
- Ask the user only when both sides changed the same cell, or one side deleted a
  row the other edited.
- Let the user choose Current, Incoming, or a custom value, then write a valid
  CSV and stage the resolved file with `git add`.
- Keep publish local. Lokate explains that commit/push is still the user's Git
  workflow; it does not invent locks or require a server.
- Non-Git workspaces retain the existing local baseline workflow.

The consolidated product/design note is currently untracked at:

`D:\Hexpion\lokate-worktrees\codex-git-aware-conflicts\task\SHARED_RELEASE_CHANGE_TRACKING.md`

Use it as source material for the new OpenSpec change, but reconcile it with the
current repository architecture before treating it as authoritative.

## Implemented WIP

### Core (`lokate-core`)

- Added byte-based parsing for configured translator and format CSV tables so
  Git blob/index stages can be parsed without temporary files.
- Added `merge.rs` with a structured three-way localization merge:
  - stable row identity prefers unique `Id`, then falls back to `Key`;
  - one-sided changes merge automatically;
  - identical two-sided changes merge automatically;
  - conflicting cells and edit/delete rows produce explicit decisions;
  - current row order is preserved, with incoming-only rows inserted near their
    incoming predecessor;
  - resolutions support Current, Incoming, or Custom.
- Added exact before/after hydration for Changes using a baseline workspace.
- Added missing configured CSV handling: the workspace loads an empty table and
  records a `missing_localization_file` diagnostic, allowing a Git deletion to
  appear in change review. This last change was applied immediately before the
  session was interrupted and has not been formatted or tested.

### Desktop backend

- Added `git_support.rs` using direct `git` process arguments (no shell and no
  network operations).
- Added workspace preflight data:
  - Git availability and tracking state;
  - repository root and `HEAD`;
  - configured localization files changed from `HEAD`;
  - configured localization files with unmerged index stages;
  - unrelated Git conflicts;
  - a lightweight workspace fingerprint.
- Added a Git `HEAD` baseline builder for the Changes screen.
- Added conflict preview from Git index stages 1/2/3.
- Added conflict apply with fingerprint recheck, backup, CSV write/validation,
  `git add`, and session refresh.
- Registered Tauri commands:
  - `workspace_preflight`
  - `git_conflict_preview`
  - `git_conflict_apply`
- Changes summary and row-value commands use Git `HEAD` when the workspace is
  tracked, and fall back to the existing local baseline otherwise.

### Frontend

- Runs Git preflight before opening a workspace so conflict-marker CSV files are
  never parsed as ordinary localization data.
- Rechecks on window focus and while foregrounded (2.5-second interval).
- Refreshes the Changes summary when the fingerprint changes.
- Added a full-page conflict recovery flow with:
  - conflicted localization file list;
  - Original, Current, and Incoming values;
  - per-conflict Current/Incoming/Custom choices;
  - bulk use-current/use-incoming actions;
  - Apply and stage;
  - warning for unrelated conflicts.
- Changes and Publish copy distinguish Git `HEAD` comparison from local scan
  baselines. Publish remains local and tells the user to commit/push separately.

## Current Working Tree

Tracked modifications:

- `.agent/TASKS.md` (legacy coordination; migrate/remove during OpenSpec port)
- `Cargo.lock`
- `crates/lokate-core/src/changes.rs`
- `crates/lokate-core/src/lib.rs`
- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-desktop/src-tauri/Cargo.toml`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`

Untracked implementation/design files:

- `.agent/tasks/task-019-git-aware-conflicts.md` (legacy coordination)
- `crates/lokate-core/src/merge.rs`
- `crates/lokate-desktop/src-tauri/src/git_support.rs`
- `task/SHARED_RELEASE_CHANGE_TRACKING.md`

No commit was created. Preserve this worktree until the port/resume decision is
made.

## Verification Completed

- `cargo +stable-x86_64-pc-windows-gnu test -p lokate-core merge::tests`
  passed: 3 tests.
- `cargo +stable-x86_64-pc-windows-gnu check -p lokate-desktop` passed.
- `npm.cmd run build` in `crates/lokate-desktop` passed (run twice after UI
  updates).
- Desktop Git-support tests compiled, but the Windows GNU test executable could
  not start and returned `STATUS_ENTRYPOINT_NOT_FOUND` / `0xc0000139`. This is a
  runtime/toolchain environment failure, not a Rust compile failure.
- Browser preview loaded with no warning/error console messages. The ordinary
  welcome layout rendered correctly. The Tauri-only conflict screen was not
  exercised in the browser preview.
- `git diff --check` reported only Windows line-ending notices, not whitespace
  errors.

The default MSVC Rust toolchain cannot link in this environment because
`link.exe` is unavailable. Continue using the full GNU host toolchain prefix:
`cargo +stable-x86_64-pc-windows-gnu ...`.

## Unfinished Work

1. Port or rebase onto a fresh worktree from `D:\Hexpion\lokate` current main.
2. Create and validate the required OpenSpec change.
3. Format the Rust code and test the newly added missing-file behavior.
4. Review `merge.rs` for additional cases: format tables, add/add rows, duplicate
   IDs, rename-like key changes, missing stage blobs, and malformed CSV.
5. Surface unrelated Git conflicts outside the localization-conflict recovery
   screen; currently the warning is only visible while that screen is open.
6. Decide whether the 2.5-second foreground preflight is sufficient or should be
   replaced with a native file watcher. Behavior is automatic, but the current
   implementation is polling-based.
7. Consider caching the Git `HEAD` baseline; it currently runs `git show` and
   parses configured tables when building summaries/value hydration.
8. Run the full required verification set:
   - `cargo +stable-x86_64-pc-windows-gnu test -p lokate-core`
   - `cargo +stable-x86_64-pc-windows-gnu test -p lokate-ai`
   - `cargo +stable-x86_64-pc-windows-gnu test -p lokate-db`
   - `cargo +stable-x86_64-pc-windows-gnu check -p lokate-desktop`
   - `npm.cmd run build`
   - `cargo +stable-x86_64-pc-windows-gnu fmt --all -- --check`
   - `git diff --check`
9. Exercise a real Tauri workspace with:
   - an external CSV edit after app open;
   - a Git deletion and untracked configured CSV;
   - independent-language merge edits;
   - same-cell conflict with each resolution choice;
   - edit/delete row conflict;
   - unrelated non-localization conflicts.
10. Update current architecture/user documentation and write the final handoff.

## Local Environment Notes

- A directory junction named `node_modules` was created in the WIP desktop
  worktree pointing to the dependency directory in `lokate - Copy`; it should be
  ignored by Git.
- A Vite preview was started on `http://127.0.0.1:1421/` during visual smoke
  testing. Check whether the process is still running before starting another
  server.
- The WIP Git repository triggers dubious-ownership checks under the sandbox.
  Use the per-command option:

  `git -c safe.directory=D:/Hexpion/lokate-worktrees/codex-git-aware-conflicts -C D:/Hexpion/lokate-worktrees/codex-git-aware-conflicts ...`

## Intentionally Avoided

- No commit, merge, push, or OpenSpec archive was performed.
- The original untracked Git-like experiment files in `D:\Hexpion\lokate - Copy`
  were not modified or deleted.
- No lock server, collaboration backend, automatic commit, automatic pull, or
  automatic push was added.
