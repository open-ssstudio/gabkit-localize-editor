## ADDED Requirements

### Requirement: Shared visual hierarchy
The desktop application SHALL use its shared spacing, typography, color,
radius, elevation, and density tokens consistently across navigation, page
headers, panels, forms, tables, toolbars, dialogs, notifications, and empty
states.

#### Scenario: Moving between application screens
- **WHEN** a user moves between overview, editor, review, quality, tool, and settings screens
- **THEN** equivalent headings, controls, surfaces, and status treatments follow the same visual hierarchy

### Requirement: Programmatic interaction state
The desktop application SHALL expose current navigation, selected modes,
selected list items, expanded controls, and disabled actions programmatically
while retaining a visually distinct state.

#### Scenario: Navigating with assistive technology
- **WHEN** a user reaches a selected navigation item, role mode, settings section, tab, or listbox option
- **THEN** its accessible state communicates the same selection shown visually

### Requirement: Accessible controls and forms
Interactive controls SHALL have an accessible name, visible keyboard focus,
logical keyboard order, sufficient target size, and distinguishable default,
hover, active, focus, and disabled states.

#### Scenario: Keyboard-only operation
- **WHEN** a user traverses an application workflow using the keyboard
- **THEN** every reachable control has a visible focus indicator and an understandable accessible name

#### Scenario: Compact pointer operation
- **WHEN** the application is used with a coarse pointer
- **THEN** primary controls and interactive elements provide at least a 44 pixel target height where layout permits

### Requirement: Accessible dialogs and feedback
Every modal dialog SHALL expose a unique accessible title and any relevant
description, and status feedback SHALL remain perceivable without relying only
on color or motion.

#### Scenario: Opening a dialog
- **WHEN** the command palette, AI operation, quick-fix confirmation, publish form, or key composer opens
- **THEN** assistive technology announces the dialog by its visible purpose and supporting description where present

#### Scenario: Reduced motion preference
- **WHEN** the operating system requests reduced motion
- **THEN** nonessential animations and transitions complete without sustained movement

### Requirement: Responsive application shell
The desktop application SHALL keep primary navigation and current-screen
actions reachable at wide, intermediate, and compact window sizes without
horizontal page overflow.

#### Scenario: Compact window
- **WHEN** the application viewport is 760 pixels wide or narrower
- **THEN** navigation remains scrollable, multi-pane content reflows vertically, dialogs fit the viewport, and primary actions remain reachable

#### Scenario: Very compact window
- **WHEN** the application viewport is 520 pixels wide or narrower
- **THEN** nonessential branding text may collapse while workflow destinations and page content remain usable

### Requirement: Theme-safe contrast
Shared interface refinements SHALL use semantic theme tokens and preserve WCAG
AA-oriented contrast for text, focus indicators, controls, and status states in
the default dark theme and supported light theme.

#### Scenario: Switching appearance theme
- **WHEN** a user changes between a supported dark and light theme
- **THEN** text, controls, selected states, warnings, errors, and focus indicators remain visually distinguishable

### Requirement: Functional compatibility
The polish SHALL preserve existing navigation, editing, validation, review,
generation, package, settings, AI, and keyboard-shortcut behavior.

#### Scenario: Existing workflow after polish
- **WHEN** a user performs an existing Lokate workflow after the interface changes
- **THEN** the same commands, data mutations, and keyboard shortcuts remain available with no workspace migration
