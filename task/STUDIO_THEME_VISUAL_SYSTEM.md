# Lokate Studio Visual System

## Why the previous default felt busy

The existing visual system used strong borders, raised shadows, and saturated
green across most controls. Those choices made the interface distinctive, but
they gave primary actions, navigation, passive cards, and selected rows nearly
equal visual weight. Dense views therefore felt more mechanical than focused.

## Design direction

Lokate Studio is a deep navy theme with a violet primary accent and cyan
supporting accent. It keeps Lokate's tactile desktop character while making
hierarchy easier to scan:

- Primary actions use the brightest accent and strongest depth.
- Navigation, lists, and command results remain flat until hovered or selected.
- Panels use quieter borders and softer shadows so content leads the eye.
- Inputs use an inset surface, with a clear but compact focus ring.
- Status colors remain semantic and are not reused for general emphasis.

## Shared component changes

The refinement is token-led so all themes benefit from more consistent
interaction behavior:

- Borders are thinner and quieter.
- Radii are slightly more generous without becoming pill-shaped.
- Hover states move upward by one pixel; pressed states move downward by one.
- Focus rings are compact, visible, and consistent across controls.
- Selected rows use restrained accent treatment rather than primary-button
  styling.
- Menus, the command palette, and the settings sidebar reveal row boundaries
  contextually instead of boxing every option.

## Progressive mastery

The theme does not change product structure or remove capabilities. It supports
the existing progressive-mastery redesign by keeping the current task visually
dominant and advanced navigation available without competing for attention.

Lokate Studio is the default for new users. Existing users retain their saved
theme selection and can opt into it from Settings → Appearance. Every previous
theme remains available.
