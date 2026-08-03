# Task 018: Generate Character Sets

## Owner

Codex

## Branch

`feature/generate-character-set`

## Status

Done

## Goal

Generate a deterministic UTF-8 character-set file for every workspace language
when the existing Generate action produces localization and link artifacts.

## Scope

- Collect characters from fully resolved generated localization values.
- Exclude rich-text markup and control characters.
- Write one file per language under the workspace-level `character-set/`
  folder.
- Use the language code from the final parenthesized language suffix for the
  filename, with safe deterministic fallbacks and collision handling.
- Include character-set artifacts in the backend result and Generate summary.
- Document and test the new generated outputs.

## Verification

- `cargo test -p lokate-core` - passed (63 tests).
- `cargo check -p lokate-desktop` - passed.
- `npm.cmd run build` - passed.
- `git diff --check` - passed.
