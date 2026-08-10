# Style Data View Handoff

## Branch / Worktree

- Branch: `main`
- Worktree: `D:\Hexpion\lokate`
- OpenSpec change: `add-style-data-view`

## What Changed

- Added a dedicated **Style data** tool beside JSON data in the Focus Rail and command palette.
- Added a searchable style index and focused definition editor with live preview, color, size, font flags, custom opening/closing markup, creation, deletion, discard, and save actions.
- Routed `Ctrl/Cmd+F`, `Ctrl/Cmd+S`, navigation history, command results, and inline style references through the new tool.
- Removed the duplicate Styles category from Settings while preserving the existing flat `state.styles` model and `save_styles` persistence path.
- Added compact responsive behavior that stacks the index and editor with independent scrolling.
- Updated the usage and AI workflow documentation.
- Recorded the durable structured-data browse/edit and compact stacking pattern in the existing design guide.

## Files / Areas Touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/lib/components/FocusRail.svelte`
- `crates/lokate-desktop/src/lib/components/Icon.svelte`
- `crates/lokate-desktop/src/style.css`
- `docs/LOKATE_USAGE_GUIDE.md`
- `task/AI_LOCALIZATION_WORKFLOW.md`
- `DESIGN.md`
- `openspec/changes/add-style-data-view/`

## Verification

- `npm.cmd run build` in `crates/lokate-desktop` — passed.
- `cargo check -p lokate-desktop` — passed.
- `cargo test -p lokate-core` — passed, 69 tests.
- Impeccable detector on the changed frontend targets — passed with no reported findings.
- Desktop (1440 × 900) and compact (700 × 900) browser captures inspected; no horizontal overflow, and the compact editor scrolls within the available workbench height.
- `openspec.cmd validate add-style-data-view --strict` — passed.
- Production build retains the existing `db507d32` direction contract marker.
- Fresh Impeccable finish review — passed with no material issues.

## Risks / Follow-up

- Browser visual QA used a temporary static harness with the production CSS because browser-only preview cannot open a Tauri workspace. The harness was removed after captures.
- Style persistence continues to use the existing full-collection save and backup behavior; no backend schema or migration was added for this view.

## Existing Changes Avoided

- Did not alter the user's existing `example/6p08/format/ItemFormat.csv` changes.
- Did not alter the existing untracked git-conflicts handoff, `.worktrees/`, or `example/6p05/.lokate/history/` content.
