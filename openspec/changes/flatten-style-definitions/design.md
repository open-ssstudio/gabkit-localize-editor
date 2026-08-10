## Context

`Workspace.styles`, the Tauri payload, and the desktop state currently use a nested map keyed first by a theme name and then by a style name. Generation and most preview paths always select the legacy default wrapper, while the style editor exposes the otherwise unused theme level. Canonical workspace data remains `style.json`.

## Goals / Non-Goals

**Goals:**

- Make style names the top-level keys in the in-memory and on-disk model.
- Remove style-theme concepts from generation and desktop interactions.
- Avoid stranding existing workspaces that contain one legacy wrapper.
- Normalize future saves to the flat canonical format.

**Non-Goals:**

- Change the desktop application's appearance themes.
- Change rich-text tag syntax or the fields supported by a style entry.
- Support choosing among multiple style collections at runtime.

## Decisions

### Use a flat style map throughout the application

`Workspace.styles` and the `save_styles` command will use `BTreeMap<String, StyleEntry>`. Generation, previews, reference navigation, command entries, and editing actions will identify a style by name only.

Alternative: retain the nested type internally and hide themes only in the UI. Rejected because it leaves the accidental abstraction and hard-coded default lookup in core behavior.

### Load a legacy single wrapper by shape

The workspace loader will parse `style.json` as JSON and recognize either a flat map of style-entry objects or one legacy wrapper whose children are style-entry objects. The compatibility path is based on shape rather than a reserved theme name. More than one wrapper is rejected as invalid.

Alternative: special-case the misspelled wrapper name. Rejected because the goal is to remove it as a product concept and because shape-based migration also handles equivalent historical names.

Alternative: reject every legacy file. Rejected because a safe one-wrapper migration is unambiguous and avoids unnecessary workspace breakage.

### Normalize only on an explicit style save

Loading does not mutate canonical workspace files. The desktop editor sends the flat map to `save_styles`, so the next user-initiated save writes the canonical flat representation and records the existing backup and undo transaction.

Alternative: rewrite `style.json` during workspace load. Rejected because opening a workspace must remain read-only with respect to canonical project data.

## Risks / Trade-offs

- [An object with unrelated nested keys could resemble a legacy wrapper] → Validate that every child is a style entry containing only supported fields before accepting it.
- [A project intentionally using multiple wrappers will stop loading] → Report an actionable format error and document the single-collection format.
- [Frontend references could retain stale theme-qualified identifiers] → Remove theme fields and parameters together, then verify the legacy wrapper identifier is gone.

## Migration Plan

1. Deploy the loader with flat canonical parsing and single-wrapper compatibility.
2. Update bundled examples and documentation to flat `style.json` files.
3. When a legacy workspace saves Styles, write the flat map through the existing backup and undo flow.
4. Rollback remains possible through the generated backup or undo transaction; older Lokate versions would require restoring a wrapper around the flat map.

## Open Questions

None.
