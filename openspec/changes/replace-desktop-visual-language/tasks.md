## 1. Specification and Shell

- [x] 1.1 Validate the Focus Rail proposal, design, and desktop-focus-rail specification with OpenSpec strict validation.
- [x] 1.2 Add the reusable FocusRail component and navigation metadata without changing the existing tab or command model.
- [x] 1.3 Replace the two-row navigation with the unified top bar and adaptive application shell.

## 2. Progressive Workspaces

- [x] 2.1 Recompose Strings and Formats around a compact index, dominant editor, and adaptive contextual detail while retaining every current action.
- [x] 2.2 Adapt Overview, Quality, Review, Tools, and Settings to the new shell and action hierarchy.
- [x] 2.3 Implement expanded, collapsed, flyout, overlay, bottom-sheet, empty, loading, disabled, and role-restricted states.

## 3. Visual System and Accessibility

- [x] 3.1 Apply high-contrast semantic tokens and the Focus Rail component grammar across all retained themes.
- [x] 3.2 Verify keyboard focus, accessible labels and disclosure state, shortcut behavior, input-layer gating, long localized text, and compact-window operation.
- [x] 3.3 Update the usage guide for the Focus Rail, expandable Tools, and adaptive context behavior; sample workspace data remains unchanged because storage and examples are unaffected.

## 4. Verification and Handoff

- [x] 4.1 Run `npm.cmd run build` and `cargo check -p lokate-desktop`.
- [x] 4.2 Inspect representative wide and compact layouts across Modern light, Modern dark, Lokate Studio, and retained community themes, then run the Impeccable detector once.
- [x] 4.3 Complete the independent finish review, document the resulting design system, run `openspec validate replace-desktop-visual-language --strict`, and write the implementation handoff.
