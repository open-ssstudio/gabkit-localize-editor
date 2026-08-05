# External CSV Edit Session Handoff

## Location

- Branch: `codex/external-csv-edit-session`
- Worktree: `D:\Hexpion\lokate\.worktrees\codex-external-csv-edit-session`
- OpenSpec change: `external-csv-edit-session`

## Behavior

- Translation and Formats expose a neutral, active-table `Open CSV` action that opens only the configured source `table.path` through the OS association.
- Dirty rows require an explicit `Save & open`, `Discard & open`, or `Cancel` choice.
- One process-scoped session per workspace freezes the loaded workspace, blocks workspace mutations and switching, and survives frontend remounts.
- The top bar replaces its contextual action with the filename, read-only state, `Reopen CSV`, and explicit reload completion action.
- Completion performs a full workspace parse. Success replaces the cached session, clears undo/redo, restores valid UI context, and refreshes rows, references, validation, completions, change summaries, and AI drafts. Missing or invalid CSVs leave the frozen workspace and recovery controls active.
- Direct external changes remain ordinary CSV differences for Review/baseline classification; no Lokate backup or undo transaction is manufactured.

## Files And Areas

- `crates/lokate-desktop/src-tauri/src/lib.rs`: session store, commands, frozen reads, mutation guard coverage, reload/undo behavior, focused unit tests.
- `crates/lokate-desktop/src/App.svelte`: dirty-row decision, lock-aware commands and shortcuts, remount restore, selection-preserving refresh, recovery behavior.
- `crates/lokate-desktop/src/style.css` and `src/lib/components/Icon.svelte`: toolbar/status layout, compact behavior, semantic boundary, authored file icon.
- `docs/LOKATE_USAGE_GUIDE.md` and `system_design.md`: workflow and session model documentation.
- `openspec/changes/external-csv-edit-session/`: proposal, design, requirements, and completed checklist.

## Verification

- `cargo test -p lokate-core`: passed, 65 tests.
- `cargo check -p lokate-desktop`: passed.
- `cargo test -p lokate-desktop --lib --no-run`: passed; the desktop test target and new focused tests compile.
- `cargo test -p lokate-desktop --lib`: command was run, but the Windows loader exits before the Rust harness with `STATUS_ENTRYPOINT_NOT_FOUND`. The machine has unrelated Cloudflare `WebView2Loader.dll` and Unity `libwinpthread-1.dll` entries on PATH; prioritizing the local build and MinGW DLL directories did not resolve the host-level loader collision.
- `npm.cmd run build`: passed.
- Impeccable detector: no findings.
- `openspec.cmd validate external-csv-edit-session --strict`: passed.
- `rustfmt --edition 2021 --check crates/lokate-desktop/src-tauri/src/lib.rs`: passed. Workspace-wide rustfmt also reports two pre-existing formatting deltas in `lokate-core/src/changes.rs`, which were intentionally not changed.

## Visual Review

- Inspected the real Svelte workbench at 1280×720 and in a 620×700 compact frame with a long mixed CJK/RTL filename.
- The single top-bar hierarchy, semantic surface treatment, focusable recovery actions, filename ellipsis, and toolbar priority held at both sizes.
- One batched fix retained explicit read-only copy and adjacent error visibility at compact widths, adopted the 6px status boundary, and gave the completion action its full accessible label.
- One confirmation inspection found no remaining hierarchy, overflow, focus, contrast, or state issue. Temporary review files and preview processes were removed.

## Known Limitations

- A controlled native smoke test against the actual OS-default CSV editor was not automatable in this session. Opener failure is safe by construction because the lock is inserted only after `open_path` succeeds; missing-file reload recovery, frozen freshness, mutation rejection, and successful reload are covered by focused Rust tests (compiled but subject to the host test-loader issue above).
- External editors that retain exclusive file locks may cause reload to fail until the editor fully releases the CSV; the recovery session intentionally remains active in that case.
- The main checkout's unrelated uncommitted changes were not read into or modified by this worktree.
