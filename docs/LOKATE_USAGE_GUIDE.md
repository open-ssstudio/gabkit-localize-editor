# Lokate Usage Guide

## 1. Purpose of This Guide

This guide explains how to prepare a localization workspace, open it in
Lokate, navigate the application, edit and validate localization data, and
generate the final files used by a project.

For instructions on compiling Lokate itself, see the
[Lokate System Guide](LOKATE_SYSTEM_GUIDE.md).

## 2. What You Need

Before opening Lokate, prepare one workspace folder containing at least:

```text
my-game-localization/
├─ language.json
├─ loc.json
├─ ref.json
├─ style.json
└─ translator/
   └─ ItemTranslator.csv
```

Most real projects also use:

```text
my-game-localization/
├─ format/       Generated-row definitions
├─ json/         Project data referenced by localization
├─ resource/     Automatically loaded resource CSV files
├─ sprites/      Sprite sheets and metadata
├─ final/        Generated localization outputs
└─ .lokate/      History, releases, settings, cache, and local metadata
```

For the fastest first run, choose **Create starter workspace** on Lokate's
welcome screen, select a parent folder, and create the suggested Pocket Garden
project. Lokate opens the result with one Vietnamese value selected for your
first edit. You can still copy the repository's larger
[`example/6p08`](../example/6p08) workspace when you need a production-sized
reference.

### The generated starter

The starter is an ordinary workspace whose files remain canonical and editable:

```text
pocket-garden-localization/
├─ language.json
├─ loc.json
├─ ref.json
├─ style.json
├─ translator/
│  ├─ BasicsTranslator.csv
│  ├─ CombatTranslator.csv
│  └─ PlantsTranslator.csv
├─ json/
│  └─ GardenConfig.json
└─ final/
```

It demonstrates English and Vietnamese translator columns, a `{plant}`
placeholder, dynamic sample placeholders such as `{10.0}` and `{3}`,
`[json.garden_config.daily_water]`, and `<style.highlight>...</style>`. Its
`style.json` uses the current flat style schema:

```json
{
  "highlight": {
    "color": "#5fd6a1",
    "style": "bold"
  }
}
```

### Required and optional inputs

| Input | Required | Purpose |
| --- | --- | --- |
| `language.json` | Yes | Defines every language and the source language |
| `loc.json` | Yes | Registers translator and format CSV files |
| `ref.json` | Yes | Registers JSON reference files; use `[]` when none are needed |
| `style.json` | Yes | Defines rich-text styles; use `{}` when none are needed |
| Translator CSV | Yes | Stores source and translated text |
| Format CSV | No | Defines generated localization rows |
| Referenced JSON | No | Provides project values to localization expressions |
| `resource/*.csv` | No | Provides automatically discovered reference tables |
| Sprite data | No | Provides sprite previews and sprite references |
| Legacy keyword CSV | No | Compatibility input for older link projects |

All paths in configuration files are relative to the workspace folder.

## 3. Complete Small Example

The following files form a small but functional workspace with English and
Vietnamese, generated item localization, a JSON reference, one style, and
keyword-link output.

### Folder structure

```text
my-game-localization/
├─ language.json
├─ loc.json
├─ ref.json
├─ style.json
├─ translator/
│  ├─ ItemTranslator.csv
│  └─ KeywordTranslator.csv
├─ format/
│  └─ ItemFormat.csv
├─ json/
│  └─ ItemConst.json
└─ final/
```

The `final` folder may be empty before the first Generate action.

## 4. Set Up Languages

Create `language.json`:

```json
[
  "English(en)",
  "Vietnamese (Vietnam)(vi-VN)"
]
```

Rules:

- The first language is the source language.
- The spelling must exactly match the corresponding CSV column header.
- Add a new language to `language.json` and then add the same column to every
  translator CSV.
- Keep the language order stable to make CSV reviews predictable.

For example, adding Japanese requires:

```json
[
  "English(en)",
  "Vietnamese (Vietnam)(vi-VN)",
  "Japanese(ja)"
]
```

Every translator CSV must then contain a `Japanese(ja)` column.

## 5. Create Translator CSV Files

Create `translator/ItemTranslator.csv`:

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN)
1001,1001,Iron Sword,Kiếm Sắt
1002,1002,Fire Shield,Khiên Lửa
use_keyword,,Use {item} to gain {keyword}.,Dùng {item} để nhận {keyword}.
```

Create `translator/KeywordTranslator.csv`:

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN)
106,106,Burning,Thiêu Đốt
```

### Translator CSV rules

- `Key` identifies a localization row and must not be empty.
- `Id` is optional project data. Leave it blank when unused.
- Language columns should match `language.json`.
- An optional `Dynamic` column marks individual keys for generated dynamic
  metadata. `true` marks a key; missing, blank, or `false` values do not.
- An optional `IsLink` column controls rows in tables configured as `linkable`.
  Missing or blank values inherit the table default (`true`); explicit `false`
  keeps the row out of generated link JSON and C# data.
- Missing language columns produce warnings.
- `{item}` and `{keyword}` are named placeholders. Translated text should
  preserve the same placeholder names, although their order may change.
- Save CSV files as UTF-8.

If a row contains commas, quote the cell according to normal CSV rules:

```csv
welcome,,Welcome,"Xin chào, người chơi"
```

## 6. Create a Format CSV

Create `format/ItemFormat.csv`:

```csv
Key,English(en)
Item1001_name,[item#1001]
Item1001_des,[:[item#use_keyword]::[item#1001]::[keyword#106]:]
Item1002_name,[item#1002]
Item1002_des,Power: [json.item_const.items.1002.power]
```

Each format row becomes a row in the generated localization CSV.

The examples mean:

- `[item#1001]` reads key `1001` from the `item` translator alias.
- The `[:...:]` expression reads the `use_keyword` template and substitutes
  its two arguments into `{item}` and `{keyword}`.
- `[json.item_const.items.1002.power]` reads a value from registered JSON.

The source-language column is normally enough for format CSV files because
their translated outputs are resolved through translator references.

## 7. Register Tables in `loc.json`

For an open workspace, Developer mode can create and register a table without
editing files by hand:

1. Open **Editor** or **Formats**, then open the table browser.
2. Choose **New table** at the bottom of the browser.
3. Select **Translation** or **Format**, enter the reference key, and review the
   suggested source path. Turn on **Generated output** only when the table needs
   an output path for the Generate workflow.
4. Expand **Advanced** only when the table needs a generated style or normalized
   link metadata.
5. Choose **Create table**. Lokate creates a new source CSV, appends its entry to
   `loc.json`, selects it in the matching view, and opens the first-row form.

Translation tables start with `Key`, `Id`, and every workspace language.
Format tables start with `Key` and `Format`. Lokate never overwrites an existing
source CSV. When **Generated output** is enabled, its configured file is not
created until **Generate** runs.

Manual configuration remains useful when reviewing changes in source control or
using uncommon project-specific metadata. Create or edit `loc.json` directly:

```json
{
  "dynamicAnalyzer": "Game.LocalizationGenerator",
  "tables": [
    {
      "key": "item",
      "path": "translator/ItemTranslator.csv",
      "istranslator": true,
      "linkable": {
        "type": "item"
      }
    },
    {
      "key": "keyword",
      "path": "translator/KeywordTranslator.csv",
      "istranslator": true,
      "linkable": {
        "type": "keyword"
      }
    },
    {
      "key": "ItemLocalize",
      "path": "format/ItemFormat.csv",
      "output": "final/ItemLocalize.csv",
      "linkSource": {
        "type": "item"
      }
    }
  ]
}
```

The canonical object contains one workspace-wide `dynamicAnalyzer` and a
`tables` array. The analyzer defaults to `Game.LocalizationGenerator` when the
field is omitted. Legacy files containing only the table array still load and
receive the same default without being rewritten. Per-table `dynamicAnalyzer`
fields from older workspaces are ignored.

### `loc.json` field reference

| Field | Required | Meaning |
| --- | --- | --- |
| `key` | Yes | Case-insensitive alias used in references |
| `path` | Yes | Input CSV path relative to the workspace |
| `output` | No | Generated CSV path |
| `istranslator` | No | Set to `true` for translator CSV files |
| `stylize` | No | Enables legacy stylized-reference behavior |
| `style` | No | Applies a configured rich-text style during generation |
| `keyword` | No | Legacy linked-keyword CSV input |
| `linkable` | No | Marks an alias as a normalized link target |
| `linkSource` | No | Marks a format table as a normalized link source |

The root `dynamicAnalyzer` field is optional and must be a non-empty safe
analyzer assembly name without path separators. It controls the one dynamic
artifact for the entire workspace.

The root `gabkit` object is optional. `"gabkit": { "output": "gabkit" }` turns on
GabKit output mode: Generate also writes GabKit rich-text tables, a dynamic
schema, link manifests, `languages.json` and `styles.json` into that directory
(default `gabkit`), and Validate checks every cell against GabKit's rich-text
rules. The Unity outputs are unchanged. See "GabKit Output Mode" in the README.

`linkable.type` is the project-defined target category. A resolved target always
uses its CSV row `Key`; the `Id` column does not affect normalized links.

Every row in a linkable translator table is included by default. To exclude one
row without removing its localization, add `IsLink` after the language and
optional `Dynamic` columns and set that row to `false`. In the Strings
inspector, developers can edit Dynamic and Link target state for one row or a
multi-selection; a dash means the selection contains mixed values. These
properties save immediately and each multi-row change is one Undo action.

`linkSource.type` is the project-defined source category. Lokate takes the first
contiguous ASCII number from each format-row key as the source ID. For example,
`Item1001_name`, `Item1001_des`, and `Item1001-1_des` all contribute to source
item `1001`. Old `idSource` and `idPattern` properties still parse as unknown
JSON fields but are ignored and should be removed.

If keyword links are not needed, remove `linkable` and `linkSource`. The final
localization CSV still generates.

## 8. Register JSON Files in `ref.json`

Create `ref.json`:

```json
[
  {
    "key": "item_const",
    "path": "json/ItemConst.json"
  }
]
```

Create `json/ItemConst.json`:

```json
{
  "items": {
    "1001": {
      "power": 12
    },
    "1002": {
      "power": 20
    }
  }
}
```

The registered key becomes the first segment after `json`:

```text
[json.item_const.items.1002.power]
```

This resolves to:

```text
20
```

If the project does not use JSON references, create:

```json
[]
```

## 9. Define Styles in `style.json`

Create `style.json`:

```json
{
  "info": {
    "color": "#9ce357"
  },
  "warning": {
    "color": "#ff784f",
    "style": "bold"
  },
  "large_note": {
    "color": "#9ce357",
    "style": "bold,italic",
    "size": "120"
  }
}
```

Style entries may contain:

| Field | Purpose |
| --- | --- |
| `color` | Text color |
| `style` | Comma-separated attributes such as `bold,italic` |
| `size` | Project-specific text size |
| `start` | Custom opening output |
| `end` | Custom closing output |

Use style tags inside localization text:

```text
<style.warning>Danger</style>
```

If the project does not use styles, create:

```json
{}
```

Styles can also be viewed and edited from **Tools → Style data**. Style names
live directly at the top level; Lokate does not use separate style themes. A
legacy file with one wrapper object still loads, and saving it from Style data
rewrites it in the flat format.

## 10. Optional Resource CSV Files

Lokate automatically loads every `.csv` file directly under `resource/`.
The filename becomes the lowercase table key.

For example, create `resource/Rarity.csv`:

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN)
common,1,Common,Thường
rare,2,Rare,Hiếm
```

Reference it as:

```text
[rarity#rare]
```

The resource folder is optional. When it is absent, Lokate reports that no
automatic resource tables were loaded.

## 11. Optional Sprite Materials

The Sprites view can display project sprite sheets when the workspace contains
supported sprite metadata and associated image files, such as:

```text
sprites/
└─ ui/
   └─ icons/
      ├─ icon_keyword_spritesheet.png
      ├─ icon_keyword_spritesheet.tpsheet
      └─ icon_keyword_spritesheet.png.meta
```

Lokate supports TexturePacker `.tpsheet` metadata and sliced Unity
`.png.meta` texture metadata (`spriteMode: 2`). The Unity sidecar uses the PNG
with the same name, such as `icon.png.meta` with `icon.png`. Both metadata
formats and their images can be organized at any directory depth beneath
`sprites/`; Lokate preserves those workspace-relative paths in its catalog.
When both formats describe the same named sprite in the same image, the Unity
rectangle is used; sprites present in only one format remain available. Unity
single-sprite textures are not added to the sprite catalog.

Use the repository example for a working sprite-sheet layout:

```text
example/6p05/sprites/
```

If the project has no sprites, the rest of the localization workflow still
works.

## 12. Lokate Syntax Quick Reference

| Syntax | Example | Result |
| --- | --- | --- |
| Placeholder | `{count}` | Preserved for runtime or filled by a format expression |
| CSV reference | `[item#1001]` | Resolves a localization table row |
| Alternate CSV reference | `{item#1001}` | Resolves a localization table row |
| JSON reference | `[json.item_const.items.1001.power]` | Resolves a JSON value |
| Short JSON reference | `[j.item_const.items.1001.power]` | Resolves a JSON value |
| Percent format | `[json.config.rate:P]` | Converts a decimal value to a percentage |
| Decimal padding | `[json.config.id:D3]` | Pads a number, such as `7` to `007` |
| Offset | `[json.config.level:O2]` | Adds an offset |
| Format expression | `[:[item#use_keyword]::Sword::Burning:]` | Substitutes arguments into a template |
| Style | `<style.warning>Danger</style>` | Applies a named rich-text style |

Use the Inspector's **Rendered** area to confirm the final resolved result
before generating.

When editing an existing value, type `json.` in the **Edit Value** text area or
an **Args** field to open JSON path suggestions. Use the arrow keys to move
through the available segments, press **Enter** or **Tab** to insert one, and
press **Escape** to close the suggestions without changing the value. Selecting
a leaf writes the canonical bracketed form, such as
`[json.item_const.items.1001.power]`.

In a format group's **Args** section, type or select the argument in the left
box. The read-only box on its right shows the resolved value for the currently
selected **Preview language**, including values loaded from JSON references.

## 13. Open a Workspace

Start Lokate, then:

1. Select **Home**.
2. Choose **Browse workspace**, or paste the workspace path into the path
   field.
3. Select the folder containing `language.json`.
4. Choose **Open**.

Recent workspaces appear on Home after they have been opened once.

If the workspace does not open, first check that all four root configuration
files exist and contain valid JSON:

```text
language.json
loc.json
ref.json
style.json
```

## 14. Choose Developer or Translator Mode

The role switch is in the top bar.

### Developer mode

Developer mode exposes:

- Editor and Formats
- Workspace validation
- Reference analysis
- Package import and merge
- Publishing
- Final output generation
- Structural editing such as adding or deleting keys

### Translator mode

Translator mode focuses on translator tables and shows **Export my language**
instead of developer generation controls. Use it when a translator should edit
language values without changing project format structure.

The mode is an application workflow aid; filesystem access and source-control
policy should still be managed by the project.

## 15. Navigate the Application

### Home

Use Home to:

- Browse for a workspace.
- Open a path manually.
- Reopen a recent workspace.

### Editor

Editor is the main translation workspace:

1. Select a translator table in the left pane.
2. Search or select a row in the center pane.
3. Each newly opened table starts on English. Use the **Language** selector to
   work in another language while that table remains active.
4. Edit the value in the Inspector.
5. Review **Rendered**, format arguments, styles, and diagnostics.
6. Choose **Save translation**.

The Inspector also stores workflow status, comments, and context separately
from the localization text.

Strings use the same selection model as Windows File Explorer. A plain row
click selects that row and clears the previous selection. Ctrl/Cmd-click toggles
one row without disturbing the others; Shift-click replaces the selection with
the range from the last anchor, while Ctrl/Cmd+Shift-click adds that range. You
can also press a row and drag across the visible list; each row crossed toggles
once, selecting unchecked rows and deselecting checked rows.

The checkbox in the list toolbar selects only rows visible under the current
search and **Filter** choice. Its mixed state indicates that only part of the
visible list is selected.

Use the **Filter** dropdown beside **Language** to show rows with **Missing
localization** in any language cell, or rows **Changed this session** through an
English/source-language edit or newly created string. Undoing the session edit
removes it from the session filter. Choose **All strings** to clear the filter.

When two or more strings are selected, **Translation details** becomes **Bulk
actions**. Choose an AI model and one target language or **All target
languages**, preview the representative effective context if needed, then
generate drafts for the displayed target-cell count. Lokate opens **Review**
with the new drafts selected; no draft changes the CSV files until it is kept
there. Developers can also delete the selected strings after a count-specific
confirmation. Successful deletions are grouped into one Undo action, and any
row that fails remains selected with an error report.

Use **New** to create a key. Double-click a reference or sprite in supported
areas to navigate to its source.

### Formats

Formats is visible in Developer mode. It uses the same three-pane layout as
Editor but lists format tables.

Use it to:

- Inspect generated-row definitions.
- Edit format expressions.
- Test sample arguments.
- Preview the generated value in each language.
- Confirm a table's configured final output.

### Edit an active table in a CSV editor

Translation and Formats include **Open CSV** in the table toolbar. It opens
the active table's configured source CSV in your operating system's default
CSV application; generated output files are never opened by this action.

If the selected Lokate row has an unsaved key or value, choose whether to save
it, discard it, or cancel before continuing. After the CSV opens, Lokate keeps
the workspace on its last loaded state and makes workspace-changing actions
read-only. You can still navigate, search, preview, validate, and inspect
references without loading intermediate CSV saves.

When you have saved and closed the CSV:

1. Return to Lokate.
2. Choose **I closed it — Reload** in the top bar.
3. Lokate reloads the workspace and restores the active table and row when
   they still exist.

If reload reports malformed or missing CSV data, the previous workspace stays
available read-only. Choose **Reopen CSV**, fix and close the file, then choose
**Try reload**. Direct CSV changes appear in Changes as external edits and do
not become Lokate undo entries.

### References

Use References to inspect one localization key:

- Direct outgoing references.
- Reverse incoming references.
- Recursive references.
- Broken references.

Choose **Use current key** to inspect the row selected in Editor or Formats.
Choose an entry and use **Open selected key** to navigate to it.

The top-bar **Refs** action refreshes reference analysis and opens this view.

### JSON

JSON lists files registered by `ref.json`.

Use it to:

- Search registered JSON files.
- Search inside a JSON document.
- Edit JSON with syntax highlighting.
- Revert unsaved changes.
- Save valid JSON with backups.

Lokate disables Save while the JSON text is invalid.

### Style data

Style data lists the rich-text definitions stored in `style.json`. Search by
style name or field value, then select a definition to edit its color, size,
font-style flags, custom opening markup, and custom closing markup. The live
preview updates before save. Use **New style** to add a definition and **Save
changes** to write the full flat style collection with the normal backup and
undo behavior.

`Ctrl/Cmd+F` focuses style search and `Ctrl/Cmd+S` saves pending style changes
while this view is active. Inline style references and command-palette style
results open the matching definition here.

### Sprites

Sprites displays discovered sprite-sheet entries with their names and sizes.
Search for a sprite, select it, and inspect its preview and source sheet.

### Issues

Issues contains workspace validation diagnostics.

Use it to:

- Run **Validate**.
- Search and group issues.
- Inspect errors and warnings.
- Select supported fixes.
- Preview and apply quick fixes.

Errors normally block safe generation. Warnings describe nonblocking
conditions that should still be reviewed.

### Changes

Changes shows:

- Changed keys and cells.
- Missing translations.
- Stale translations after source edits.
- Release differences.
- Pending AI drafts.
- Per-key history.
- Undo and redo history that survives application restarts and includes changes
  made through the command line. Each entry identifies its originating
  frontend.

Initialize history the first time this workflow is used. After publishing a
release, use the release selector to compare current content with that
baseline.

### Settings

Settings contains:

- **AI**: API key, model, and endpoint.
- **Glossary**: canonical terms per language.
- **Game Context**: tone, lore, and rules sent with AI requests.
- **Aliases**: shortcuts for inserting references.
- **Appearance**: theme and local UI settings.
- **Styles**: rich-text definitions from `style.json`.

Choose **Save settings** after making changes.

## 16. Top-Bar Actions

In Developer mode:

| Action | Purpose |
| --- | --- |
| **Validate** | Scan the workspace and open Issues |
| **Refs** | Analyze project references |
| **Import** | Preview and import one translator package |
| **Merge all** | Merge available translator packages |
| **Publish** | Create a versioned localization release snapshot |
| **Generate** | Validate and write final outputs from the green top-bar action |
| **Generate despite errors** | Generate unaffected outputs despite validation errors from the Workspace menu |

`Generate despite errors` appears in the Workspace menu when validation errors
exist. Affected link outputs are skipped rather than replacing valid existing
files with partial data.

In Translator mode:

| Action | Purpose |
| --- | --- |
| **Export my language** | Export the selected translator table/language package |

## 17. Recommended First-Time Workflow

For a new workspace:

1. Choose **Create starter workspace** on the welcome screen.
2. Select a parent folder, confirm the workspace name, and create it.
3. Translate the selected `ready_to_grow` Vietnamese value.
4. Select **Validate** and confirm the intentional missing-translation warning is cleared.
5. Open JSON and Style data to inspect the reference and flat style examples.
6. Select **Generate** and check both CSV files under `final/`.
7. Replace the Pocket Garden rows with project data and add formats, resources, or sprites as needed.
8. Initialize Changes/history if the project will track staleness.
9. Publish a release baseline when the localization is ready.

For a manual workspace, create `language.json`, `loc.json`, `ref.json`,
`style.json`, and matching translator CSV columns as described in the earlier
sections, then open the folder in Developer mode.

For ongoing translation:

1. Edit source text in Developer mode.
2. Review stale cells in Changes.
3. Translate manually or request AI drafts.
4. Accept only reviewed AI drafts.
5. Validate.
6. Generate.
7. Publish the next release.

## 18. Final Output

For the small example, Generate writes:

```text
workspace/
├─ final/
│  ├─ ItemLocalize.csv
│  ├─ ItemLocalize.link.json
│  └─ LokateLinks.g.cs
└─ character-set/
   ├─ en.txt
   ├─ vi-VN.txt
   └─ symbol.txt
```

### Generated localization CSV

`final/ItemLocalize.csv` contains resolved output for every configured
language. Conceptually:

```csv
Key,English(en),Vietnamese (Vietnam)(vi-VN)
Item1001_name,Iron Sword,Kiếm Sắt
Item1001_des,Use Iron Sword to gain Burning.,Dùng Kiếm Sắt để nhận Thiêu Đốt.
Item1002_name,Fire Shield,Khiên Lửa
Item1002_des,Power: 20,Power: 20
```

The exact quoting and rich-text output depend on the project values and style
configuration.

### Generated character sets

`character-set/` contains one UTF-8 letter file per configured language plus a
shared `symbol.txt`. Lokate uses the final parenthesized language code as the
filename, so `English(en)` produces `en.txt` and
`Vietnamese (Vietnam)(vi-VN)` produces `vi-VN.txt`.

Language files contain sorted unique Unicode letters and their combining marks
from fully resolved generated localization values. `symbol.txt` always includes
ASCII digits and printable ASCII punctuation, then adds numbers, separators,
punctuation, symbols, emoji, and private-use glyphs discovered across every
language. Rich-text tags, controls, format characters, and line breaks are
excluded. Font-atlas tooling should combine the selected language file with
`symbol.txt`.

### Generated dynamic localization schema

Translator CSV rows with `Dynamic` set to `true` contribute to one workspace-level
`final/LokateDynamic.[AnalyzerName].additionalfile`. With the default analyzer,
the path is `final/LokateDynamic.Game.LocalizationGenerator.additionalfile`.
Its payload is deterministic UTF-8 JSON and is replaced atomically during
Generate. Marked rows without placeholders remain present with an empty
`params` array. Removing the final marked key clears previously known dynamic
artifacts. Lokate does not emit a generic duplicate or
`LokateDynamic.schema.json`.

For this source row:

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN),Dynamic
Key_1,,Deal {10.0} damage in {3} times.,Gây {10.0} sát thương trong {3} lần.,true
```

the aggregate contains:

```json
{
  "schemaVersion": 1,
  "sourceLanguage": "English(en)",
  "unityAdditionalFile": "final/LokateDynamic.Game.LocalizationGenerator.additionalfile",
  "tables": [
    {
      "key": "combat",
      "source": "translator/CombatTranslator.csv",
      "output": "final/CombatLocalize.csv",
      "entries": [
        {
          "key": "Key_1",
          "value": "Deal {0} damage in {1} times.",
          "params": [
            { "index": 0, "sourceToken": "10.0", "dataType": "float" },
            { "index": 1, "sourceToken": "3", "dataType": "int" }
          ]
        }
      ]
    }
  ]
}
```

Type inference in schema version 1 is deliberately narrow:

- Signed whole samples that fit a 32-bit integer become `int`.
- Finite decimal or exponent samples that fit a 32-bit float become `float`.
- `true` and `false`, in any letter case, become `bool`.
- Ordinary textual samples become `string`.
- Unsupported numeric-looking samples become `unknown` and produce a warning
  without blocking output.

Malformed braces, missing source values, and cross-language placeholder
mismatches are errors. Even forced generation does not publish a dynamic schema
affected by these errors.

For a normal MSBuild Roslyn generator, register the analyzer-specific file:

```xml
<ItemGroup>
  <AdditionalFiles Include="final/LokateDynamic.Game.LocalizationGenerator.additionalfile" />
</ItemGroup>
```

Unity does not preserve custom project-file items. Set the root
`dynamicAnalyzer` to the exact analyzer assembly name; Lokate writes only the
matching `final/LokateDynamic.[AnalyzerName].additionalfile`. The workspace
must be under the Unity project's `Assets` folder for Unity to import it. The
generator reads the JSON payload through
`AdditionalTextsProvider`, which participates in incremental change detection;
the content does not need to be C#.

### Generated link manifest

`final/ItemLocalize.link.json` contains normalized links discovered in the
format rows:

```json
{
  "version": 1,
  "entries": [
    {
      "source": {
        "type": "item",
        "id": "1001"
      },
      "targets": [
        {
          "type": "keyword",
          "id": "106"
        }
      ]
    },
    {
      "source": {
        "type": "item",
        "id": "1002"
      },
      "targets": []
    }
  ]
}
```

The direct references from item `1001` back to item `1001` are exact
self-links and are omitted. Keyword `106` remains as a target.

### Generated C# link data

`final/LokateLinks.g.cs` aggregates all valid link manifests. C# game code can
query it without parsing JSON:

```csharp
using Lokate.Generated;

ReadOnlySpan<int> keywords =
    LokateLinks.GetKeywordTargets(LinkType.Item, 1001);
```

This returns target ID `106` for the example. A target type uses
`ReadOnlySpan<int>` when it has no generated IDs or when all of its generated
IDs fit a C# `int`; otherwise it uses `ReadOnlySpan<string>` and preserves the
original keys. Regeneration can therefore change a numeric-only or empty
accessor from strings to integers.

The source ID must fit a C# `int`. A nonnumeric source remains in
`.link.json` but is skipped from the C# file with a warning.

### Translator package output

**Export my language** creates a package containing:

```text
translate.csv
manifest.json
```

The package is for translation exchange, not game runtime input.

### Lokate project metadata

As the tools are used, Lokate may create:

```text
.lokate/
├─ history/                   Tracked edit history
├─ releases/                  Published release snapshots
├─ ai/                        AI context, glossary, drafts, and local settings
├─ lokate.db                  Local workflow metadata
├─ cache/                     Disposable derived cache
├─ snapshots/                 Local safety snapshots
├─ imports/                   Local package imports
└─ exports/                   Local package exports
```

Credentials, databases, caches, snapshots, imports, and exports are
machine-local and should not be committed.

Keep that policy beside the metadata by adding `.lokate/.gitignore`:

```gitignore
# Ignore machine-local Lokate state.
lokate.db
lokate.db-*
cache/
snapshots/
imports/
exports/

# Keep project metadata tracked.
!.gitignore
!history/
!history/**
!releases/
!releases/**
!ai/
!ai/**
ai/local_settings.json
ai/secrets.json
```

Lokate checks this file when a workspace opens. If the file is missing,
incomplete, unreadable, or hides tracked project metadata, a persistent notice
shows the corrective block. When the file is missing, select **OK** to create it
with the displayed rules. If a file already exists but needs corrections, OK
only dismisses the notice so Lokate never overwrites user-authored rules. A
failed creation keeps the notice open and reports the error. Guidance returns
the next time the workspace is explicitly opened until its rules are compliant.

Workspaces created with **Create starter workspace** already include this file.

## 19. Keyboard and Navigation Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl/Cmd+K` | Open the command palette |
| `Ctrl/Cmd+F` | Focus search in the active view or modal |
| `Ctrl/Cmd+S` | Save the active editable view |
| `Ctrl/Cmd+N` | Create a new localization key |
| `Ctrl/Cmd+Enter` | Generate outputs in Developer mode |
| `Alt+Left` | Navigate back |
| `Alt+Right` | Navigate forward |
| `Escape` | Close the active popup or modal |

The command palette can search actions, tabs, tables, rows, references, JSON
paths, sprites, styles, and recent workspaces.

### Focus Rail navigation

Lokate uses one left-side Focus Rail for the complete workflow:

- **Overview** shows workspace readiness and the next recommended action.
- **Translation** opens the string index and translation editor.
- **Quality** lists validation issues and available quick fixes.
- **Review** compares changed translations and prepares releases in Developer
  mode.
- **Tools** expands to Translation, Formats, References, JSON data, Style data,
  and Sprites. It stays in the state you choose when you click elsewhere or
  open a tool; click **Tools** again or press `Escape` from within it to close it.
- **Settings** stays anchored at the bottom of the rail.

At desktop widths the rail shows icons and labels. It switches to an icon rail
in smaller windows, and its manual collapsed state is remembered locally.
The refresh button beside the workspace name reloads the selected table while
you are in Translation or Formats. In every other view it reloads the complete
workspace. Lokate asks before refresh would discard unsaved work, and the
control is unavailable while a CSV is open for external editing.

Select **Table** in Translation to open the searchable table browser. Select
**Context** beside a string to reveal validation, style usage, AI drafts, and
workflow details. Context docks at wide widths, overlays the editor at medium
widths, and becomes a bottom sheet in narrow windows.

### Accessibility and compact windows

- Current navigation, selected modes, settings sections, and list selections
  are exposed to assistive technology as well as highlighted visually.
- All primary controls show a keyboard focus indicator. Arrow keys move within
  supported toolbars, lists, and result panes while keeping the active item in
  view.
- At narrow window sizes, the Focus Rail remains available as an icon rail,
  multi-pane tools reflow vertically, contextual detail becomes a bottom
  sheet, and dialogs fit within the available viewport.
- Lokate follows the operating system's reduced-motion and increased-contrast
  preferences. The Appearance settings continue to provide all supported dark
  and light themes.

## 20. Common Problems

### The workspace does not open

Check:

- The selected path is the workspace root.
- All four root configuration files exist.
- Every JSON file is valid JSON.
- Every configured `path` exists.
- CSV files are readable UTF-8 files.

### A language is missing

Make the language name identical in:

- `language.json`
- Every translator CSV header

Remember that the first language is always the source language.

### A reference is broken

Check:

- The alias exists in `loc.json` or is an automatic resource-table key.
- The referenced row `Key` exists.
- A JSON alias exists in `ref.json`.
- The JSON path uses the registered alias, not the filename.

Use References and Issues to locate the failure.

### Generate creates CSV but no `.link.json`

Check:

- The format table has an `output`.
- It has a valid `linkSource`.
- Link-producing format-row keys contain the intended numeric source ID.
- Referenced target aliases have `linkable`.
- No blocking link validation error exists.

### The C# file does not contain one source

The source ID probably cannot convert to a signed 32-bit integer. It remains
available in `.link.json` but is intentionally skipped from
`LokateLinks.g.cs`.

### A translation became stale

The source text changed after the target translation was last associated with
that source revision. Review the target in Changes, update it, and refresh the
baseline as appropriate.

### AI actions are unavailable or fail

Open **Settings → AI** and confirm the local API key, model, and base URL.
AI output is a draft until it is explicitly accepted.

## 21. Related Documentation

- [Lokate System Guide](LOKATE_SYSTEM_GUIDE.md)
- [Keyword and Link System Design](../task/KEYWORD_LINK_SYSTEM.md)
- [AI Localization Workflow](../task/AI_LOCALIZATION_WORKFLOW.md)
- [Example Workspace](../example/6p08)

