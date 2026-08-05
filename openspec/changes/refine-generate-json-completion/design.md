## Context

The desktop shell currently places normal output generation inside the Workspace dropdown. The value composer already preloads the shared completion index, and the repository retains a tested `jsonCompletion.js` utility plus autocomplete presentation styles, but the composer is not connected to them.

## Goals / Non-Goals

**Goals:**

- Expose normal generation as a direct, green top-bar action for developers.
- Reconnect the existing JSON completion utility to editable value and argument fields in the key composer.
- Preserve input-layer gating, keyboard navigation, pointer selection, validation safeguards, and theme semantics.

**Non-Goals:**

- Change generation commands, generated files, validation rules, or workspace storage.
- Add completion for CSV references, aliases, JSON document editing, or unrelated settings fields.
- Replace the existing completion index or introduce a new dependency.

## Decisions

### Keep normal generation direct and the unsafe fallback contextual

The header will show one standalone `Generate` button for developer workspaces. It invokes the existing safe `generate(false)` path. `Generate despite errors` remains in the Workspace menu and only appears when validation errors exist.

Alternative considered: expose both generation actions in the top bar. Rejected because the unsafe fallback is exceptional and would compete with current-view primary actions.

### Reuse the existing JSON completion utility and overlay

The composer value textarea and Args fields will opt in through the existing data attribute contract. Each field owns an explicit input handler instead of depending on a window-level bubbled event. Segment-aware choices merge the shared completion index with path metadata from JSON files already loaded by the workspace, position the existing overlay near the active field, and apply a selected path through the tested utility.

Alternative considered: add a second composer-only fuzzy dropdown. Rejected because it would duplicate parsing, insertion, progressive branch selection, and keyboard behavior already present in `jsonCompletion.js`.

### Limit the activation surface to Edit Value and Args

The row-edit value textarea and format Args inputs will opt in. They share the same composer completion index and canonical reference syntax while leaving unrelated inline and settings editors unchanged.

Alternative considered: restore JSON completion globally to every free-text field that once used it. Rejected because that would expand the requested scope and increase regression risk.

### Render format-group arguments beside their inputs

Each Args row keeps its editable value on the left and exposes a semantic output on the right. The output uses the existing `resolve_preview` command with the active preview language, so JSON and CSV references display the same resolved value the workspace renderer will use. The current local value remains visible while resolution is in flight, stale responses cannot replace newer input, and native-resolution failures fall back to the existing local argument renderer instead of leaving the box blank.

### Use semantic success colors for Generate

The direct action will use the existing `--ok` and `--ok-soft` theme tokens with a strong readable foreground and focus treatment, so it remains green across supported themes without introducing hard-coded palette values.

## Risks / Trade-offs

- [The fixed completion overlay can collide with viewport edges] → Reuse the existing viewport-aware positioning logic that flips above the textarea when needed.
- [Global capture handlers can interfere with modal input] → Handle completion keys before normal input-layer gating and only when the event target matches the active opted-in textarea.
- [A direct Generate button can bypass error awareness] → Keep the existing `generate(false)` validation guard and leave the explicit force action in the Workspace menu.
- [Completion data can still be loading when typing begins] → Show the existing loading state and resynchronize the active target after the completion request resolves.

## Migration Plan

The completion source also falls back to scalar path metadata on the workspace JSON files already loaded by the app. Items are merged by kind and label so the fallback cannot duplicate results from the shared completion index.

No migration is required. The change ships as frontend wiring and styling and can be rolled back without modifying workspace or generated data.

## Open Questions

None.
