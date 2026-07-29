# Tool Tab UI Redesign

## Summary

The former tool tabs exposed their internal data structures before explaining
the user's goal. Formats reused the translation editor without introducing
formats, References gave four metrics and four graph sections equal priority,
JSON emphasized file mechanics, and Sprites exposed sheet coordinates without
a clear outcome.

The redesign gives every tool the same hierarchy:

1. **Purpose header** — a plain-language title and one sentence of context.
2. **Primary action** — one visually dominant action tied to the tool's goal.
3. **Selection or query** — choose the thing to work on.
4. **Work area** — the content needed for the current task.
5. **Advanced disclosure** — technical, recursive, destructive, or maintenance
   controls.

This shared structure reduces the amount of interface a first-time user must
interpret while preserving expert capabilities.

## Problems in the Previous Design

- Tool names described implementations (`JSON`, `References`, `Formats`) but
  did not state what the user could accomplish.
- Headers varied between no introduction, a dashboard, and a generic title.
- Several screens had multiple actions with equal visual weight.
- Technical metadata appeared before the user's main task.
- Empty states described missing selections but rarely told users what to do
  next.
- References duplicated information across metric cards, section headings, and
  lists.
- Formats used translation terminology such as “Source,” “Rendered,”
  “Inspector,” and “Save translation.”
- JSON used implementation language such as “dirty” and “invalid json.”
- The Tools menu remained open after navigation and obscured the selected tool.

## Shared Component Pattern

| Component | Purpose | UX principle |
| --- | --- | --- |
| Tool header | Explains the goal in 3–5 seconds | Recognition over recall |
| Primary button | Communicates the next important action | Visual hierarchy |
| Labeled search/query bar | Frames what users are choosing | Clear affordance |
| Work heading | Preserves context while editing | Visibility of system state |
| Status pill | Shows saved, unsaved, or error state | Timely feedback |
| Advanced disclosure | Keeps specialist options available | Progressive disclosure |
| Actionable empty state | Explains how to begin or recover | Error prevention and guidance |

Tool navigation now closes after a destination is chosen, so it does not cover
the selected workspace.

## Formats

### Primary purpose

Create and test reusable string templates.

### Previous problems

- The screen opened directly into a three-pane editor with no explanation.
- “Format files” and “Search rows” described storage rather than user goals.
- The inspector was labeled like the translation workspace.
- File paths and Delete competed with template editing.
- The primary save action incorrectly said “Save translation.”
- The empty state referred to strings when no format was selected.

### Improved layout

- Header: **Build reusable formats**
- Primary action: **New format**
- Left pane: **Format groups** with **Find a format group**
- Middle pane: **Find a format**
- Right pane: **Format details**
- Main labels: **Template**, **Preview**, and **Test arguments**
- Primary save: **Save format**
- Advanced: **File and maintenance**, containing file paths, generated output,
  and **Delete format**

### Why

The title teaches the concept before exposing the editor. Task-based labels let
users transfer familiar concepts from templates and previews instead of
decoding implementation terms. Moving deletion and file paths into a labeled
advanced section protects the primary authoring flow while keeping
administrative power available.

## References

### Primary purpose

Understand what a string uses, where it is reused, and whether a link is broken.

### Previous problems

- Refresh was presented as the primary action even though users came to inspect
  a key.
- The placeholder required users to know `table#key` syntax.
- Four dashboard cards and four graph sections competed for attention.
- Direct and recursive connections were visually equivalent.
- “References,” “Referenced by,” and “Recursive referenced by” were accurate
  but difficult to scan.
- The empty state did not explain what could be searched.

### Improved layout

- Header: **Trace a string’s connections**
- Query label: **String to inspect**
- Search guidance: **Find a string, for example menu#start**
- Primary action: **Inspect connections**
- Secondary action: **Use current string**
- Main result groups: **Uses** and **Used by**
- Compact summary: uses, used-by, and broken counts
- Advanced: **Refresh reference index**
- Advanced result section: **Recursive paths**, containing **Indirectly uses**
  and **Indirectly used by**
- Contextual action: **Open selected string**

### Why

The primary action now matches the user's intent rather than the system's cache
operation. Direct relationships answer the common question and stay visible;
recursive traversal is preserved for diagnostics but disclosed only when
needed. Compact status chips replace redundant dashboard cards, improving
scanability without removing information.

## JSON Data

### Primary purpose

Edit structured values reused by localized strings.

### Previous problems

- `JSON` assumed technical knowledge and did not explain why the files matter.
- Revert and Save had similar prominence.
- The status used internal words such as “dirty.”
- File key, file path, and line count were repeated.
- Search and navigation controls were not framed as supporting tools.
- The empty state referenced `ref.json` rather than the next user action.

### Improved layout

- Header: **Edit reference data**
- Primary action: **Save changes**
- Visible status: **Saved**, **Unsaved changes**, or **Fix JSON errors**
- Left section: **Reference files** with **Find a reference file**
- Work heading: selected file name and path
- Supporting search: **Find text or a data path**, Previous, Next, match count
- Advanced: **Discard unsaved changes**
- Empty state: **Choose a reference file**

### Why

The new title connects structured data to localization outcomes. Save remains
the only dominant button, while destructive revert moves under Advanced.
Human-readable states make system feedback understandable without requiring
developer vocabulary. File mechanics remain visible only where they provide
editing context.

## Sprites

### Primary purpose

Find an inline image and copy the tag needed to use it.

### Previous problems

- The screen allowed browsing but offered no clear completion action.
- Search had no explicit label.
- Sprite count had the same visual treatment as state or action controls.
- Coordinates, sheet paths, and dimensions dominated the inspector.
- The no-data and no-search-result states used the same message.
- An empty state inside the grid occupied only one card column.

### Improved layout

- Header: **Find an inline sprite**
- Primary action: **Copy sprite tag**
- Search label: **Sprite name**
- Search guidance: **Find a sprite by name**
- Result count shown as quiet metadata
- Selection heading: sprite name and human-readable dimensions
- Visible preview and copyable tag
- Advanced: **Technical details**, containing sheet paths, image path,
  position, sprite size, and sheet size
- Separate empty states for **No sprites configured**, **No matching sprites**,
  and **Choose a sprite to preview**

### Why

Adding a clear end action turns the screen from a catalog into a task. The
preview, name, size, and inline tag are sufficient for most users. Coordinates
and source paths remain available for debugging but no longer compete with
asset selection. Specific empty states help users distinguish workspace setup
from a search that is too narrow.

## Components Removed, Merged, Renamed, or Relocated

| Previous | Change |
| --- | --- |
| Format files | Renamed to **Format groups** |
| Search rows in Formats | Renamed to **Find a format** |
| Generic Inspector | Renamed contextually to **Format details** or **Translation details** |
| Format file metadata | Relocated to **File and maintenance** |
| Delete format | Relocated to advanced maintenance |
| Save translation in Formats | Renamed to **Save format** |
| Reference dashboard cards | Merged into a compact connection summary |
| Four equal reference sections | Direct connections remain visible; recursive paths moved to Advanced |
| Refresh as reference primary action | Relocated to Advanced |
| JSON | Reframed as **Reference data** within the screen |
| Dirty / invalid json | Renamed to **Unsaved changes** / **Fix JSON errors** |
| JSON Revert | Renamed and relocated to **Discard unsaved changes** under Advanced |
| Sprite technical table | Relocated to **Technical details** |
| Sprite browsing without an outcome | Added **Copy sprite tag** as the primary completion action |

## Result

Each tool now answers three questions immediately:

1. What is this for?
2. What should I do first?
3. Where are the specialist controls if I need them?

Functionality is preserved, but the default interface asks users to process
fewer controls and less technical language.
