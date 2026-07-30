# Task 015: Normalized Link Manifests

## Owner

Codex

## Branch

current workspace

## Status

Done

## Goal

Implement normalized, project-defined relationship manifests for configured
localization format tables. The Generate action should create a `.json`
companion for each configured link source.

## Scope

- Add optional linkable-target and link-source metadata to `loc.json`.
- Discover direct typed CSV references from configured format rows.
- Group references by project-configured source IDs.
- Generate deterministic normalized `.json` beside each localization
  output.
- Return link manifests through the existing generation command and report
  them in desktop feedback.
- Update the OpenSpec artifacts, sample configuration, tests, and docs.

## Notes

- Existing localization CSV/JSON files remain canonical.
- Existing hand-maintained `keyword/*.csv` files must not be overwritten.
- Legacy `keyword` source markers and `stylize: true` target aliases infer link
  configuration when the new explicit metadata is absent.
- The unrelated `crates/lokate-desktop/src-tauri/Cargo.toml` working-tree
  modification is intentionally out of scope.

## Verification

- `cargo test -p lokate-core` - passed, 55 tests.
- `cargo check -p lokate-desktop` - passed.
- `npm.cmd run tauri -- build` from `crates/lokate-desktop` - passed.
- `openspec.cmd validate generate-keyword-link-manifests --strict` - passed.
- `git diff --check` - passed with line-ending conversion warnings.
