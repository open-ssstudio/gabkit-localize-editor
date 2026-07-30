# Lokate Progressive Mastery Redesign

## Product Direction

Lokate should introduce itself as a four-step workflow:

1. Edit or translate strings.
2. Resolve quality issues.
3. Review changed content.
4. Publish a release.

This is the core product story. Specialist capabilities remain fully available,
but they no longer compete with the core workflow before the user needs them.

## Experience Layers

### Layer 1: Core

- Overview
- Strings / Translate
- Review
- Quality
- The primary action for the current view

These destinations remain visible in the main navigation and support the
majority of daily work.

### Layer 2: Enhanced

- Search and command palette
- Workflow status and notes
- AI draft review
- Release comparison
- Quick fixes
- Workspace and appearance settings

These capabilities are visible in context, but use secondary visual emphasis or
expandable sections.

### Layer 3: Advanced

- Format tables
- Reference graphs
- JSON reference files
- Sprite inspection
- Import, merge, and raw output generation
- Baseline maintenance and bulk AI operations
- Aliases and rich-text style definitions

These capabilities live in clearly labeled Tools, Workspace, Batch actions, or
specialist settings groups. They are one interaction away and remain available
from the command palette.

## Navigation Model

The former feature-flat navigation exposed every module as a peer. The new
model is goal-oriented:

- **Overview** answers “What should I do next?”
- **Strings / Translate** is the daily production workspace.
- **Review** collects changed, stale, missing, and AI-drafted content requiring
  decisions.
- **Quality** collects validation problems requiring resolution.
- **Tools** reveals formats, references, JSON data, and sprites.
- **Settings** remains a stable utility destination.

The header now shows the active workspace, role, global search, the primary
action for the current view, and a Workspace menu. The menu preserves
validation, reference analysis, package import/export, merge, generation, and
workspace switching without keeping every action visible at all times.

## Screen Evaluation

### Overview

**Primary goal:** Understand workspace health and choose the next meaningful
task.

- Core: continue editing/translating, open Review, resolve Quality issues.
- Supporting: language, table, key, issue, and stale-translation summaries.
- Advanced: command search, workspace settings, workspace switching.

The empty state teaches the four-step product workflow before asking for a
path. An open workspace gets a task-oriented overview with health metrics and a
recommended sequence. This turns Home from a file picker into a useful return
point for both new and regular users.

### Strings / Translate

**Primary goal:** Find a key, understand its context, and save the correct
localized value.

- Core: table search, row search, language selection, source, rendered preview,
  translation, and save.
- Supporting: new string, format arguments, styles, references, and AI draft
  assistance when relevant.
- Advanced: workflow status, comments, and context notes.

The three-pane production layout is retained because it is efficient for
experienced users. Labels now use the user's task (“Strings” or “Translate”)
rather than the generic module name “Editor.” The creation action is explicit
(`New string` or `New format`). Workflow metadata is kept in an expandable
section so it remains easy to discover without pushing the translation action
below secondary fields.

### Review

**Primary goal:** Decide which changed values are acceptable and prepare a
release.

- Core: needs-attention view, changed cell comparison, keep/discard decisions,
  refresh, and publish.
- Supporting: release selection, selected-cell operations, key history.
- Advanced: history initialization, baseline maintenance, and bulk AI draft
  generation.

The dense change grid remains intact for expert comparison work. Its header now
states the decision-oriented goal. Maintenance and bulk-generation commands
move to `Batch actions`; contextual selection actions remain adjacent to the
grid because they are needed while reviewing.

### Quality

**Primary goal:** Find and resolve issues that can block a clean build.

- Core: issue counts, search, issue list, navigation to the affected key, and
  validation.
- Supporting: grouping, sorting, selection, and quick fixes.
- Advanced: mass expansion/collapse and grouped quick-fix operations.

The destination is labeled Quality in navigation and “Issues to resolve” on the
screen. This frames validation as an outcome rather than an internal subsystem.
Existing filters and quick-fix capabilities remain visible because they become
valuable as soon as an issue set is non-trivial.

### Formats

**Primary goal:** Create and maintain reusable localization templates.

- Core: table/key browsing, arguments, preview, and save.
- Supporting: format samples and source references.
- Advanced: structural format creation and deletion.

Formats use the same efficient editor structure but live under Tools. This
keeps the mental model consistent for experienced users while preventing a
specialist authoring concept from competing with daily string work.

### References

**Primary goal:** Understand how one key depends on other content.

- Core: choose a key, inspect outgoing and incoming links, open the result.
- Supporting: recursive relationships and reverse traversal.
- Advanced: broken-link and cycle investigation.

References remain a full workspace tool and are also reachable contextually
from strings and validation issues. The screen copy now describes the user goal
instead of enumerating graph implementation details.

### JSON Data

**Primary goal:** Maintain structured reference values used by strings.

- Core: choose a file, search, edit, validate, and save.
- Supporting: path navigation and backups.
- Advanced: direct structured-data editing.

The navigation name changes from the format name `JSON` to the goal-oriented
`JSON data`, with an “Advanced tool” cue. No editing or backup behavior changes.

### Sprites

**Primary goal:** Find and verify an inline visual asset.

- Core: search by name, browse sheets, inspect the selected sprite.
- Supporting: dimensions, coordinates, and source paths.
- Advanced: low-level sprite-sheet diagnostics.

Sprites remain searchable from the command palette and available from inline
string references, while the full catalog lives in Tools.

### Settings

**Primary goal:** Configure assistance, workspace conventions, or the interface.

- Core: the currently selected setting and its save action.
- Supporting: AI, glossary, and game context.
- Advanced: aliases and rich-text style definitions.

The sidebar is grouped into **AI assistance**, **Workspace conventions**, and
**Interface**. Appearance remains the home for theme selection, preserving the
feature after removing the always-visible header theme control.

### Command Palette and Modals

**Primary goal:** Let experienced users bypass navigation and complete a known
action quickly.

The command palette remains globally available with `Ctrl/Cmd+K` and now has a
visible header affordance. It preserves direct access to actions, settings,
tables, keys, references, JSON values, sprites, and styles. Create, publish,
quick-fix, import/export, and review modals remain task-specific layers rather
than permanent chrome.

## Why This Preserves Power

No workflow or backend command is removed. The redesign changes default
visibility and naming:

- Core work stays permanently visible.
- Supporting work appears in its working context.
- Advanced work is grouped under explicit, predictable labels.
- The command palette remains a fast expert path across every layer.

The result is simpler because the interface expresses priority, not because the
product has fewer capabilities.
