## ADDED Requirements

### Requirement: Adaptive focus rail navigation
The desktop application SHALL expose all existing application destinations through one adaptive Focus Rail while preserving role and workspace availability rules.

#### Scenario: Wide-window navigation
- **WHEN** the application has sufficient horizontal space
- **THEN** the rail displays destination icons and labels, the active destination, applicable badges, expandable Tools destinations, and Settings anchored separately

#### Scenario: Compact-window navigation
- **WHEN** the application width cannot support the expanded rail
- **THEN** the rail collapses to labeled accessible icons and exposes Tools through a keyboard-accessible flyout without hiding any permitted destination

### Requirement: Unified application top bar
The desktop application SHALL present workspace identity, navigation history, global command access, and workspace actions in one consistent top bar.

#### Scenario: Workspace is open
- **WHEN** a workspace is loaded
- **THEN** the top bar identifies the workspace and preserves command palette, back, forward, open or switch workspace, and role controls

### Requirement: Progressive localization workspace
The Strings and Formats views SHALL prioritize the active edit surface while retaining table discovery, row search, language selection, preview, validation, AI, workflow, reference, and file actions.

#### Scenario: Editing a localization row
- **WHEN** a user selects a row
- **THEN** the application shows the source, editable target or format, rendered preview, save action, and an accessible control for additional context

#### Scenario: Inspecting context
- **WHEN** a user opens row context
- **THEN** the application exposes validation, references, AI drafts, workflow notes, history, and maintenance actions without losing the selected row

### Requirement: Adaptive context presentation
The desktop application SHALL adapt contextual detail to the available window width without removing functionality.

#### Scenario: Wide context
- **WHEN** the window is wide enough for a docked context region
- **THEN** contextual detail appears beside the primary canvas

#### Scenario: Compact context
- **WHEN** the window is too narrow for a docked context region
- **THEN** contextual detail appears as an accessible overlay or bottom sheet and the primary action remains reachable

### Requirement: Application-wide visual hierarchy
Overview, Quality, Review, Tools, and Settings SHALL use the same shell, action hierarchy, focus behavior, and progressive-detail grammar.

#### Scenario: Navigating between workflows
- **WHEN** a user changes destinations
- **THEN** the rail and page header clearly identify the active workflow while all existing workflow actions remain available

### Requirement: Theme-safe contrast
The desktop application SHALL retain every existing theme while ensuring essential text and interactive states meet readable contrast expectations.

#### Scenario: Light and dark theme usage
- **WHEN** a user selects any retained light or dark theme
- **THEN** essential labels use strong foreground colors and accent colors are paired with filled states, shapes, or labels rather than being the sole low-contrast signal

### Requirement: Keyboard and shortcut compatibility
The Focus Rail redesign SHALL preserve existing keyboard navigation, shortcuts, input-layer gating, and modal focus behavior.

#### Scenario: Existing shortcut use
- **WHEN** a user invokes command search, view search, save, new, generate, navigation history, or Escape behavior
- **THEN** the action behaves as before and targets the active view or topmost input layer
