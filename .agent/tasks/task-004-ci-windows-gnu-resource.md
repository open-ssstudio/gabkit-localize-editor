# Task 004: CI Windows GNU Resource Link Fix

## Owner

Codex

## Branch

current workspace

## Status

Done

## Goal

Fix the GitHub Actions Windows release build failure where the MinGW linker
rejects Tauri's generated `resource.lib`.

## Scope

- Diagnose the `x86_64-w64-mingw32-gcc` linker failure from the CI log.
- Update the release workflow so Tauri's Windows resource generation matches
  the `x86_64-pc-windows-gnu` linker.
- Document the GNU host-toolchain requirement in the Windows build notes.

## Verification

- Inspected the generated Tauri resource path and `tauri-build` /
  `embed-resource` behavior.
- Reviewed the final workflow diff.
- Did not run the GitHub Actions job locally; the fix needs a CI rerun.

## Notes

- The root cause is using an MSVC-host Rust toolchain with only a GNU target
  installed. Tauri's build script runs on the host and emits an MSVC-style
  `resource.lib`, which the GNU linker cannot consume.
- The workflow now installs and defaults to `stable-x86_64-pc-windows-gnu`, so
  build scripts run under the GNU host and resource generation uses MinGW tools.
