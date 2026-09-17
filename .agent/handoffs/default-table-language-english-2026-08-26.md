# Default Table Language to English

## Branch and Worktree

- Branch: `feature/update-single-link`
- Worktree: `D:\Hexpion\lokate - Copy`
- OpenSpec change: `default-table-language-english`

## What Changed

- Added an English-first table-language selector that recognizes English names and `en` locale codes.
- Newly activated tables now default to English instead of carrying the language manually selected in another table.
- Source-language and first-column fallbacks keep incomplete or non-English workspaces usable.
- Explicit navigation language requests remain authoritative, and workspace refreshes preserve a still-valid active selection.
- Updated the usage guide and added unit plus App-integration contract tests.

## Files and Areas Touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/lib/utils/tableLanguage.js`
- `crates/lokate-desktop/src/lib/utils/tableLanguage.test.js`
- `crates/lokate-desktop/src/lib/utils/tableLanguageUi.test.js`
- `docs/LOKATE_USAGE_GUIDE.md`
- `openspec/changes/default-table-language-english/`

## Verification

- `node --test src/lib/utils/*.test.js` — passed, 24 tests.
- `npm.cmd run build` — passed.
- `node .agents/skills/impeccable/scripts/detect.mjs --json crates/lokate-desktop/src/App.svelte` — passed with no findings.
- `git diff --check` — passed; Git emitted only existing LF-to-CRLF notices.
- `openspec validate default-table-language-english --strict` — passed.

## Risks and Skipped Checks

- No interactive Tauri smoke test was run; the selection helper, App integration points, and production compilation are covered by focused automated checks.
- English recognition supports the project's established language format and common `en`, `en-US`, and `en_GB` variants. Unrecognized labels fall back safely.

## Preserved Work

- Existing uncommitted `per-entry-link-opt-out` implementation and documentation changes were preserved and not reverted.
