## Why

Lokate's desktop workflows are functionally broad, but the interface has grown
through many feature additions and now presents inconsistent spacing,
hierarchy, control states, and responsive behavior across screens. A focused
application-wide polish will make complex localization work easier to scan,
navigate, and operate with a mouse, keyboard, touch, or assistive technology.

## What Changes

- Establish a coherent application-wide spacing, typography, elevation, focus,
  and control-size system using the existing theme tokens as the foundation.
- Normalize the visual hierarchy and interaction states of navigation, page
  headers, panels, tables, forms, toolbars, notifications, empty states, and
  dialogs.
- Improve semantic labeling, keyboard focus visibility, contrast, target sizes,
  reduced-motion behavior, and other WCAG-oriented details.
- Improve compact and intermediate viewport behavior without removing desktop
  density or changing the product's information architecture.
- Preserve current workflows, commands, data contracts, themes, and factual UI
  copy while avoiding broad component or state-management rewrites.

No breaking changes are introduced.

## Capabilities

### New Capabilities

- `desktop-interface-quality`: Defines consistent, accessible, responsive
  presentation and interaction requirements across the Lokate desktop UI.

### Modified Capabilities

None. There are no existing canonical OpenSpec capabilities for the desktop
interface.

## Impact

- Primary implementation impact: `crates/lokate-desktop/src/style.css` and
  focused semantic/class refinements in `crates/lokate-desktop/src/App.svelte`
  and shared Svelte components.
- No Rust API, Tauri command, workspace-file, database, or generated-output
  changes are expected.
- Existing workspaces and saved theme preferences remain compatible; no data or
  configuration migration is required.
- Verification includes the frontend build, Impeccable's detector, and bounded
  visual checks at representative wide and compact viewport sizes.
