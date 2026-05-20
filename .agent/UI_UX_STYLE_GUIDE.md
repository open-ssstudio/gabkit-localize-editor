# Lokate UI/UX Style Guide For Agents

Use this guide before changing `crates/lokate-desktop` UI. Lokate is a dense
desktop production tool, so the interface should feel compact, readable,
high-contrast, and tactile.

## Visual Language

- Preserve the fake-3D treatment on every actionable or hoverable surface:
  buttons, nav items, tabs, menu items, list rows, cards that act like buttons,
  cells, links, rich sprite controls, and clickable syntax badges.
- Use the shared semantic CSS tokens in `style.css` instead of hard-coded
  colors for new UI. Prefer `--action-*`, `--stroke-*`, `--focus-*`,
  `--density-*`, status tokens, and existing surface/text tokens.
- Keep strokes visible. Passive containers use quieter strokes; actionable
  surfaces use stronger borders plus raised, hover, pressed, and focus states.
- Keep all theme IDs compatible. New visual work should inherit from the shared
  token layer rather than adding one-off theme-specific rules.
- Avoid a uniformly bold UI. Use medium weights for controls and list rows;
  reserve heavier emphasis for headings, active states, metrics, badges, and
  labels that genuinely need to stand out.

## Layout And Density

- Default to compact desktop-tool spacing: small panels, short controls, dense
  but readable rows.
- Lists should have visible gutters between items. Do not make rows touch unless
  the design is a true spreadsheet/grid.
- When making something denser, reduce padding before reducing font size.
  Normal UI text should stay readable at roughly the current 11-13px scale.
- Avoid layout shift on hover. Raised effects should use the existing transform
  and shadow language without changing element dimensions.
- For fixed-format grids, define stable widths/heights and update any matching
  virtualization constants when row height changes.

## Interaction States

- Every actionable element needs default, hover, active/pressed, disabled, and
  focus-visible states.
- Active/selected states must remain visually distinct after hover. Preserve
  semantic status colors for warning, danger, stale, AI-selected, draft, and
  selected cells.
- Keyboard focus must be obvious. Use the shared focus ring; do not rely on
  color-only changes.
- Passive mouse hover must not change keyboard active selection behavior in
  scrollable lists or modal result panes.

## Content And Components

- Prefer existing Svelte/CSS patterns before introducing new component styles.
- Keep copy short and operational. This is an app surface, not a landing page.
- Use cards only for repeated items, modals, or framed tools. Do not nest cards
  inside cards.
- Make dense data views scannable with clear column widths, sticky headers when
  useful, and enough spacing between repeated rows or cells.

## Verification

- Run `npm.cmd run build` after visual changes.
- Use a browser preview or Tauri app for visual QA when possible. Check Home,
  Editor, Changes, JSON/Sprites, References, Validation, Settings, command
  palette, menus, modals, and toasts.
- Verify narrow widths for wrapping/overflow, keyboard focus visibility, and
  hover/press states on dense lists and grids.
