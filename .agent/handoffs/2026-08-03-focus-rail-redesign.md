# Focus Rail Redesign Handoff

## Branch and scope

- Branch: `feature/improve-ui`
- OpenSpec change: `replace-desktop-visual-language`
- Scope: desktop information architecture and visual-system replacement only. Rust commands, workspace schemas, persistence APIs, localization data, and backend behavior were not changed.

## What changed

- Replaced the stacked global navigation with a unified top bar and adaptive Focus Rail.
- Added `FocusRail.svelte` with direct workflow destinations, role/workspace gating, issue/review badges, expandable Tools, accessible active/disclosure state, and remembered manual collapse.
- Reworked Strings and Formats around an on-demand table browser, dominant row/editor canvas, and Context drawer that docks, overlays, or becomes a bottom sheet by viewport width.
- Adapted Overview, Quality, Review, Tools, and Settings to the new shell without removing existing actions or commands.
- Preserved all existing themes; retained Lokate Studio and community themes and verified Modern light/dark essential text contrast.
- Added self-hosted Geist Variable for focal headings while preserving the compact operational body and monospace stacks.
- Updated the usage guide and recorded the shipped system in root `DESIGN.md` and `.impeccable/design.json`.
- Completed a component-wide Precision Workbench correction across forms, tables, the editor, Settings, Quality, Review, Tools, menus, dialogs, empty states, and compact layouts. The shipped grammar is flat at rest, uses hairline semantic dividers, 6px controls, a maximum 8px radius for enclosing surfaces, filled accent selections with contrast text, and shadows only for true overlap.
- Added `svelte.config.js` so `App.svelte` is analyzed with the correct Svelte project configuration, resolving the earlier false diagnostic while preserving application behavior.

## Main files

- `crates/lokate-desktop/src/lib/components/FocusRail.svelte`
- `crates/lokate-desktop/src/lib/components/Icon.svelte`
- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `crates/lokate-desktop/src/main.js`
- `crates/lokate-desktop/index.html`
- `crates/lokate-desktop/package.json`
- `crates/lokate-desktop/package-lock.json`
- `crates/lokate-desktop/svelte.config.js`
- `docs/LOKATE_USAGE_GUIDE.md`
- `openspec/changes/replace-desktop-visual-language/`
- `DESIGN.md`
- `.impeccable/design.json`

## Verification

- `npm.cmd run build` — passed after the component-wide Precision Workbench correction.
- `svelte-check --workspace .` — passed with 0 errors and 0 warnings after adding the missing project-level Svelte configuration.
- `cargo check -p lokate-desktop` — passed.
- Browser review — representative widths and themes were inspected before the final component-wide correction. The live browser connection later became unavailable because of its local URL policy, so no post-correction screenshots were recaptured and none are claimed here.
- Impeccable detector — the current bounded detector result is `[]`.
- Impeccable independent finish review — the component-wide follow-up findings were fixed; final verdict `APPROVED`, with runtime styles and design-system artifacts aligned.
- `openspec.cmd validate replace-desktop-visual-language --strict` — passed.
- `.impeccable/design.json` JSON parse — passed.
- `git diff --check` — passed (line-ending notices only).

## Known limits and follow-up

- The browser-only preview cannot execute Tauri folder dialogs or backend commands, so opened-workspace editing, generation, publishing, and quick-fix flows were not manually driven end-to-end in that preview. Their existing command handlers and data contracts were preserved, and both frontend production build and Rust desktop check pass.
- The repository was already substantially dirty. Existing changes in `.agent/`, `.gitignore`, `AGENTS.md`, `NotificationStack.svelte`, `openspec/config.yaml`, `PRODUCT.md`, and the separate `polish-desktop-application` change were intentionally left intact and were not reverted.
- No commit was created.
