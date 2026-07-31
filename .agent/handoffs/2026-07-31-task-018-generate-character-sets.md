# Task 018 Handoff: Generate Character Sets

## Branch / Worktree

- Branch: `feature/generate-character-set`
- Worktree: `D:\Hexpion\lokate - Copy`

## What Changed

- The existing Generate action now writes one UTF-8 character-set file per
  configured workspace language under the workspace-level `character-set/`
  folder.
- Character-set filenames prefer the final parenthesized language code:
  `English(en)` becomes `en.txt`, and
  `Vietnamese (Vietnam)(vi-VN)` becomes `vi-VN.txt`.
- Unsafe filename characters are replaced and case-insensitive collisions get
  deterministic numeric suffixes.
- Character sets aggregate fully resolved values across every generated
  localization table, deduplicate and sort Unicode scalar values, and exclude
  rich-text markup and control characters.
- Generated files are reported with the `character_set` artifact kind, and the
  desktop Generate summary includes their count.
- Existing snapshots also cover character-set files before they are replaced.
- Product, usage, and system documentation now describe the derived files.

## Files Touched

- `.agent/TASKS.md`
- `.agent/tasks/task-018-generate-character-sets.md`
- `.agent/handoffs/2026-07-31-task-018-generate-character-sets.md`
- `crates/lokate-core/src/generation.rs`
- `crates/lokate-desktop/src/App.svelte`
- `README.md`
- `system_design.md`
- `docs/LOKATE_USAGE_GUIDE.md`
- `docs/LOKATE_SYSTEM_GUIDE.md`

## Verification

- `cargo test -p lokate-core` - passed (63 tests).
- `cargo check -p lokate-desktop` - passed.
- `npm.cmd run build` - passed.
- `git diff --check` - passed.

## Risks / Follow-up

- Character sets only know characters present in generated localization values.
  Runtime-only user input or externally supplied substitutions need their own
  font fallback or supplemental atlas characters.
- Removed languages do not cause old files in `character-set/` to be
  deleted automatically, matching the existing non-destructive generated
  output behavior.
