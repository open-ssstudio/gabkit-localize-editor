## 1. Audit and Visual Foundation

- [x] 1.1 Render and review representative overview, quality, settings, navigation-menu, empty, desktop, and compact states.
- [x] 1.2 Inventory shared visual tokens, repeated controls, navigation state, dialogs, forms, data surfaces, and responsive breakpoints.

## 2. Accessible Interaction Patterns

- [x] 2.1 Add a reusable local SVG icon component and replace repeated navigation-history text glyphs.
- [x] 2.2 Bind navigation, role, settings, tab, and listbox semantics directly to their existing visual state.
- [x] 2.3 Give every modal a visible referenced title/description and improve shared status, form, and keyboard-focus semantics without changing handlers.

## 3. Application-Wide Visual Polish

- [x] 3.1 Refine shared control, focus, surface, table, dialog, empty-state, and forced-colors rules through existing semantic tokens.
- [x] 3.2 Improve compact navigation, settings rails, toolbars, forms, data panes, and dialogs at the existing responsive breakpoints.
- [x] 3.3 Confirm refinements remain theme-safe in the default dark and supported light themes.

## 4. Documentation and Verification

- [x] 4.1 Document keyboard, reduced-motion, theme, and compact-window behavior in the desktop usage guide; confirm sample workspace data needs no update.
- [x] 4.2 Run `npm.cmd run build` in `crates/lokate-desktop`.
- [x] 4.3 Perform one bounded post-change desktop/compact visual pass and run the Impeccable detector once over changed frontend targets.
- [x] 4.4 Run `openspec.cmd validate polish-desktop-application --strict` and `git diff --check`.
