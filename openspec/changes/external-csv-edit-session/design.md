## Context

Lokate keeps CSV files canonical but caches a loaded workspace and automatically refreshes it when dependency metadata changes. The Translation and Formats views share one Svelte workbench and expose configured source paths, while a backend command can only reveal a source in the file explorer. External editing therefore needs coordination across the Tauri command layer, session freshness policy, undo safety, global mutation controls, and the shared workbench UI.

## Goals / Non-Goals

**Goals:**

- Open the active Translation or Formats source CSV in its OS-associated editor.
- Freeze Lokate on a stable read-only snapshot until explicit completion.
- Prevent frontend and backend workspace mutations during the external session.
- Reload all CSV-dependent state safely while preserving useful navigation context.
- Give malformed or missing CSVs an actionable recovery path.

**Non-Goals:**

- Detect document closure through process or file-lock heuristics.
- Watch or reload intermediate saves.
- Open generated output CSVs or resource tables.
- Add editor configuration, CSV import/export, schema changes, or migrations.
- Make externally owned writes undoable through Lokate.

## Decisions

### Keep the external-edit lock in the desktop workspace session store

`WorkspaceSessionStore` gains an `external_csv_edits` map keyed by normalized workspace root. A session records the configured table key and canonical relative path. The backend is authoritative so a command-palette shortcut or stale frontend cannot bypass the lock. A frontend-only flag was rejected because direct Tauri invocations and missed disabled states could still mutate the workspace.

### Freeze reads and guard writes

While a workspace is locked, `with_workspace` returns its existing loaded session without comparing disk freshness. A shared `ensure_workspace_writable` guard is applied to commands that mutate canonical files, derived outputs, local/tracked workspace metadata, workflow data, AI drafts, or undo history. Read-only commands continue to operate on the frozen session. Live watching was rejected because spreadsheet editors can expose partial saves and because it contradicts explicit completion.

### Use explicit completion instead of process tracking

The OS opener launches the configured `table.path`. The top bar remains in external-edit mode until the user selects `I closed the CSV — Reload`. Default CSV applications frequently reuse an existing process, so child-process exit is not a reliable document-close signal. Focus-based detection was rejected because users may alt-tab while the CSV remains open.

### Force a full workspace reload on completion

Completion bypasses the frozen read path, reparses the workspace into a replacement session, clears undo/redo state, and only then releases the lock. A full reload is intentional because one CSV can back multiple aliases and can affect validation, references, staleness, and completion indexes. If parsing fails, the old session and lock remain available for read-only recovery.

### Keep the workflow inside the existing workbench hierarchy

The shared toolbar receives one secondary `Open CSV` action for the active table. During a session, the top bar replaces its contextual primary action with a compact file/status/action group rather than adding another global row. Dirty row state is resolved before launch through Save, Discard, or Cancel. No command-palette or table-list launch action is added.

## Risks / Trade-offs

- [The user confirms closure but leaves the editor open] → Use explicit copy and treat confirmation as the workflow contract; Lokate cannot reliably inspect document lifetime.
- [A broad mutation command is missed] → Centralize backend guards and add a source-level test/list covering every Tauri mutation command, with frontend disabling as defense in depth.
- [External edits invalidate older undo transactions] → Clear undo/redo after successful reload and explain that direct CSV edits remain visible in Review.
- [Reload fails after destructive external changes] → Preserve the last loaded read-only session, keep the lock, show the parse error, and provide Reopen and Try reload actions.
- [Long paths crowd the top bar] → Truncate only the visual filename/path while preserving accessible text and keeping recovery actions visible at compact widths.

## Migration Plan

Ship as a desktop feature with process-scoped state and no data migration. Rollback removes the commands, session map, and frontend controls; canonical workspace files remain unchanged.

## Open Questions

None.
