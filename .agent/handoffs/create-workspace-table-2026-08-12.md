# Create Workspace Table Handoff

- Branch/worktree: current checkout (no branch change requested).
- OpenSpec change: `create-workspace-table`.
- Added a safe `lokate-core` table-creation API that validates table keys, paths, optional style/link metadata, creates canonical translator/format CSV headers, snapshots and preserves `loc.json`, and removes a new CSV if configuration persistence fails.
- Added the write-lock-aware Tauri `create_table` command returning the refreshed workspace and created-table metadata.
- Added the developer-only table-browser footer action, accessible common/advanced creation dialog, editable conventional path suggestions, immediate destination navigation, new-table selection, and first-row composer activation.
- Polished the creation dialog with destination cards, clearer common-field hierarchy, an explicit CSV + `loc.json` outcome preview, a persistent destination-aware action, and compact-window reflow. Removed legacy `keyword` and `stylize` controls from Advanced and from the frontend command payload while preserving core/config compatibility.
- Made generated output an explicit opt-in switch: its suggested editable path is revealed only when enabled, and disabled output is omitted from the command request and `loc.json`.
- Simplified Generated output to a small left-aligned switch without a surrounding button surface, made the modal close action a borderless icon, and separated canonical creation errors from post-create activation errors so successful writes are never reported as “Table not created.”
- Fixed the reported line-1/column-1 creation failure by applying the workspace loader's UTF-8 BOM handling to `loc.json` mutation, with a regression test for a BOM-prefixed configuration and contextual parse errors for genuinely invalid JSON.
- Updated `docs/LOKATE_USAGE_GUIDE.md` with the in-app creation workflow and manual-configuration boundary.
- Recorded the reusable common-first protected configuration dialog rule in `DESIGN.md`; the existing stale sidecar was intentionally left untouched.
- Verification passed: `cargo test -p lokate-core`, `cargo check -p lokate-desktop`, `npm.cmd run build`, `openspec.cmd validate create-workspace-table --strict`, `git diff --check`, Impeccable detector, desktop/compact captures, and independent finish review (`ship`, no material findings).
- Final visual QA captures: `new-table-polished-desktop.png` and `new-table-polished-compact.png` under the session visualization directory.
- Known risk: browser-only preview cannot invoke Tauri filesystem commands; the mutation contract is covered by core tests and desktop compilation. A packaged-app manual smoke test remains useful before release.
- Existing unrelated files were not intentionally changed.
