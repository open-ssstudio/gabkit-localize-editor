## Context

`loc.json` registers translator and format CSVs through `FileMetadata`. The desktop already reloads mutated workspaces through a managed session and has an accessible row composer, but it has no operation that creates a table source file and its matching configuration together.

## Goals / Non-Goals

**Goals:**

- Create only new workspace-relative CSV files with the correct header.
- Preserve existing and unknown `loc.json` fields while appending one new entry.
- Reject conflicting, unsafe, or semantically invalid configuration before writing.
- Keep the modal usable with keyboard, themes, compact windows, and write locks.
- Activate the new table and reuse the existing row composer after success.

**Non-Goals:**

- Registering, importing, or overwriting an existing CSV.
- Editing or deleting table registrations.
- Generating the configured final output during table creation.
- Adding table creation to the undo stack.

## Decisions

### Keep canonical mutation in `lokate-core`

The core crate owns request validation, CSV serialization, `loc.json` mutation, snapshotting, and rollback. Tauri only enforces session write availability, invokes the core operation, refreshes the session, and returns the normal workspace state.

### Preserve configuration through JSON values

The operation reads `loc.json` as an array of JSON values and appends a newly constructed object containing only selected fields. This preserves unknown fields and avoids expanding existing entries with empty defaults.

### Commit the new CSV before the atomic configuration replacement

Both byte payloads are prepared and validated before writing. The source CSV is created only when its target does not exist, then `loc.json` is atomically replaced after its previous contents are snapshotted. If the configuration write fails, the newly created CSV is removed so a failed command does not leave an unregistered source file.

### Extend the existing workbench interaction

The table browser gains a fixed footer action below its scrollable contents. One modal uses a table-type selector preselected from the current tab, common fields, and optional advanced settings. Paths are suggested from the key until the user edits them. Success reuses workspace refresh, tab navigation, table selection, and the existing New string/New format composer.

## Risks / Trade-offs

- [Two filesystem files cannot be replaced in one atomic operation] -> Prepare both payloads first, never overwrite a CSV, snapshot `loc.json`, and remove the new CSV if configuration replacement fails.
- [Reformatting `loc.json` can create noisy diffs] -> Preserve values and unknown fields, append at the end, and use the repository's established pretty JSON writer.
- [Optional settings can overwhelm common creation] -> Keep key, paths, and type visible; place style and normalized link metadata behind Advanced. Existing legacy metadata remains supported by the core loader but is not offered in the creation dialog.
- [A source path could escape the workspace] -> Reject absolute paths, parent traversal, non-normal components, and non-CSV extensions in the core layer.

## Migration Plan

Ship as an additive command and UI. Existing workspaces load unchanged. Rollback removes the command and UI; tables already created remain ordinary canonical workspace files.

## Open Questions

None.
