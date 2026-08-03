## Context

Lokate's desktop UI currently lives primarily in `App.svelte` and
`style.css`. The stylesheet already defines ten theme palettes plus shared
spacing, type, radius, focus, elevation, density, and responsive tokens. Recent
feature-specific passes have produced a capable visual system, but active-state
semantics, dialog naming, icon treatment, compact navigation, and a few shared
interaction states remain inconsistent.

This is an Operate-mode product surface: users spend long sessions scanning
dense localization data, editing text, resolving quality problems, and
publishing releases. Polish must improve scanability and confidence without
reducing useful density or altering the workflow model.

## Goals / Non-Goals

**Goals:**

- Apply one coherent quality bar to every screen through shared tokens and
  patterns rather than unrelated local decoration.
- Make selected navigation, mode, list, and settings states programmatically
  understandable as well as visually distinct.
- Ensure dialogs, forms, tables, notifications, and empty states have durable
  accessible names, visible focus, and predictable interaction states.
- Keep wide layouts efficient and compact layouts usable without clipped
  actions or inaccessible navigation.
- Preserve all existing application behavior and theme choices.

**Non-Goals:**

- Redesigning Lokate's visual identity, navigation architecture, or product
  terminology.
- Refactoring application state, Tauri commands, backend APIs, or the large
  Svelte shell solely for code organization.
- Adding a third-party UI, icon, font, or accessibility dependency.
- Changing canonical workspace data or generated output.

## Decisions

### Refine the existing shared visual system

The final production-refinement layer in `style.css` remains the visual source
of truth. New or adjusted reusable values will be expressed as semantic tokens,
and shared selectors will cover buttons, inputs, navigation, panels, tables,
dialogs, and feedback surfaces.

Alternative considered: replace the current themes with a new design system.
Rejected because this is polish, existing themes are user-facing preferences,
and a replacement would create unnecessary churn and compatibility risk.

### Use semantic state attributes alongside existing classes

Existing `active` classes remain responsible for appearance. Navigation will
also expose `aria-current`, toggles will expose `aria-pressed`, listbox/tab
patterns will expose selection and ownership, and dialogs will reference their
visible titles and descriptions. This avoids event or state rewrites while
making the same state available to assistive technology.

Alternative considered: convert all navigation and list controls into a new
component framework. Rejected because it would touch behavior-heavy markup and
provide little additional value for this refinement.

### Use a local SVG icon component for repeated interface icons

A small shared Svelte icon component will render the navigation-history glyphs
with one stroke width, size, and alignment contract. It will be decorative
inside already-labeled buttons. No icon package is introduced.

Alternative considered: add an external icon library. Rejected to avoid a new
dependency and a broad replacement pass for a small existing icon surface.

### Preserve dense desktop layouts and strengthen compact reflow

Existing 1100, 760, and 520 pixel breakpoints remain. Wide three-pane and grid
layouts stay intact. Compact layouts will use scrollable navigation rails,
stacked panels, full-width primary actions where needed, and minimum target
sizes without hiding reachable destinations.

Alternative considered: introduce a separate mobile navigation model. Rejected
because Lokate is desktop-first and the current horizontal rail preserves the
same mental model at smaller window sizes.

### Verify in one bounded visual cycle

Verification will cover representative overview, quality, settings, navigation
menu, modal, and empty states at desktop and compact sizes, plus source review
of workspace-only views. The frontend build and one final Impeccable detector
run gate completion. A single correction pass may follow the first post-change
visual review.

## Risks / Trade-offs

- [Shared CSS changes affect every theme] → Use semantic palette variables and
  inspect both the default dark theme and a light theme rather than hard-coded
  colors.
- [Dense screens can become oversized] → Keep the existing density scale and
  increase targets only where accessibility or compact pointer use requires it.
- [ARIA changes can diverge from visual state] → Bind attributes directly to the
  same Svelte expressions that drive existing `active` classes.
- [The browser preview cannot execute Tauri workspace commands] → Render all
  reachable shell/empty/settings states and source-audit the data-backed views;
  preserve command handlers and validate with the production frontend build.

## Migration Plan

No data migration is required. The changes ship with the desktop frontend and
can be rolled back by reverting the frontend files. Existing themes, local
preferences, workspaces, and commands remain valid.

## Open Questions

None. The user's brief establishes refinement, WCAG improvement, responsive
behavior, functionality preservation, and minimal code churn as binding
constraints.
