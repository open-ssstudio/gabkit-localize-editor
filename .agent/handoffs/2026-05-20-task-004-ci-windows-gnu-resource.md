# Task 004 Handoff: CI Windows GNU Resource Link Fix

## Branch / Worktree

- Branch: current workspace
- Worktree: `F:\WS\lotake`

## What Changed

- Updated `.github/workflows/release-build.yml` to install and default to the
  `stable-x86_64-pc-windows-gnu` Rust host toolchain.
- Kept the build target as `x86_64-pc-windows-gnu`.
- Added `rustc -vV` to the workflow so CI logs show the active GNU host.
- Added a README note explaining that CI must use a GNU host toolchain, not only
  a GNU target on an MSVC host.

## Files / Areas Touched

- `.github/workflows/release-build.yml`
- `README.md`
- `.agent/TASKS.md`
- `.agent/tasks/task-004-ci-windows-gnu-resource.md`
- `.agent/handoffs/2026-05-20-task-004-ci-windows-gnu-resource.md`

## Verification

- Inspected task `002` and the latest dated handoffs (`002`, `003`).
- Inspected `tauri-build` and `embed-resource` resource compilation behavior.
- Reviewed the final Git diff.

## Known Risks / Follow-Ups

- The GitHub Actions job was not run locally. Rerun the release workflow to
  confirm the linker now receives a MinGW-compatible resource output.
- If CI later changes the Rust host back to MSVC, this same `resource.lib` error
  can return.
