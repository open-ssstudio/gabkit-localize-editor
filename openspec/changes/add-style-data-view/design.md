## Context

The style editor currently renders every style as a card under Settings. The recently flattened style model gives each style a unique workspace-wide name, so it can support the same index-and-detail interaction used by JSON data without a theme selector or additional backend state. Lokate's established visual system favors a dominant decision canvas, precise dividers, searchable indexes, and one primary action.

## Goals / Non-Goals

**Goals:**

- Make style data a discoverable first-class workspace tool.
- Keep one selected style in a focused editor with immediate preview.
- Preserve command-palette, inline-reference, keyboard search/save, undo, and workspace-write-lock behavior.
- Keep the view usable when narrow by stacking the index above the editor.

**Non-Goals:**

- Add style themes, raw JSON editing, or a new persistence command.
- Change rich-text syntax, style validation, or the canonical `style.json` schema.
- Redesign unrelated Settings or structured-data views.

## Decisions

### Use a searchable index and focused editor

The view will reuse the JSON tool's `tool-header`, `asset-layout`, searchable sidebar, active row, work heading, and empty-state grammar. The right pane edits only the selected style and contains a live preview plus labeled controls for `color`, `size`, `style`, `start`, and `end`.

Alternative: move the existing all-style card grid unchanged. Rejected because it scales poorly and does not match the user's request for JSON-like data navigation.

Alternative: expose `style.json` as raw JSON. Rejected because the existing structured controls prevent malformed entries and provide a live rendering preview.

### Keep one primary save action

The tool header owns **Save changes** and its saved/unsaved status. **New style** stays secondary in the sidebar heading, while delete is a danger action in the selected definition's overflow menu.

Alternative: place save controls on every style. Rejected because styles are saved as one canonical file and per-row save affordances would imply false persistence boundaries.

### Move, rather than duplicate, the editor

Settings will no longer list Styles. Style command results and inline style references navigate to `tab = 'styles'`, record the style name in navigation history, and reveal the active index item.

Alternative: keep a Settings shortcut to the same content. Rejected because two ownership locations add ambiguity; the Focus Rail and command palette already provide access.

### Preserve frontend-only scope

The new view will continue mutating the flat `state.styles` map and calling the existing `save_styles` Tauri command. No backend change is required.

## Risks / Trade-offs

- [Long style names or markup can overflow the compact view] → Use an internally scrolling index, wrapping operational text, and a stacked layout below the established compact breakpoint.
- [Deleting the selected style can leave an empty editor] → Select the nearest remaining style after deletion or show the explicit empty state.
- [Style references can open before selection exists] → Resolve by style name after switching tabs and scroll the active index row into view with `block: 'nearest'`.

## Migration Plan

No data migration is needed. The change is frontend-only and can be rolled back without affecting saved `style.json` files.

## Open Questions

None.
