## Context

The desktop app can open only an already configured workspace. A valid workspace spans required JSON configuration, translator CSVs, optional reference/style data, and output directories, so copying the production-sized repository example is currently the shortest onboarding path. Creation crosses the pure workspace layer, Tauri command boundary, and no-workspace Home UI while preserving CSV and JSON files as canonical data.

## Goals / Non-Goals

**Goals:**

- Create a complete, immediately loadable child workspace without overwriting existing data.
- Demonstrate translation, placeholders, JSON references, flat styles, validation, and generation with a small real example.
- Reuse the normal open/edit/validate/generate workflow and focus one intentional translation gap.
- Preserve accessible, responsive chooser behavior and current recent-workspace semantics.

**Non-Goals:**

- Custom languages, multiple templates, template import, or editing the template before creation.
- Pre-initializing history, releases, AI data, or generated outputs.
- Adding creation to the workspace-open menu or command palette.
- Migrating existing workspaces or legacy style files.

## Decisions

### Keep creation and template validation in `lokate-core`

`lokate-core` will own a public starter creation function and bundled template assets. It validates the completed staging directory with `Workspace::load` before publishing it. Keeping filesystem/template behavior in the core crate makes it directly testable and leaves Tauri as orchestration only.

Alternative considered: write all files in the Tauri command. Rejected because workspace correctness belongs with the loader and would otherwise be difficult to reuse or test narrowly.

### Publish from a temporary sibling directory

Creation validates the parent and name, rejects any existing destination, writes into a temporary directory under the same parent, loads the staged workspace, then renames it to the requested child path. Same-parent staging makes the final rename atomic on the target filesystem and allows automatic cleanup on errors.

Alternative considered: write directly into the destination and delete it after failures. Rejected because observers could see a partial workspace and cleanup introduces destructive-path risk.

### Bundle inspectable template files

The Pocket Garden JSON and CSV assets live under a core template directory and are embedded at compile time. The template contains two translator tables, one JSON file registered through `ref.json`, one top-level `highlight` style, two configured outputs, and one missing Vietnamese cell.

Alternative considered: construct the files as Rust string constants. Rejected because separate assets are easier to inspect, document, and maintain while compile-time embedding avoids runtime resource-path failures.

### Reuse one frontend activation path

Opening and creation share a helper that applies an `open_workspace` result, loads dependent state, updates recents, and navigates to the editor. Creation adds a post-open selection for `basics`, Vietnamese, and `ready_to_grow`.

Alternative considered: duplicate the open sequence in the create handler. Rejected because the two paths would drift as workspace initialization evolves.

### Use a protected creation dialog

The empty Home hero exposes Create as the primary action and Open as secondary. Creation needs a name, a native parent-folder selection, validation/error state, and an irreversible filesystem commit, so a focused modal is appropriate. Existing modal, focus, theme, and compact-window patterns are reused.

## Risks / Trade-offs

- [Windows filename rules differ from other platforms] → Apply conservative cross-platform component checks plus explicit Windows reserved-name checks before using the filesystem.
- [A valid load can still contain diagnostics] → Assert the template has exactly the intentional missing-target diagnostic and no malformed reference/style failures in focused tests.
- [Native dialog behavior is unavailable in browser preview] → Verify layout in browser/Tauri rendering and perform the functional chooser/create flow in the Tauri app.
- [Fixed languages limit reuse] → Label the starter pairing clearly and keep custom-language creation out of version one.
- [Creation succeeds but activation fails] → Preserve the created path in the error message so the user can open it manually; never delete a successfully published workspace.

## Migration Plan

Ship as an additive desktop capability. No existing workspace or database migration is required. Rollback removes the command, template, and chooser UI; workspaces already created remain ordinary compatible Lokate workspaces.

## Open Questions

None.
