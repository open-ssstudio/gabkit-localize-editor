# Refine Generate and JSON Completion Handoff

## Branch / Worktree

- Branch: `codex/refine-generate-json-completion`
- Worktree: `D:\Hexpion\lokate\.worktrees\codex-refine-generate-json-completion`
- OpenSpec change: `refine-generate-json-completion`

## What Changed

- Moved normal developer output generation out of the Workspace dropdown into a standalone green `Generate` top-bar action.
- Kept `Generate despite errors` in the Workspace menu as an explicit exceptional path.
- Reconnected the existing tested JSON completion utility to Edit Value textareas and Args group inputs, including explicit per-field input/focus handling, loading and empty states, viewport-aware placement, Arrow/Enter/Tab/Escape behavior, pointer selection, and canonical bracketed insertion.
- Merged the backend completion index with scalar path metadata from JSON files already loaded in the workspace, so `json.` suggestions remain available if the shared index has not produced JSON entries yet.
- Polished the suggestion surface with clearer path context, result counts, branch/value labels, softer overlay depth, and compact keyboard guidance.
- Fixed the actual visibility defect: the Edit Value backdrop uses layer 200, so the completion popup now uses layer 240 instead of being hidden underneath it. Added a stacking regression test and verified the rendered popup at desktop and 520px compact widths.
- Connected each format-group Args row's right-hand output to the native preview resolver, so it now renders the left-hand value for the active preview language instead of echoing the raw reference. Stale async responses are ignored and the output keeps a local fallback while resolution is in flight or unavailable.
- Updated the usage guide and added the complete OpenSpec proposal, design, capability spec, and task checklist.

## Files / Areas Touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `crates/lokate-desktop/src/lib/utils/jsonCompletion.js`
- `crates/lokate-desktop/src/lib/utils/jsonCompletion.test.js`
- `crates/lokate-desktop/src/lib/utils/jsonCompletionLayer.test.js`
- `docs/LOKATE_USAGE_GUIDE.md`
- `openspec/changes/refine-generate-json-completion/`

No sample-workspace data changes were required.

## Verification

- `node --test src/lib/utils/jsonCompletion.test.js src/lib/utils/jsonCompletionLayer.test.js` — passed, 7/7 tests, including suggestions built from already-loaded JSON files and the popup/modal stacking contract.
- `npm.cmd run build` — passed, 128 modules transformed, no Svelte warnings.
- Actual `App.svelte` harness smoke test — opened Formats → Edit Value, typed `json.` in an Args field, confirmed the loaded JSON file suggestion was visually painted above the modal at 1280px and 520px widths, and confirmed Enter advanced the value to `[json.item_const.` with the next segment suggestions. A follow-up real-flow pass entered `[json.item_const.items.sword.name]` in the left Args box and confirmed the right semantic output updated to `Iron Sword`.
- `cargo build -p lokate-desktop` — passed after removing stale package build artifacts; rebuilt the worktree debug executable with current frontend assets.
- `node .agents/skills/impeccable/scripts/detect.mjs --json crates/lokate-desktop/src/App.svelte crates/lokate-desktop/src/style.css` — passed with no findings.
- `openspec.cmd validate refine-generate-json-completion --strict` — passed.
- `git diff --check` — passed.

## Risks / Skipped Checks

- The UI interaction smoke test used the real Svelte app with temporary mocked Tauri responses because the browser surface cannot invoke native commands. The temporary harness was removed after verification.
- No Rust unit-test suite was run because the change is frontend-only and does not modify Tauri commands or data contracts; the native Rust target compiled successfully.

## Preserved Changes

- The unrelated existing change in `crates/lokate-desktop/src-tauri/Cargo.toml` was not modified.
