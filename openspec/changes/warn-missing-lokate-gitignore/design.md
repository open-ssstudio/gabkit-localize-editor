## Context

Workspace activation already passes through `lokate-core`, the Tauri `open_workspace` result, and the shared Svelte `activateWorkspace` path. Internal refreshes reuse the same backend result but must not repeatedly interrupt users. The current notification stack contains transient click-to-dismiss toasts only.

## Goals / Non-Goals

**Goals:**

- Evaluate only `.lokate/.gitignore` with Git-compatible pattern and negation semantics.
- Protect machine-local Lokate state without hiding tracked history, releases, glossary, context, or drafts.
- Keep inspection and notification failures from blocking workspace access.
- Present a persistent, accessible, non-modal warning with explicit dismissal.

**Non-Goals:**

- Reading workspace-root, repository, global, or Git-internal ignore sources.
- Updating, merging, overwriting, or committing an existing `.lokate/.gitignore`.
- Warning during undo, redo, external-edit reload, or other internal refreshes.

## Decisions

### Keep policy inspection in `lokate-core`

The core crate owns the canonical split between tracked and local `.lokate` state. It will expose a read-only inspector backed by `ignore::gitignore::GitignoreBuilder`, using representative paths to evaluate directory rules, wildcard rules, and negations without requiring a Git installation.

Alternative considered: invoke `git check-ignore`. Rejected because Git may not be installed and that command would also merge ignore sources outside the requested `.lokate/.gitignore` scope.

### Return a warning instead of failing workspace load

Missing, incomplete, malformed, and unreadable files become structured warning reasons. Workspace initialization continues and the warning includes the canonical corrective content. This keeps repository hygiene guidance separate from canonical workspace validity.

### Seed new starter workspaces from the canonical policy

Starter creation writes the same exported canonical content into the staging workspace before validation and publication. This avoids duplicated policy text, keeps creation atomic, and ensures the immediately activated starter is compliant without changing any existing workspace.

### Preserve explicit-activation semantics in the frontend

The backend attaches the current warning to every open result, but only `activateWorkspace` replaces the visible notice. Existing refresh handlers ignore the field, preventing repeated alerts while still rechecking on the next explicit open.

### Add a dedicated persistent notice to the shared stack

The notification stack accepts one separate persistent notice alongside ordinary transient notifications. It uses an explicit OK button, code-safe wrapping, warning semantics, and no timeout or whole-card dismissal. For `missing_file`, OK invokes a dedicated create-new command, shows a busy state, and closes only after success. For incomplete or unreadable existing files, OK remains dismissal-only. Keeping it separate prevents ordinary toast capacity limits from evicting it.

### Create missing files without overwriting races

The core creation helper creates `.lokate` if needed and opens `.gitignore` with create-new semantics before writing the canonical content. If the file appears after inspection, creation fails and preserves it. The desktop keeps the notice open and reports the actionable error instead of treating the race as success.

## Risks / Trade-offs

- [Broad ignore rules protect local files but also hide tracked metadata] → Probe both required-ignored and required-trackable representative paths.
- [Invalid patterns or permissions prevent verification] → Return `invalid_or_unreadable` and never fail workspace opening.
- [Long Windows paths or snippet text overflow the card] → Use wrapping, bounded height, and internal scrolling at compact widths.
- [Repeated backend refreshes recreate warnings] → Update notice state only in explicit activation.
- [Permissions or a concurrent creator prevent writing] → Keep the notice open, restore the enabled action, and show the backend error without overwriting anything.

## Migration Plan

Ship as additive guidance and a starter default. Existing workspaces continue to open unchanged until the user confirms adding a missing file. Existing files are never overwritten; users manually repair incomplete rules. Compliant workspaces and newly created starters open silently.
