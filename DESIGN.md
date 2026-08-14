---
name: Lokate
description: A restrained localization workbench built around one progressive decision canvas.
colors:
  canvas: "#0d1425"
  chrome: "#11192b"
  surface: "#141c30"
  surface-raised: "#19233a"
  field: "#0c1325"
  foreground: "#eef2ff"
  foreground-muted: "#aab5cf"
  divider: "color-mix(in srgb, #293653 82%, #eef2ff 18%)"
  accent: "#2563eb"
  accent-soft: "#1b2f5a"
  accent-contrast: "#ffffff"
  danger: "#ff718b"
  danger-soft: "#40233a"
  success: "#5fd6a1"
  warning: "#f4bf62"
typography:
  display:
    fontFamily: '"Geist Variable", Aptos, "Segoe UI Variable Display", ui-sans-serif, system-ui, sans-serif'
    fontSize: "clamp(28px, 3vw, 42px)"
    fontWeight: 690
    lineHeight: 1.08
    letterSpacing: "-0.035em"
    fontVariation: '"wght" 690'
  headline:
    fontFamily: '"Geist Variable", Aptos, "Segoe UI Variable Display", ui-sans-serif, system-ui, sans-serif'
    fontSize: "21px"
    fontWeight: 690
    lineHeight: 1.15
    letterSpacing: "-0.018em"
    fontVariation: '"wght" 690'
  body:
    fontFamily: 'Aptos, "Aptos Display", "Segoe UI Variable Text", Inter, ui-sans-serif, system-ui, sans-serif'
    fontSize: "14px"
    lineHeight: 1.5
  label:
    fontFamily: 'Aptos, "Aptos Display", "Segoe UI Variable Text", Inter, ui-sans-serif, system-ui, sans-serif'
    fontSize: "12px"
    fontWeight: 540
    lineHeight: 1.45
  operational:
    fontFamily: "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
    fontSize: "12px"
    lineHeight: 1.5
rounded:
  tight: "4px"
  control: "6px"
  panel: "8px"
  dialog: "8px"
  pill: "999px"
spacing:
  1: "4px"
  2: "8px"
  3: "12px"
  4: "16px"
  5: "20px"
  6: "24px"
  8: "32px"
  10: "40px"
  12: "48px"
  16: "64px"
components:
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.accent-contrast}"
    rounded: "{rounded.control}"
    padding: "8px 12px"
    height: "30px"
  button-secondary:
    backgroundColor: "{colors.surface-raised}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.control}"
    padding: "8px 12px"
    height: "30px"
  field:
    backgroundColor: "{colors.field}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.control}"
    padding: "8px 12px"
    height: "32px"
  focus-rail-active:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.accent-contrast}"
    rounded: "{rounded.control}"
    padding: "7px 8px"
    height: "34px"
  panel:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.panel}"
    padding: "16px"
  context-drawer:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.panel}"
    padding: "16px"
    width: "360px"
---

# Design System: Lokate

## Overview

**Creative North Star: "The Localization Workbench"**

Lokate is one progressive localization canvas: a calm, high-density working instrument where navigation recedes and the current localization decision owns the screen. Its world combines neutral database-workbench surfaces, explicit dividers, compact controls, authored line icons, and direct filled states. It deliberately refuses stacked global navigation and permanent utility panes.

The experience moves in one clear sequence: open a workspace, choose a workflow from the Focus Rail, complete the active decision in the dominant canvas, and reveal reference, validation, AI, history, or workflow context only when needed. Themes may change the palette, but they preserve this shared surface, contrast, state, and spacing grammar.

**Key Characteristics:**

- One unified top bar, one adaptive Focus Rail, and one dominant work canvas.
- Flat neutral surfaces structured by precise hairline semantic dividers.
- Strong essential text with accent color reserved for filled active, focus, and status states.
- Dense operational typography, with Geist Variable reserved for focal h1 headings.
- Context that docks, overlays, or becomes a bottom sheet instead of permanently shrinking the work.

## Colors

The normative palette above is Lokate Studio, the default dark theme. Every retained theme remaps the same semantic roles—canvas, chrome, surface, field, foreground, divider, accent, and status—without changing component grammar.

### Primary

- **Focused Blue:** The accent marks the sole primary action, active navigation, focus, and selected work. Its contrast partner always supplies the text on filled accent states.
- **Focused Blue Wash:** The soft accent supports selection depth and quiet related-state backgrounds; it does not replace foreground text.

### Secondary

- **Operational Cyan:** The secondary accent is used for output and reference-oriented signals where the theme defines it, never as the sole indicator of an essential action.

### Tertiary

- **Status Green, Amber, and Rose:** Success, warning, and danger colors identify workflow state through paired text, fill, border, or icon treatments.

### Neutral

- **Night Canvas:** The lowest application layer behind the active work area.
- **Workbench Chrome:** The shared top bar, rail, and footer plane.
- **Database Surface:** Panels, drawers, inspectors, and menus.
- **Input Well:** Fields and command search sit slightly below surrounding surfaces.
- **Essential Foreground:** Keys, labels, headings, values, and actionable copy use the strongest readable foreground role.
- **Operational Divider:** One-pixel semantic strokes separate shell regions, panes, rows, and sticky headings.

### Named Rules

**The Semantic Theme Rule.** A theme may remap role values, but components continue to consume semantic surface, foreground, divider, accent, and status roles.

**The Filled State Rule.** Active and selected controls use a filled state with a contrast partner; accent-colored text alone is not an essential-state treatment.

**The Essential Text Rule.** Keys, labels, headings, values, and actionable copy use strong foreground roles. Muted and faint roles are reserved for supporting metadata.

## Typography

**Display Font:** Geist Variable (with Aptos, Segoe UI Variable Display, and sans-serif fallbacks)  
**Body Font:** Aptos (with Segoe UI Variable Text, Inter, and system sans-serif fallbacks)  
**Label/Mono Font:** The body stack for labels; the platform monospace stack for keys, paths, counts, inline syntax, and structured data.

**Character:** Focal headings are compact and confidently drawn; the rest of the interface stays dense, neutral, and operational. Monospace appears when content behaves like data, not as decoration.

### Hierarchy

- **Display** (variable weight 690, fluid 28–42px, line-height 1.08): Workspace and welcome statements only.
- **Headline** (variable weight 690, 21px, line-height 1.15): View and tool h1 headings.
- **Section title** (17px, line-height 1.25): Panels, context sections, and grouped workflow content.
- **Body** (14px, line-height 1.5): Primary interface copy and editable content.
- **Large body** (15px): Empty-state and selected-content emphasis.
- **Label** (12px, line-height 1.45): Control labels and compact supporting copy.
- **Caption** (11px): Counts, metadata, state annotations, and secondary operational detail.
- **Operational** (12px, line-height 1.5): Keys, workspace paths, syntax, JSON, code-like values, and compact chips.

### Named Rules

**The Focal Heading Rule.** Geist Variable belongs to h1 hierarchy; dense operational body copy stays in the proven body stack.

**The Data Has a Voice Rule.** Use monospace only for content users inspect as structured data: keys, paths, syntax, counts, and code-like values.

## Layout

The shell is a two-column, three-row grid: a unified 56px top bar spans both columns; the Focus Rail occupies 176px when expanded and 56px when collapsed; the active workflow fills the remaining canvas; and a compact 28px footer closes the frame. The shell uses the 4px-based spacing scale and keeps the application viewport fixed while work regions own scrolling.

Strings and Formats prioritize a searchable index beside the dominant editor. Structured-data tools such as JSON data and Style data use the same browse-and-edit grammar: a searchable index beside one focused editor, with save state and the primary save action in the tool header. Deeper table browsing enters as a temporary left overlay. Row context is an adaptive drawer: it reserves up to 360px on wide screens, overlays on medium screens, and becomes a full-width bottom sheet on compact screens. The active editor and its primary action remain reachable throughout.

At 1119px and below the Focus Rail becomes icon-only and Tools opens as a flyout. At 860px the outer frame sheds decorative edge treatment. At 720px index-and-editor workspaces stack the index above the editor, toolbars reflow, and context becomes a bottom sheet. At 520px workspace identity and secondary health details condense further. Long lists and panes scroll internally rather than expanding the application frame.

### Named Rules

**The One Canvas Rule.** Use one top bar, one Focus Rail, and one active work canvas; do not add a second global navigation row.

**The Progressive Context Rule.** Keep the localization decision primary and reveal supporting context through the adaptive drawer grammar.

**The Sole Primary Action Rule.** The current workflow exposes one filled primary action in the first viewport; secondary actions stay neutral or move into contextual menus.

## Elevation & Depth

Lokate is flat at rest. Tonal layers and hairline semantic dividers establish structure across controls, panels, cards, rows, and editor regions. Resting, hover, active, and selected states do not gain elevation: active and selected controls instead use a filled accent surface with accent-contrast text. The visible focus ring remains a focus treatment, not elevation. Shadows appear only when a menu, drawer, modal, or toast truly overlaps another surface.

### Shadow Vocabulary

- **Menu overlap:** A directional ambient shadow separates flyouts and contextual menus from the canvas they cover.
- **Drawer overlap:** A directional side or bottom shadow clarifies an adaptive drawer or bottom sheet crossing above the active work.
- **Modal overlap:** The strongest ambient shadow belongs to modal surfaces above the application canvas.
- **Toast overlap:** A compact ambient shadow separates transient notifications from the work beneath them.
- **Focus:** A two-stage ring separates the focused control from the canvas before drawing the accent-colored outer ring; it does not imply physical lift.

### Named Rules

**The Flat Workbench Rule.** Controls, surfaces, rows, hover states, and selected states stay flat. Hairline dividers and tonal steps carry structure; shadows are reserved only for true overlapping menus, drawers, modals, and toasts.

## Shapes

The form language is precisely squared: compact internal details use the tight radius, all controls use the 6px control radius, and panels, cards, dialogs, and drawers never exceed 8px. Joined regions use square or partial shared edges instead of stacking rounded containers. Circular or pill geometry is reserved for count and status badges. Borders are predominantly one-pixel semantic hairlines.

**The Bounded Radius Rule.** Controls use 6px corners; panels, cards, dialogs, and drawers stop at 8px regardless of hierarchy.

## Components

### Buttons

- **Shape:** Compact 6px corners with a 30px baseline height and spacing-scale padding.
- **Primary:** Filled semantic accent with its explicit contrast text, used once for the current workflow's main action.
- **Secondary:** Neutral flat surface with strong readable text and a hairline semantic border.
- **Hover / Focus / Active:** Hover changes tone or divider strength without lift; focus uses the two-stage ring; press remains flat. Disabled controls remain visible at reduced opacity.
- **Danger:** Paired danger fill, border, and text treatment; never danger color alone.

### Chips

- **Style:** Tight-radius or pill badges on semantic tonal fills, usually in operational monospace.
- **State:** Counts and statuses use paired background and foreground colors; error counts use the danger pair.

### Cards / Containers

- **Corner Style:** Independent containers use no more than the 8px panel radius; joined shell regions use partial or square shared edges.
- **Background:** Semantic surface layers, not decorative gradients, establish hierarchy across themes.
- **Shadow Strategy:** Flat at rest; use overlay elevation only when a surface overlaps the active canvas.
- **Border:** One-pixel semantic dividers.
- **Internal Padding:** The panel density token, reduced at compact breakpoints.

### Inputs / Fields

- **Style:** Input-well background, one-pixel semantic stroke, 6px control radius, and strong foreground text.
- **Focus:** Border shifts to the semantic focus color and the two-stage focus ring appears.
- **Placeholder / Disabled:** Placeholder copy uses the faint supporting role; disabled controls remain legible and visibly inactive.

### Protected Configuration Dialogs

Protected creation and configuration flows use a fixed header, an internally scrolling body, and a persistent action footer with one filled primary commit action. Present the common required fields first; place optional schema or compatibility controls in a native **Advanced** disclosure. At compact widths, form grids reflow to one column without moving the commit action out of reach. When validation fails, reveal any containing disclosure, scroll the error into view, and focus the invalid control deterministically. Structured identifiers, paths, patterns, and other data-like inputs follow the operational monospace rule.

**The Common-First Configuration Rule.** Keep the ordinary path short and visible; advanced structure stays disclosed until requested or required to resolve an error.

### Navigation

- **Focus Rail:** Expanded destinations combine authored 16px line icons and labels; the active destination is a filled accent state. Settings is anchored separately, and Tools expands inline.
- **Collapsed Rail:** At constrained widths or by user choice, the rail becomes 56px icon-only navigation with titles and accessible labels; Tools opens as a 190px flyout.
- **Top Bar:** Workspace identity, history, command search, role, sole primary action, and workspace actions share one 56px row.

### Context Drawer

The context drawer is the signature progressive-detail component. It docks flat beside the editor at wide widths, overlays with directional depth at medium widths, and becomes an 8px top-corner bottom sheet below 720px. Its sticky heading preserves the selected-string label, context title, and flat 6px close action while the detail content scrolls.

### Authored Icons

Navigation and essential controls use a shared 16px SVG vocabulary with current-color strokes, rounded joins, and a consistent 1.75px stroke. Icons inherit semantic state colors and never replace accessible labels.

## Do's and Don'ts

### Do:

- **Do** build new workflows inside the unified top bar, adaptive Focus Rail, and dominant canvas.
- **Do** consume semantic theme roles so every retained light and dark palette preserves the same hierarchy.
- **Do** keep essential text on strong foreground roles and pair status color with fill, border, icon, or label.
- **Do** keep one filled primary action visible for the current workflow.
- **Do** place validation, references, AI drafts, history, and maintenance detail in the adaptive context grammar.
- **Do** preserve visible focus, forced-colors behavior, reduced-motion behavior, keyboard labels, and compact-window access.
- **Do** keep controls at 6px and panels, cards, dialogs, and drawers at no more than 8px.

### Don't:

- **Don't** add stacked global navigation or a permanently visible utility pane that competes with the active decision.
- **Don't** use accent or faint text alone for essential labels, keys, values, or active state.
- **Don't** turn dense operational screens into card walls; use rows, dividers, and restrained surface layers.
- **Don't** use display typography or monospace decoratively outside their defined focal and data roles.
- **Don't** invent component-specific palette values when a semantic theme role already exists.
- **Don't** add resting, hover, active, or selected-state elevation; reserve shadows for true overlapping menus, drawers, modals, and toasts.
