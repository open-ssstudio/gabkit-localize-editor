## Context

The Focus Rail uses a native `details` element marked as a transient dropdown. A window click handler closes every such dropdown, and the rail derives the disclosure's open attribute from the active route. The desktop backend caches a loaded workspace session and normally refreshes it only when its lightweight dependency snapshot changes.

The shell also owns several unsaved frontend drafts. An explicit refresh must not silently overwrite them, and it must preserve the user's current working location wherever the refreshed data still contains it.

## Goals / Non-Goals

**Goals:**

- Give Tools independent, manually controlled disclosure state in expanded and collapsed rail layouts.
- Provide one compact refresh control whose scope follows the active view.
- Guarantee explicit refresh rereads canonical workspace files.
- Protect unsaved frontend work and preserve valid navigation state.

**Non-Goals:**

- Add background polling, file watching, automatic refresh, or a new keyboard shortcut.
- Change workspace formats, localization syntax, storage ownership, role permissions, or external CSV workflow.
- Redesign the top bar or Focus Rail.

## Decisions

### Treat Tools as persistent navigation, not a transient dropdown

The Tools `details` element will own a component-local `open` state, start closed, and be excluded from the global `data-dropdown` behavior. Outside clicks and route changes will not modify it. Its summary remains the mouse/touch toggle, and Escape closes it and restores focus to the summary.

Keeping Tools in the global dropdown group was rejected because special-casing only the outside-click handler would still allow other dropdown toggles and generic floating-panel cleanup to close it.

### Use one contextual refresh button

The top bar will render one icon button immediately after workspace identity. Translation and Formats refresh the selected table; all other views refresh the workspace. The accessible label and tooltip will name the current scope.

A split menu and two separate buttons were rejected because the user selected a single contextual control and the top bar already has limited compact-width space.

### Force backend session reconstruction

The Tauri backend will expose separate `refresh_table` and `refresh_workspace` commands. Both reject a frozen external-CSV session, load canonical files into a fresh session, atomically replace the cached workspace session after the load succeeds, and preserve the independent undo session. Table refresh returns fresh row summaries; workspace refresh returns the existing `OpenWorkspaceResult` shape.

Reusing `list_rows` and `open_workspace` alone was rejected because their automatic freshness check is timestamp/size based and is not an unconditional user-requested reload.

### Confirm only when refresh can discard local drafts

Pure helpers will select the contextual scope and return labels for dirty state affected by that scope. Table refresh checks unsaved row and workflow fields for the selected table. Workspace refresh checks every in-memory editor. A confirmation dialog appears only when the affected dirty set is non-empty.

Immediate discard was rejected because it risks data loss. Disabling refresh was rejected because it prevents the user from intentionally abandoning stale drafts.

### Preserve working context

Table refresh keeps the selected key if it still exists and reloads its detail; otherwise it clears the row selection. Workspace refresh preserves tab, role, filters, language, table, row, JSON file, sprite, and style selection when each still exists, while invalidating derived frontend catalogs and reloading the active view.

## Risks / Trade-offs

- [A table refresh reconstructs the full backend workspace session] → Keep the frontend update scoped to the active table; this is the narrowest safe operation supported by the current immutable workspace model.
- [Refresh can fail while rebuilding the backend session] → Keep the previous cached session and frontend state intact, report the parse/load error, and allow the next refresh to retry.
- [Persistent collapsed-rail flyout can cover content] → Keep explicit summary and Escape dismissal, focus styling, and the established flyout dimensions.
- [Existing Unity sprite work touches the Tauri command file] → Add the new command and tests without rewriting or reverting adjacent sprite changes.

## Migration Plan

No data migration is required. The change can be rolled back by removing the two commands and restoring the prior shell handlers; canonical workspace data is never rewritten by refresh.

## Open Questions

None.
