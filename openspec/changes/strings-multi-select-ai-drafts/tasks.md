## 1. Selection State and Interaction

- [x] 1.1 Add table-scoped row selection state, visible-row select-all/mixed
  state, range selection, and selection reconciliation on reload/navigation.
- [x] 1.2 Add accessible Windows-style row selection and a toolbar select-all
  checkbox that distinguish selected rows from the active inspected row.
- [x] 1.3 Add missing-localization and changed-this-session filters that compose
  with search and visible-row selection, including Undo-aware session metadata.
- [x] 1.4 Add reversible pointer-drag selection from row surfaces across visible
  rows without changing ordinary click, double-click, or keyboard behavior.
- [x] 1.5 Add plain-click replacement, Ctrl/Cmd toggling, Shift range selection,
  and Ctrl/Cmd+Shift additive ranges using the filtered visible row order.

## 2. Bulk Workspace Actions

- [x] 2.1 Replace Translation details with a responsive bulk workspace at two
  selected rows, including selected-row summary and clear-selection controls.
- [x] 2.2 Add model, one-language/all-languages scope, computed cell count,
  representative context preview, and batch draft generation using existing AI
  commands.
- [x] 2.3 Add count-specific confirmation, undo grouping, partial-failure
  handling, and selection cleanup for bulk deletion.

## 3. Documentation and Verification

- [x] 3.1 Update the desktop usage guide for Strings multi-select, bulk AI draft
  generation, review, and deletion; confirm no sample-workspace update is
  required.
- [x] 3.2 Run `npm.cmd run build` in `crates/lokate-desktop`, the Impeccable
  detector once over changed frontend targets, `git diff --check`, and
  `openspec.cmd validate strings-multi-select-ai-drafts --strict`.
- [x] 3.3 Relaunch Lokate and perform one bounded visual/interaction pass over
  Strings single-select, Strings multi-select, Formats, Changes, and one
  additional impacted navigation tab at desktop and compact widths; apply at
  most one batched correction pass and confirm once.
- [x] 3.4 Write a unique `.agent/handoffs/` implementation handoff with branch,
  files, commands, results, risks, and intentionally avoided changes.
