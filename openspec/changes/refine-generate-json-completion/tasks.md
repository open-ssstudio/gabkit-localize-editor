## 1. Direct Generation Action

- [x] 1.1 Move normal developer generation from the Workspace menu to a standalone top-bar button labeled `Generate` while retaining the generate-despite-errors fallback in the menu.
- [x] 1.2 Style the direct Generate action with semantic success tokens and verify disabled, focus, compact-window, developer, and translator states.

## 2. Edit Value JSON Completion

- [x] 2.1 Reconnect the tested JSON completion utility, completion state, input-layer handlers, and viewport-aware overlay in the desktop shell.
- [x] 2.2 Opt the Edit Value textarea into JSON completion with keyboard, pointer, loading, empty, insertion, dismissal, and active-option scrolling behavior.
- [x] 2.3 Opt Args group inputs into the same JSON completion behavior and provide accessible input names and listbox relationships.
- [x] 2.4 Drive Args completion from its own input/focus events and fall back to scalar paths from the JSON files already loaded in the workspace.
- [x] 2.5 Keep the completion listbox above the Edit Value modal backdrop and cover the stacking contract with a focused regression test.
- [x] 2.6 Resolve each format-group Args value into its adjacent rendered output for the active preview language, with stale-response protection and a safe fallback.

## 3. Documentation and Verification

- [x] 3.1 Update the desktop usage guide for the direct Generate action and Edit Value JSON completion; confirm no sample-workspace data changes are required.
- [x] 3.2 Run the focused JSON completion tests, including the loaded-file regression case, and the desktop frontend production build.
- [x] 3.3 Perform one bounded desktop and compact visual/interaction pass, then run the Impeccable detector once over the changed frontend targets.
- [x] 3.4 Run `openspec.cmd validate refine-generate-json-completion --strict` and `git diff --check`.
