# Task 017: JSON Path Autocomplete

## Owner

Codex

## Branch

current workspace

## Status

Done

## Goal

Add JSON-only, cursor-aware autocomplete to localization text fields so typing
`json.` or `[json.` reveals valid path segments one level at a time from the
workspace JSON completion index.

## Scope

- Reuse the rendered workspace JSON completion data and scalar previews.
- Show only JSON suggestions for this interaction.
- Support keyboard and mouse selection.
- Continue suggestions after selecting an object/array branch.
- Insert canonical Lokate syntax and close the token at scalar leaves.
- Cover the main value editor and composer localization fields.
- Match typed segment text anywhere in a JSON key, while ranking keys that
  start with the query first.

## Verification

- `node --test src/lib/utils/jsonCompletion.test.js` - passed (5 tests).
- `npm.cmd run build` - passed.
- `git diff --check` - passed.
- Browser-only frontend preview loaded successfully. Opening a workspace there
  cannot exercise Tauri commands, so workspace-backed interaction remains
  covered by the focused completion tests and production frontend build.
- Follow-up filtering now matches query text anywhere within a segment, so
  `1001` includes both `M01001` and `item_1001`; prefix-nearer matches rank
  first.

## Notes

- Preserve Lokate Syntax v1 (`[json.file.path]`).
- The existing unrelated `crates/lokate-desktop/src-tauri/Cargo.toml` change
  must not be modified.
