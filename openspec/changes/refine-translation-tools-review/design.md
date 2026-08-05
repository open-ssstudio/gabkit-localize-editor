## Context

Translation and Formats already share one Svelte branch and the same three-pane workbench, but Formats adds a separate purpose header and the shared row toolbar changes order at different breakpoints. The create-key composer exposes an optional internal ID beside the user-facing key. Review uses a fixed-height virtualized grid, so expanding long values in place would invalidate its constant-row-height calculations.

The work is frontend-only. CSV files remain canonical, existing Tauri commands continue to receive the same payload shape, and keyboard/input-layer behavior must remain intact.

## Goals / Non-Goals

**Goals:**

- Make Translation the first item inside Tools and use one stable label.
- Give Translation and Formats one identical table/count/search-first toolbar grammar at all supported widths.
- Keep create-key identity focused on table and key while preserving backend compatibility with an empty optional ID.
- Reduce the visual gap between the Rendered label and its preview in the composer.
- Keep Review rows dense while making every displayed value selectable and every complete value available in a readable overlay.

**Non-Goals:**

- Change CSV schemas, generated IDs, Tauri commands, or localization semantics.
- Replace the fixed-height Review virtualization model.
- Redesign unrelated tool headers, editor context, or Review filtering.

## Decisions

### Put Translation inside the existing Tools disclosure

The `editor` route becomes the first tool route and the rail label becomes `Translation`. This reuses the current Tools disclosure and collapsed flyout behavior. Keeping a duplicate primary destination was rejected because it would weaken the requested hierarchy and create two active-state owners.

### Use one shared toolbar structure for Translation and Formats

The Formats-only purpose header is removed. Both tools keep table/group selector, entry count, and search in the same order. Translation follows with language and create controls; Formats omits the language selector because its rows are language-independent and closes the remaining controls into a compact responsive toolbar. A reserved empty language slot was rejected because it adds visual weight without changing format behavior.

### Hide optional ID presentation without changing command contracts

Create mode shows Table and Key only. `newId` remains initialized and the existing create command continues to send it as an empty optional string. Removing the ID from Rust or the CSV writer was rejected as an unnecessary data-model change.

### Preserve fixed Review row height and reveal full content in an overlay

Cell previews stay clipped to maintain scan density and the virtualizer's `112px` row contract. Preview text itself becomes selectable without triggering cell-selection gestures, and an explicit `View full text` action opens a modal containing complete before/current/draft values in selectable, scrollable text blocks plus a copy-all action. Inline row expansion was rejected because variable heights would desynchronize the virtual window and scroll offsets; browser tooltips were rejected because they are hard to scan, inaccessible to touch, and do not support reliable selection.

### Treat the long-text overlay as a top input layer

The overlay participates in the existing input-layer priority and Escape-close handling. This prevents covered Review cells and global shortcuts from responding while the dialog is open.

## Risks / Trade-offs

- [Translation is no longer a one-click primary rail destination] → Keep Tools automatically open while Translation is active and place Translation first in its list.
- [Removing the Formats purpose header reduces explanatory copy] → Preserve clear labels and action names in the shared toolbar; no workflow capability is lost.
- [Selectable text inside an otherwise selectable cell creates competing pointer gestures] → Stop pointer/click propagation only on the text and full-text action, leaving the rest of the cell's selection behavior unchanged.
- [A modal adds one action for complete reading] → Keep visible previews dense and make the action available from every cell, including unchanged values.

## Migration Plan

Ship as a frontend update with no data migration. Rollback consists of reverting the three frontend files; workspace data remains untouched.

## Open Questions

None.
