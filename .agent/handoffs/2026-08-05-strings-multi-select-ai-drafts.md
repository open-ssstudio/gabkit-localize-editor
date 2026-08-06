# Strings Multi-Select and Bulk AI Drafts

## Branch and worktree

- Branch: `codex/strings-multi-select-ai`
- Worktree: `D:\Hexpion\lokate\.worktrees\codex-strings-multi-select-ai`
- OpenSpec change: `strings-multi-select-ai-drafts`

## What changed

- Added Windows-style row selection to Strings: plain click replaces the
  selection, Ctrl/Cmd-click toggles, Shift-click selects an anchored range,
  Ctrl/Cmd+Shift-click adds a range, and pointer dragging reversibly toggles
  visible rows. The toolbar retains the only select-all checkbox and mixed
  state.
- One selected row uses the existing Translation details inspector; two or more
  rows open the bulk workspace with highlighted selection and explicit remove
  actions in its selected-row summary.
- Added bulk AI model and one-language/all-target-languages scope, target-cell
  counts, pending-draft deduplication feedback, representative context preview,
  and generation through the existing `ai_suggest_batch` command.
- Kept generated translations pending and routed them into the existing Review
  flow instead of accepting them directly into canonical CSV files.
- Added confirmed, undo-grouped bulk deletion with per-row failure reporting and
  failed-row selection retention.
- Added a compact bottom-sheet treatment so multi-row actions remain reachable
  at the 720px breakpoint.
- Added a Strings filter beside Language for missing localization across any
  language and Undo-aware English/source edits or newly added rows this session.
  Search and select-all operate on the filtered row set.
- Documented the workflow and added a complete OpenSpec proposal, design, spec,
  and checked task list.

## Files and areas touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `docs/LOKATE_USAGE_GUIDE.md`
- `openspec/changes/strings-multi-select-ai-drafts/`

No workspace-file format, SQLite schema, dependency, or sample workspace change
is included. Existing row and undo-history command responses gained filter
metadata; canonical localization storage is unchanged.

## Verification

- Follow-up filter implementation: `npm.cmd run build` passed (`127 modules
  transformed`); `cargo test -p lokate-core` passed all 65 tests, including
  missing-language coverage; `cargo check -p lokate-desktop --tests` passed and
  compiled the Undo metadata test target.
- Follow-up native pass: relaunched this worktree, opened `example/6p05`, and
  confirmed the Filter control sits beside Language without clipping the
  search, count, or New string controls.
- `npm.cmd ci`: passed; restored lockfile-defined frontend dependencies in this
  worktree.
- `npm.cmd run build`: passed after implementation and again after the final
  compact correction (`127 modules transformed`).
- `node .agents/skills/impeccable/scripts/detect.mjs --json
  crates/lokate-desktop/src/App.svelte crates/lokate-desktop/src/style.css`:
  passed with `[]`; the final Windows-style selection redesign also passed its
  required single detector run with `[]` and needed no correction pass.
- `openspec.cmd validate strings-multi-select-ai-drafts --strict`: passed.
- `git diff --check`: passed.
- Native smoke test: launched with
  `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu` and `LOKATE_PERF_LOG=1`, opened
  `example/6p05`, exercised zero/one/two selected rows, mixed toolbar state,
  and inspected Strings, Formats, Review, and Quality. A follow-up native pass
  dragged from one row across four visible rows and confirmed exactly
  four selected rows plus the bulk AI workspace, then dragged across the same
  selected rows and confirmed all four were deselected. The final native pass
  confirmed no row checkboxes, plain-click replacement, Ctrl-click toggling,
  Shift replacement ranges, Ctrl+Shift additive ranges, and the retained mixed
  toolbar checkbox. Isolated ports were used because another worktree owned the
  default port 1420. The 720px pass confirmed the bulk bottom sheet, highlighted
  rows, selected-row remove actions, and AI scope controls remain visible.

## Known risks and skipped checks

- The compiled desktop unit-test executable cannot launch on this machine and
  exits with Windows `STATUS_ENTRYPOINT_NOT_FOUND`; the test target itself
  compile-checks successfully. Core tests, frontend build, and native app launch
  all pass with the configured GNU toolchain.
- No real AI provider request was sent, avoiding token/network cost. The UI uses
  the already-verified `ai_suggest_batch` command used by Review.
- Bulk deletion was not executed against the example's canonical CSV files.
  The handler uses the existing `delete_row` command and established
  `withUndoGroup` flow; confirmation, disabled state, and UI layout were
  inspected without mutating sample rows.
- The first native launch used the machine's default MSVC toolchain and failed
  because `link.exe` was unavailable. Relaunching with the repository-required
  GNU toolchain succeeded.

## Intentionally avoided

- Did not touch the other worktree's Vite server on port 1420.
- Removed `.lokate/history` files generated only by the live example-workspace
  smoke test; they can be regenerated by Lokate and were never tracked.
- Did not modify Formats behavior, AI payload anonymity, backend command
  contracts, or canonical workspace storage.
