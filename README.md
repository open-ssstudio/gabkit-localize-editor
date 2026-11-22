# GabKit Localize Editor

GabKit Localize Editor is a desktop localization workspace manager for
developer-owned source strings and per-language translator workflows. It keeps
the CSV workspace files as the source of truth and adds validation, preview,
reference analysis, GabKit output generation, translator package exchange,
workflow metadata, AI draft localization, release history, and a Tauri/Svelte
desktop app. Its only output is the file set GabKit's `loc-bake` reads; there is
no Unity, TextMeshPro or C# output any more.

Naming: the product is "GabKit Localize Editor". The crates (`lokate-*`), the
CLI binary (`lokate`) and the `.lokate/` workspace folder keep their old names,
because renaming them changes paths every existing workspace and script depends
on, for no user-visible gain.

Documentation:

- [Usage Guide](docs/LOKATE_USAGE_GUIDE.md): prepare inputs, configure
  languages, navigate the application, and understand generated outputs.
- [System Guide](docs/LOKATE_SYSTEM_GUIDE.md): install dependencies,
  understand the architecture, develop, test, and build.

## Workspace Layout

The editor reads a compatibility-first workspace containing:

- `language.json`
- `loc.json`
- `ref.json`
- `style.json`
- optional `resource/*.csv`
- configured translator and format CSV files
- configured JSON reference files (game data)
- the generated `gabkit/` directory (the name is `gabkit.output` in `loc.json`)
- `.lokate/lokate.db` and `.lokate/snapshots/` after initialization or edits

The first language in `language.json` is treated as the source language.
Workspaces written for the Unity-era Lokate still load: `dynamicAnalyzer`, a
table's `output` path and any `final/` or `character-set/` files are ignored (a
table's `output` still names its export, see below, and its directory stays off
limits to the GabKit output), and each ignored setting is reported as a
`deprecated_setting` warning. A table's `keyword` path is still read: it marks a
format table as a link source (see Normalized Link Manifests). `"gabkit": null`
loads as no `gabkit` setting.

## Implemented Features

- Loads configured translator tables, format tables, resource CSV tables, JSON
  references, styles, and language metadata.
- Parses inline localization syntax:
  - placeholders: `{name}`, with a number format `{10.0:F1}`
  - CSV references: `{table#key}`
  - JSON references: `[json.file.path]` and `[j.file.path]`
  - JSON formats: `:P`, `:D<number>`, `:O<number>`
  - format expressions: `[:format::{0}:]`
  - style tags: `<style>`, `<style.name>`, `</style>`
- Validates malformed syntax, missing translations, placeholder mismatches,
  broken CSV/JSON/style references, unused keys, reference cycles, and every
  cell GabKit rich text would reject.
- Generates the GabKit files: `languages.json`, `<Table>.csv`, `dynamic.json`,
  `<Table>.links.json` and `styles.json`.
- Turns every JSON game-data reference into a GabKit runtime argument.
- Scans configured format tables for project-defined linkable references and
  generates normalized `.links.json` manifests.
- Creates snapshots before overwriting generated or edited CSV files.
- Exports one translator table/language as a package with `translate.csv` and
  `manifest.json`, and imports and merges translator packages with stale-source
  and target-conflict checks.
- Stores per-row workflow metadata in SQLite, Git-friendly history, release
  snapshots, AI context and glossary files under tracked `.lokate/` folders.
- Detects target-language cells that are stale against the current source text.
- Creates AI-backed translation drafts through either an OpenAI API key or a
  signed-in ChatGPT subscription. Drafts must be reviewed before they are
  accepted into the canonical CSV files.
- Provides a desktop editor for opening workspaces, browsing tables and rows,
  editing translations, previewing the final text with sample values for
  runtime arguments, checking references, validating issues, exchanging
  packages, reviewing changes, generating AI drafts, and generating the output.
- Creates a safe English/Vietnamese starter workspace from the welcome screen.

## GabKit Output

Generate writes into `gabkit.output` of `loc.json`, a directory relative to the
workspace root that defaults to `gabkit`:

```json
{
  "gabkit": { "output": "gabkit" },
  "tables": [
    {
      "key": "ui",
      "path": "translator/UITranslator.csv",
      "export": "UI",
      "istranslator": true
    }
  ]
}
```

Files are UTF-8 without BOM and with LF line endings:

- `languages.json`: `"generator": "lokate"` (the marker that lets a later run trust the
  file), the locale list, source first, and `tables`, the sorted names of the table files
  written beside it. The code is the trailing `(code)` of the `language.json`
  entry and the name is the rest. A locale also carries `"number": {"decimal",
  "group", "percent"}` when the language is in the built-in table (see Number
  formats); a language outside it has no `number`, and GabKit uses its defaults.
- `<Table>.csv` for every table with an `export` name. The header is
  `Key,<code>,...`. An empty cell is a missing translation and `\e` is an
  intentionally empty string: the editor has no explicit marker, so a cell is
  `\e` when its source text is empty and empty when only the translation is.
  A whitespace-only cell is kept as it is.
- `dynamic.json`: the version 1 dynamic schema with `sourceLanguage` as the
  language code (`en`), `output` pointing at the GabKit table file, `value` in
  GabKit rich text and one `params` entry per runtime argument.
- `<Table>.links.json`: the normalized link manifest of each link source table.
- `styles.json`: `style.json` as `{ "version": 1, "styles": { name: { color,
  bold, italic, size } } }`; `color` is `#RRGGBB` or `#RRGGBBAA` and `size` is
  `N%` or `Nem`.

A table is exported when it has `export` (a name made of letters, digits, `_`
and `-`) in `loc.json`. A legacy `output` such as `final/UILocalize.csv` still
names it (`UI`: the file stem without `Localize`) and warns. Tables without an
export are still resolvable through references; they just have no file.

### Runtime arguments

A JSON game-data reference is not baked into the text. `[json.file.path(:FMT)]`
exports as `{k(:SPEC)}`: GabKit formats the value when the game runs, so the text
follows the data and the player's language. The index `k` is numbered after the
row's own placeholders (`{0}`, `{1}` for `{10.0}`, `{3}`) and the row becomes
dynamic. `:P`, `:D<w>` and `:O<k>` map one to one; with no format the value is
printed as it is. In `dynamic.json` such a parameter looks like:

```json
{ "index": 0, "sourceToken": "0.25", "dataType": "float",
  "source": "json.item_const.item_1001.Chance" }
```

`sourceToken` is the value in the JSON file now (it is also the preview sample)
and `dataType` follows that value: a whole number is `int` (64-bit signed), another
number `float`, then `bool` or `string`. A reference with a `:F`, `:P` or `:N`
format is always `float` (so the accessor does not change when a value goes from
1 to 1.5); `:D` and `:O` stay `int`. The JSON file must still be a reference in
`ref.json`. A reference used twice with the same format shares one index. Every
language of a row must use each JSON reference (with its format) as often as the
source does: the arguments are compared as a multiset, so a translation that
drops, adds or repeats one is `gabkit_json_argument_mismatch`. The same counting
applies to icons and links (`gabkit_icon_mismatch`, `gabkit_link_mismatch`). A
reference to null, an object, an array or a whole number outside the 64-bit signed
range is
`gabkit_json_argument_type`; a bad format, or a number format on a string, or
`:D`/`:O` on a decimal is `gabkit_json_argument_spec`. A reference whose
path is not in the JSON file is `missing_json_path` (or `missing_json_file`), in
the preview and at export. CSV references (`{table#key}`) still resolve at export,
and the preview shows the final text with the current JSON value formatted for the
preview language, rounded from the exact binary value as GabKit does (`1.005`
with `F2` is `1.00`). A number with no format previews as GabKit prints it, so a
JSON `1.0` shows `1`. In a format expression, a template placeholder that has a
format (`{0:P}`) keeps it and applies it to the JSON reference that fills it.

The JSON references of a format template (`[:{0} at [json.x:P]::[json.y]:]`) are resolved after the
arguments are filled in, so the preview and the export give the same text. A dynamic row whose text
uses an argument index that has no parameter (a literal
`{0}` next to JSON references numbered from 1, say) is
`gabkit_dynamic_parameter_gap`. Known limitation: `<uppercase>` or `<lowercase>`
around a string JSON argument cannot change the runtime value, so it applies to
the sample only.

### Number formats

Author placeholders take the same specifiers: `{10.0:F1}` exports as
`{0:F1}` with the sample `10.0` kept in `dynamic.json`. The GabKit specifiers are
`F<d>` (fixed, d 0 to 6), `P` / `P<d>` (percent), `N` / `N<d>` (grouped),
`D<w>` (zero padded integer, w 1 to 9) and `O<k>` (signed integer offset). A
translation must keep the source's specifier for each argument
(`gabkit_argument_spec_mismatch`; the translation is still mapped to the source's
index), and a specifier needs a number sample (`gabkit_argument_spec_type`; `D` and
`O` need a whole number). The specifier grammar is GabKit's own, byte for byte
(`F01`, `D03`, `O+2` and `O-0` are errors). An `F`, `P` or `N` argument is a
`float` in `dynamic.json` even when its sample is a whole number.

`languages.json` carries the symbols GabKit formats with, from a table built into
the editor (looked up by the exact lowercase language code):

| Languages | decimal | group | percent |
| --- | --- | --- | --- |
| en, ja, ko, zh, th, ms, es-MX | `.` | `,` | `{}%` |
| vi, id, it, pt, nl | `,` | `.` | `{}%` |
| de, da, es | `,` | `.` | `{}` NBSP `%` |
| tr | `,` | `.` | `%{}` |
| fr | `,` | U+202F | `{}` NBSP `%` |
| ru | `,` | NBSP | `{}` NBSP `%` |
| pl | `,` | NBSP | `{}%` |

A bare language (`fr`) and a listed region (`fr-FR`, `pt-BR`, `es-MX`) get their
symbols. A region that is not listed (pt-PT, de-CH, fr-CA, es-AR, ...) gets no
`number`, so GabKit uses its defaults rather than a guess. Hindi is not modelled
either (its digit grouping is not every three digits). The minimum grouping digits
of es, pl and pt-PT (CLDR groups 4-digit numbers only from 5 digits) are not
modelled. The symbols follow the GabKit baker's rules: no digits or control
characters, and `decimal` differs from `group`.
The French narrow no-break space needs a font that has U+202F.

### Directory safety

The output directory is the editor's: it must be dedicated to this output.
Generate rejects (`gabkit_output_invalid`) `resource`, anything under
`.lokate/` or `resource/`, any directory that holds a table source, a resource
table, a legacy output, a JSON source from `ref.json`, and any output whose path
has a symbolic link in it; `translator/gabkit` is fine, `translator` is not.
Before each write it also checks that the real path of the file is not a
workspace-owned file (a symlinked `gabkit/UI.csv` pointing at a legacy output is
skipped with a `gabkit_output_invalid` warning).

Generate deletes only what an earlier run wrote, found through the previous
`languages.json`, and only when that file has `"generator": "lokate"`: `<T>.csv`
and `<T>.links.json` for a table `T` it lists that this run no longer produces,
and `<T>.links.json` for a listed table that stays but has no link manifest this
run. It also removes `dynamic.json` only then; otherwise it keeps it and warns
`gabkit_stale_kept`. It never removes an unlisted file or a symlink and never
scans the directory, so a renamed table leaves no stale file and a hand-made file
beside the output is safe. `generate --check` reports such a listed stale file as
drift (`stale_files`, present only when not empty) without deleting it.

### Rich text

Cells use GabKit's strict rich-text grammar: `<b> <i> <style=name> <color=...>
<size=N%|Nem> <icon=name/> <link=id> <fx=name> <nobr>`, `{0}` to `{9}`
arguments, and `\<`, `\{`, `\\` escapes. Styles stay as `<style=name>` rather
than expanding to colors (styles are kept in the editor and in `styles.json`),
`<sprite name=X>` becomes `<icon=X/>`, `<br>` becomes a newline, `<#RRGGBB>`
becomes `<color=#RRGGBB>` (closed by `</color>`), and `<uppercase>` and
`<lowercase>` are applied to the text (`tr` and `az` columns use the dotted and
dotless `i`). In the source text a `\<`, `\{` or `\\` is already the GabKit
escape and passes through; any other backslash is doubled, and a literal `<` or
`{` in prose is escaped. `[[directive]]` text passes through.

### Validation codes

`lokate validate` adds one error per bad cell, with the table, key and language
(a format row has one text for every language, so an issue it has everywhere is
reported once, without a language). Every `gabkit_*` code:

| Code | Level | Meaning |
| --- | --- | --- |
| `gabkit_unsupported_tag` | error | a tag GabKit rich text does not have |
| `gabkit_unbalanced_tag` | error | an unclosed, unopened or badly nested tag |
| `gabkit_unknown_style` | error | `<style=x>` with no `x` in `style.json` |
| `gabkit_argument_index` | error | an argument above `{9}` |
| `gabkit_argument_spec` | error | a number specifier GabKit does not have, such as `{0:Q}` |
| `gabkit_argument_spec_mismatch` | error | a translation writes another specifier than the source for the same argument |
| `gabkit_argument_spec_type` | error | a number specifier on a string or bool sample, or `D`/`O` on a decimal |
| `gabkit_json_argument_mismatch` | error | a translation uses a JSON reference (with its format) a different number of times than the source |
| `gabkit_icon_mismatch`, `gabkit_link_mismatch` | error | a translation uses an icon or link a different number of times than the source |
| `gabkit_duplicate_key` | error | the same key twice in one table; `loc-bake` rejects it and the second row is skipped |
| `gabkit_dynamic_parameter_gap` | error | a dynamic row uses an argument index that has no parameter |
| `gabkit_dynamic_parameter_unused` | error | a dynamic entry has a parameter whose `{k}` is not in the source text |
| `gabkit_dynamic_skipped` | warning | a dynamic entry with errors is left out of `dynamic.json` (the rest of the file is still written) |
| `missing_json_path`, `missing_json_file` | error | a JSON reference that does not resolve |
| `link_source_without_export` | warning | a link source has no `export`, so no `.links.json` is written |
| `invalid_link_export` | error | a link source's export is not a GabKit table name |
| `gabkit_json_argument_type` | error | a JSON reference to a null, object, array or a whole number outside 64 bits |
| `gabkit_json_argument_spec` | error | a JSON reference format that does not fit the value |
| `gabkit_unescaped_character` | error | a `{name}` placeholder or a `<` that starts an unclosed tag; write `\{` or `\<` in the source |
| `gabkit_invalid_tag` | error | a tag with a bad or missing value: color, size, name, sprite |
| `gabkit_invalid_output` | error | the converted cell fails the GabKit parser check (an editor defect) |
| `gabkit_output_invalid` | error | `gabkit.output` is empty, absolute, leaves the workspace or is not a directory dedicated to GabKit output |
| `gabkit_duplicate_language` | error | two languages give the same code |
| `gabkit_invalid_table_name` | error | an export is not a GabKit table name |
| `gabkit_table_name_collision` | error | two tables give the same GabKit table name |
| `gabkit_dynamic_table_without_output` | error | a table with dynamic rows has no export |
| `gabkit_dynamic_parameter_type` | error | a dynamic parameter has no int, float, bool or string type |
| `gabkit_invalid_style_name` | error | a style name GabKit cannot use |
| `gabkit_serialize` | error | a GabKit JSON file could not be serialised |
| `gabkit_style_custom_markup` | warning | a style `start`/`end` that `styles.json` cannot carry |
| `gabkit_style_invalid_color` | warning | a style color that is not `#RRGGBB(AA)` |
| `gabkit_style_unsupported_property` | warning | a style property other than bold or italic |
| `gabkit_style_invalid_size` | warning | a style size that is not `N%` or `Nem` |
| `deprecated_setting` | warning | a Unity-only setting in `loc.json` that is now ignored |

Generate also reports the warnings `gabkit_dynamic_skipped` (dynamic errors
blocked `dynamic.json`), `gabkit_stale_removed` (a stale table file was removed)
and `gabkit_stale_kept` (a `dynamic.json` that no `languages.json` of this
editor describes was kept). A `gabkit` value in `loc.json` that is not an object
with a string `output` fails to load with a message that names it.

`example/gabkit-demo` covers styles, sprites, dynamic entries, a JSON reference
with `:P`, a `{12.34:F1}` placeholder, links, missing translations and escapes;
its `gabkit/` folder is the golden output a test compares against.

## Dynamic Keys

Set the optional `Dynamic` CSV column to `true` for a key whose placeholders
GabKit should know as typed runtime arguments. Rows that read JSON data are
dynamic without the flag. All dynamic rows of all exported tables go into one
`dynamic.json`:

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN),Dynamic
Key_1,,Deal {10.0} damage in {3} times.,Gây {10.0} sát thương trong {3} lần.,true
```

```json
{
  "key": "Key_1",
  "value": "Deal {0} damage in {1} times.",
  "params": [
    { "index": 0, "sourceToken": "10.0", "dataType": "float" },
    { "index": 1, "sourceToken": "3", "dataType": "int" }
  ]
}
```

Signed 64-bit whole samples are `int`, finite decimal or exponent samples `float`,
case-insensitive `true`/`false` samples `bool`, and ordinary text `string`.
Unsupported numeric-looking samples are `unknown` and an error
(`gabkit_dynamic_parameter_type`). Repeated identical samples use one positional
argument.

## Normalized Link Manifests

Projects can mark translator aliases as relationship targets and format tables
as relationship sources in `loc.json`:

```json
{
  "key": "item",
  "path": "translator/ItemTranslator.csv",
  "istranslator": true,
  "linkable": { "type": "item" }
}
```

```json
{
  "key": "ItemLocalize",
  "path": "format/ItemFormat.csv",
  "export": "Item",
  "linkSource": { "type": "item" }
}
```

A link source needs an `export`; Generate then writes `gabkit/Item.links.json`:

```json
{
  "version": 1,
  "entries": [
    {
      "source": { "type": "item", "id": "1001" },
      "targets": [
        { "type": "item", "id": "1002" },
        { "type": "buff", "id": "201" }
      ]
    }
  ]
}
```

For backward compatibility, a non-translator format entry with a `keyword` CSV
path is treated as a link source, and `stylize: true` aliases as linkable
targets; explicit `linkable` and `linkSource` settings override this. Targets
always use the referenced CSV row key. Sources use the first contiguous number
in each format-row key, so name, description and variant rows that share that
number contribute to one source. Every row of a `linkable` table is a target;
an `IsLink` column with `false` opts a row out. Only direct references in the
owning format row are collected, including those in its format-expression
arguments.

## Desktop App

The desktop app lives in `crates/lokate-desktop`.

```sh
cd crates/lokate-desktop
npm install
npm run tauri -- dev
```

For the browser-only frontend preview:

```sh
cd crates/lokate-desktop
npm run dev -- --host 127.0.0.1
```

Tauri uses `http://localhost:1420` as its dev URL.

Open `Settings -> AI` to choose an AI provider:

- `OpenAI API key` uses the OpenAI Responses API and stores the workspace-local
  key, model, and base URL in ignored `.lokate/ai/local_settings.json`.
- `ChatGPT subscription` signs in through an isolated Codex App Server profile,
  fetches the models available to that account, and uses the selected
  subscription model for drafts, batch updates, glossary work, and game-context
  generation. This option requires the Codex CLI to be installed and available
  as `codex`, or configured through `LOKATE_CODEX_BIN`.

ChatGPT authentication is stored outside the workspace in the editor's local app
data. It does not reuse or modify the user's normal Codex CLI profile.

On Windows, the editor prefers the native executable from an npm-installed
`@openai/codex` package, then `codex.cmd`, then a Codex executable available on
`PATH`. If automatic discovery selects the wrong installation, set
`LOKATE_CODEX_BIN` to the full path of the desired `codex.exe` or `codex.cmd`.
Startup errors include the resolved command, process exit status, and recent
Codex diagnostics.

## Headless CLI

Build the command-line binary without the desktop frontend:

```sh
cargo build -p lokate-cli
```

Run validation or check generated outputs without opening the app:

```sh
cargo run -p lokate-cli -- --workspace example/gabkit-demo validate
cargo run -p lokate-cli -- --workspace example/gabkit-demo generate --check
```

`--json` emits machine-readable results. Validation errors and generated-output
drift exit non-zero, making these commands usable as CI gates. The desktop and
CLI share the same workspace orchestration in `lokate-app`.

## Windows Build Notes

This repository is currently set up for the Windows GNU Rust toolchain. The
Tauri crate should build its Rust library as an `rlib` only:

```toml
[lib]
name = "lokate_desktop_lib"
crate-type = ["rlib"]
```

Building `cdylib` with MinGW can fail with an `export ordinal too large` linker
error because the generated DLL export table becomes too large.

Tauri also requires `crates/lokate-desktop/src-tauri/icons/icon.ico` for Windows
resource generation.

In CI, use the GNU Rust host toolchain, not only the GNU target on an MSVC host.
Tauri's build script emits the Windows resource file from the host toolchain; an
MSVC host can produce `resource.lib`, which the MinGW linker rejects.

## CI/CD

The GitHub Actions workflow in `.github/workflows/release-build.yml` runs on
pushes to `main` and manual dispatch. It builds the Windows desktop and CLI
executables, uploads them together in a zipped artifact, generates a changelog
from the pushed commit range, and posts the build result to Discord.

Set the repository secret `DISCORD_WEBHOOK` to the Discord channel webhook URL
before relying on notifications.

## Crates

- `lokate-core`: workspace loading, parsing, validation, reference analysis,
  preview, GabKit generation, number formats, package export/import, and CSV writes.
- `lokate-ai`: OpenAI request and response shaping for reviewable drafts.
- `lokate-db`: SQLite metadata for row workflow state and package history.
- `lokate-app`: shared workspace sessions, orchestration, and undo history.
- `lokate-cli`: headless commands for validation, generation, exchange, and
  automation.
- `lokate-desktop`: Tauri backend plus Svelte frontend.

## Current Limitations

- Workspace files remain the canonical storage format; SQLite stores local
  workflow metadata only. Git-friendly history, release, glossary, context, and
  AI draft files live under `.lokate/history`, `.lokate/releases`, and
  `.lokate/ai`.
- Import refuses packages with stale source strings or target conflicts; use
  `import-preview` to inspect conflicts first.
- Translator package CSV uses a generic `TargetLanguage` column rather than the
  target language name.
- Reference analysis reports unused keys broadly across loaded tables.
- The desktop chip editor is an editing aid; canonical inline syntax is still
  written to CSV files.
