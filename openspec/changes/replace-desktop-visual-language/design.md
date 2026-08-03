## Context

The desktop frontend currently renders navigation, view orchestration, dense editors, review, quality, and settings from `App.svelte`, with the visual system centralized in `style.css`. Existing behavior is extensive and keyboard-sensitive, so the redesign must change composition without rewriting data flow or command handling. The current dirty worktree contains authoritative user changes and must be preserved.

## Goals / Non-Goals

**Goals:**

- Establish one adaptive Focus Rail and one unified top bar across every view.
- Make the current task visually dominant while keeping context immediately available.
- Improve compact-window operation and light-theme contrast without reducing expert density.
- Preserve command, keyboard, role, modal, and persistence behavior.

**Non-Goals:**

- No Rust, Tauri command, SQLite, CSV/JSON schema, AI payload, or release-format changes.
- No removal of themes, tools, shortcuts, or workflow actions.
- No broad frontend state-management rewrite during the visual change.

## Decisions

### Extract the navigation rail, retain view orchestration in App

Create `FocusRail.svelte` as a presentation component driven by navigation metadata and callbacks. Keep active tab state, workspace loading, role rules, badge values, and commands in `App.svelte` so the change does not duplicate application state.

Alternative: split every view into new components during the redesign. Rejected because it combines a visual migration with a high-risk orchestration refactor.

### Use progressive disclosure instead of a permanent third pane

The editor keeps table and row discovery in a compact index and makes editing the dominant surface. Existing inspector content is grouped into an adaptive context region that docks on wide windows, overlays on medium windows, and becomes a bottom sheet on compact windows.

Alternative: preserve all three permanent panes. Rejected because it retains the hierarchy and compact-width problems the change is intended to solve.

### Use one responsive shell rather than separate desktop and compact applications

The rail is expanded with labels on wide windows, collapses to icons when space is constrained, and can be toggled manually. Tools expand inline when labeled and open as a flyout when collapsed. Existing view markup remains mounted through the same tab state.

Alternative: create a separate compact navigation implementation. Rejected because duplicated navigation semantics are likely to drift.

### Treat contrast as a semantic token rule

Essential labels, keys, and actionable text use the strongest foreground tokens. Accent color is reserved for filled active states, focus, and status marks rather than low-contrast text. Every existing theme remains selectable and inherits the same component grammar.

Alternative: tune only Modern light and Modern dark. Rejected because retained community themes must remain usable.

## Risks / Trade-offs

- [Risk] Moving inspector content can hide an action users previously saw continuously. → Keep a visible Context control with state counts, preserve keyboard access, and open the relevant context section automatically for AI drafts or validation details.
- [Risk] A collapsed rail can make destinations harder to recognize. → Provide accessible labels, tooltips, active-state fill, and a temporary expanded flyout.
- [Risk] App-wide CSS overrides can conflict with the existing theme stack. → Add scoped shell tokens and component classes, then verify every retained theme at representative widths.
- [Risk] The monolithic view remains large. → Limit extraction to stable shell components during this change and record broader decomposition as follow-up work.

## Migration Plan

Implement the shell around the existing tab model, then recompose the editor and adapt remaining views without changing command interfaces. Rollback is limited to the frontend shell and styles; existing workspaces require no migration.

## Open Questions

None. Focus Rail, adaptive collapse, expandable Tools, and adaptive context behavior are approved.
