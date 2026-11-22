# Lokate

Lokate is a desktop localization workspace manager for developer-owned source
strings and per-language translator workflows. It keeps the existing CSV
Localizer workspace files as the source of truth, while adding validation,
preview, reference analysis, generation, translator package exchange, workflow
metadata, AI draft localization, release history, and a Tauri/Svelte desktop
app.

Documentation:

- [Lokate Usage Guide](docs/LOKATE_USAGE_GUIDE.md): prepare inputs, configure
  languages, navigate the application, and understand generated outputs.
- [Lokate System Guide](docs/LOKATE_SYSTEM_GUIDE.md): install dependencies,
  understand the architecture, develop, test, and build Lokate.

## Workspace Layout

Lokate currently reads a compatibility-first workspace containing:

- `language.json`
- `loc.json`
- `ref.json`
- `style.json`
- optional `resource/*.csv`
- configured translator and format CSV files
- configured JSON reference files
- generated `final/*.csv` outputs
- generated `character-set/*.txt` per-language letter sets and shared symbols
- optional generated `final/*.link.json` normalized relationship manifests
- optional generated `final/LokateLinks.g.cs` compiled relationship data
- optional generated `final/LokateDynamic.[AnalyzerName].additionalfile`
  dynamic localization metadata
- optional generated `gabkit/` directory when GabKit output mode is enabled
- `.lokate/lokate.db` and `.lokate/snapshots/` after initialization or edits

The first language in `language.json` is treated as the source language.

## Implemented Features

- Loads configured translator tables, format tables, resource CSV tables, JSON
  references, styles, and language metadata.
- Parses inline localization syntax:
  - placeholders: `{name}`
  - CSV references: `{table#key}`
  - JSON references: `[json.file.path]` and `[j.file.path]`
  - JSON formats: `:P`, `:D<number>`, `:O<number>`
  - format expressions: `[:format::{0}:]`
  - style tags: `<style>`, `<style.name>`, `</style>`
- Validates malformed syntax, missing translations, placeholder mismatches,
  broken CSV/JSON/style references, unused keys, and reference cycles.
- Generates final translator CSV files from configured outputs.
- Generates deterministic UTF-8 per-language letter sets plus a shared
  `character-set/symbol.txt` from resolved visible text.
- Scans configured format tables for project-defined linkable references and
  generates normalized `.json` companions.
- Aggregates all link manifests into `final/LokateLinks.g.cs` for allocation-free
  C# access by source type and integer source ID.
- Generates a versioned aggregate schema for per-key dynamic translator strings,
  including compiled source values and inferred positional parameter types.
- Creates snapshots before overwriting generated or edited CSV files.
- Exports one translator table/language as a package with `translate.csv` and
  `manifest.json`.
- Imports translator packages with stale-source and target-conflict checks.
- Stores per-row workflow metadata in SQLite: status, comment, context,
  screenshot path, and update timestamp.
- Stores Git-friendly localization history, release snapshots, AI context,
  glossary files, and AI draft metadata under tracked `.lokate/` folders.
- Detects target-language cells that are stale against the current source text.
- Creates AI-backed translation drafts through either an OpenAI API key or a
  signed-in ChatGPT subscription. Drafts must be reviewed before they are
  accepted into the canonical CSV files.
- Provides a desktop editor for opening workspaces, browsing tables and rows,
  editing translations, previewing rendered values, checking references,
  validating issues, exporting/importing packages, merging packages, reviewing
  changes, generating AI drafts, and generating outputs.
- Creates a safe English/Vietnamese starter workspace with small CSV, JSON
  reference, flat rich-text style, and dynamic localization examples directly
  from the welcome screen.

## Dynamic Localization Schema

Set the optional `Dynamic` CSV column to `true` for each key that downstream
tools should consume. Missing, blank, or `false` values are not included. All
marked keys across all translator tables are aggregated into one additional
file. `dynamicAnalyzer` is one workspace setting in the canonical `loc.json`
object. It defaults to `Game.LocalizationGenerator` when omitted, including for
legacy array-form workspaces:

```json
{
  "dynamicAnalyzer": "Game.LocalizationGenerator",
  "tables": [
    {
      "key": "combat",
      "path": "translator/CombatTranslator.csv",
      "output": "final/CombatLocalize.csv",
      "istranslator": true
    }
  ]
}
```

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN),Dynamic
Key_1,,Deal {10.0} damage in {3} times.,Gây {10.0} sát thương trong {3} lần.,true
```

Given source text `Deal {10.0} damage in {3} times.`, Generate writes the
following JSON entry inside the dynamic `.additionalfile`:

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

Version 1 infers signed 32-bit whole samples as `int`, finite decimal or exponent
samples as `float`, case-insensitive `true`/`false` samples as `bool`, and
ordinary text samples as `string`. Unsupported numeric-looking samples remain
in the schema as `unknown` and produce a validation warning. Marked rows without
placeholders remain in the schema with an empty `params` array. Repeated
identical samples use one positional parameter, matching translator CSV
generation.

Malformed syntax and source/translation placeholder mismatches remain blocking.
Lokate always uses Unity's required `Filename.[AnalyzerName].additionalfile`
convention and writes
`final/LokateDynamic.Game.LocalizationGenerator.additionalfile` with the
default setting. It does not write a generic duplicate or `.schema.json`. A
Roslyn incremental generator can observe content changes through
`AdditionalTextsProvider`; the payload remains JSON despite its compiler-facing
extension.

## Normalized Link Manifests

Projects can mark translator aliases as relationship targets and format tables
as relationship sources in `loc.json`:

For the complete configuration, normalization, output, runtime API, and
performance design, see
[Keyword and Link System Design](task/KEYWORD_LINK_SYSTEM.md).

```json
{
  "key": "item",
  "path": "translator/ItemTranslator.csv",
  "istranslator": true,
  "linkable": {
    "type": "item"
  }
}
```

Existing projects do not have to add these fields immediately. For backward
compatibility, a non-translator format entry with a `keyword` CSV path is
treated as a link source, and `stylize: true` aliases are treated as linkable
targets. Explicit `linkable` and `linkSource` settings override this inference.
Targets always use the referenced CSV row key. Sources use the first contiguous
number in each format-row key, so name, description, and variant rows that share
that number contribute to one source.

Every row in a `linkable` translator table is a target by default. Add the
optional `IsLink` column when one row must remain localizable but stay out of
generated relationship data. Missing or blank values inherit linked status;
only an explicit `false` opts out:

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN),IsLink
106,,Water,Nước,false
```

Opted-out rows remain in ordinary localization output but are absent from both
`.link.json` target lists and `LokateLinks.g.cs` target arrays.

```json
{
  "key": "ItemLocalize",
  "path": "format/ItemFormat.csv",
  "output": "final/ItemLocalize.csv",
  "linkSource": {
    "type": "item"
  }
}
```

When Generate runs, `final/ItemLocalize.csv` gets a
`final/ItemLocalize.link.json` companion. The localization output's base name
is preserved and the `.link.json` suffix identifies the file as a link
manifest:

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

Only direct references in the owning format row are collected. References
inside that row's format-expression arguments count as direct; links hidden
inside a separately referenced shared template do not. Existing `keyword` CSV
paths are legacy project data and are not overwritten.

The same Generate action also writes `final/LokateLinks.g.cs`. It contains a
project-derived `LinkType` enum, internal source entries, and a separate target
array for every project link type. Consumers request one target type directly
without retrieving a source entry or loading JSON:

```csharp
ReadOnlySpan<int> keywords =
    LokateLinks.GetKeywordTargets(LinkType.Item, 1001);

ReadOnlySpan<int> linkedItems =
    LokateLinks.GetItemTargets(LinkType.Item, 1001);
```

The generated lookup uses enum and integer switches to find a private
`LinkEntry`, then slices the requested type-specific target array through its
generated `Range`. The span slice does not copy or allocate. Sources whose IDs
do not fit a C# `int` are skipped with a validation warning; valid sources
still generate normally. Each target type uses `int[]` and `ReadOnlySpan<int>`
when it has no targets or every target ID fits a C# `int`; mixed, nonnumeric,
and out-of-range target types use strings and preserve their original IDs. C#
arrays cannot be `const`, so generated arrays are `private static readonly` and
only read-only spans are exposed. Regenerating can change a numeric-only or
empty accessor from `ReadOnlySpan<string>` to `ReadOnlySpan<int>`.

## GabKit Output Mode

A workspace can also feed GabKit, the Zig engine's localization baker, with
GabKit rich text instead of Unity TMP. The mode is opt-in per workspace in
`loc.json`; without it nothing changes, and the Unity outputs stay
byte-identical either way:

```json
{
  "gabkit": { "output": "gabkit" },
  "tables": []
}
```

`output` is a directory relative to the workspace root and defaults to
`gabkit`. Generate then writes, as UTF-8 without BOM and with LF line endings:

- `languages.json`: `"generator": "lokate"` (the marker that lets a later run trust the
  file), the locale list, source first, and `tables`, the sorted names of the table files
  written beside it. The code is the trailing
  `(code)` of the `language.json` entry and the name is the rest.
- `<Table>.csv` for every table with an `output`; the table name is the Unity
  output stem without `Localize` (`final/UILocalize.csv` becomes `UI.csv`).
  The header is `Key,<code>,...`. An empty cell is a missing translation and
  `\e` is an intentionally empty string: Lokate has no explicit marker, so a
  cell is `\e` when its source text is empty and empty when only the
  translation is. A whitespace-only cell is kept as it is.
- `dynamic.json`: the version 1 dynamic schema with `sourceLanguage` as the
  language code (`en`), `output` pointing at the GabKit table file and `value`
  in GabKit rich text.
- `<Table>.links.json`: the `.link.json` manifest of each link source table.
- `styles.json`: `style.json` as `{ "version": 1, "styles": { name: { color,
  bold, italic, size } } }`; `color` is `#RRGGBB` or `#RRGGBBAA` and `size` is
  `N%` or `Nem`.

The GabKit directory is Lokate's: it must be dedicated to this output. Generate rejects
(`gabkit_output_invalid`) `resource`, anything under `.lokate/`, `character-set/` or `resource/`,
any directory that holds a table source, a resource table, a Unity output, a link or
dynamic file or a JSON source from `ref.json`, and any output whose path has a symbolic link in it;
`final/gabkit` is fine, `final` is not. Before each write it also checks that the real path of
the file is not a workspace-owned file (a symlinked `gabkit/UI.csv` pointing at a Unity output is
skipped with a `gabkit_output_invalid` warning).
Generate deletes only what an earlier run wrote, found through the previous `languages.json`, and
only when that file has `"generator": "lokate"`: `<T>.csv` and `<T>.links.json` for a table `T` it
lists that this run no longer produces, and `<T>.links.json` for a listed table that stays but has
no link manifest this run. It also removes `dynamic.json` only then; otherwise it keeps it and warns
`gabkit_stale_kept`. It never removes an unlisted file or a symlink and never scans the directory, so
a renamed table leaves no stale file and a hand-made file beside the output is safe. A name that
differs from a new table only in case is left alone. `generate --check` reports such a listed
stale file as drift (`stale_files`, present only when not empty) without deleting it.

Cells use GabKit's strict rich-text grammar: `<b> <i> <style=name> <color=...>
<size=N%|Nem> <icon=name/> <link=id> <fx=name> <nobr>`, `{0}` to `{9}`
arguments, and `\<`, `\{`, `\\` escapes. Lokate styles stay as
`<style=name>` rather than expanding to colors, `<sprite name=X>` becomes
`<icon=X/>`, `<br>` becomes a newline, TMP's `<#RRGGBB>` becomes
`<color=#RRGGBB>` (closed by `</color>`), and `<uppercase>` and `<lowercase>`
are applied to the text (`tr` and `az` columns use the dotted and dotless `i`).
In the source text a `\<`, `\{` or `\\` is already the GabKit escape and
passes through; any other backslash is doubled, and a literal `<` or `{` in
prose is escaped. References resolve as for Unity, and `[[directive]]` text
passes through.

`lokate validate` adds one error per bad cell in this mode, with the table,
key and language (a format row has one text for every language, so an issue it
has everywhere is reported once, without a language). Every `gabkit_*` code:

| Code | Level | Meaning |
| --- | --- | --- |
| `gabkit_unsupported_tag` | error | a tag GabKit rich text does not have |
| `gabkit_unbalanced_tag` | error | an unclosed, unopened or badly nested tag |
| `gabkit_unknown_style` | error | `<style=x>` with no `x` in `style.json` |
| `gabkit_argument_index` | error | an argument above `{9}` |
| `gabkit_unescaped_character` | error | a `{name}` placeholder or a `<` that starts an unclosed tag; write `\{` or `\<` in the source |
| `gabkit_invalid_tag` | error | a tag with a bad or missing value: color, size, name, sprite |
| `gabkit_invalid_output` | error | the converted cell fails the GabKit parser check (a Lokate defect) |
| `gabkit_output_invalid` | error | `gabkit.output` is empty, absolute, leaves the workspace or is not a directory dedicated to GabKit output |
| `gabkit_duplicate_language` | error | two languages give the same code |
| `gabkit_invalid_table_name` | error | an output stem is not a GabKit table name |
| `gabkit_table_name_collision` | error | two tables give the same GabKit table name |
| `gabkit_dynamic_table_without_output` | error | a dynamic table has no localization output |
| `gabkit_dynamic_parameter_type` | error | a dynamic parameter has no int, float, bool or string type |
| `gabkit_invalid_style_name` | error | a style name GabKit cannot use |
| `gabkit_serialize`, `gabkit_dynamic_serialize` | error | a GabKit JSON file could not be serialised |
| `gabkit_style_custom_markup` | warning | a style `start`/`end` that `styles.json` cannot carry |
| `gabkit_style_invalid_color` | warning | a style color that is not `#RRGGBB(AA)` |
| `gabkit_style_unsupported_property` | warning | a style property other than bold or italic |
| `gabkit_style_invalid_size` | warning | a style size that is not `N%` or `Nem` |

Generate also reports the warnings `gabkit_dynamic_skipped` (dynamic errors
blocked `dynamic.json`), `gabkit_stale_removed` (a stale table file was
removed) and `gabkit_stale_kept` (a `dynamic.json` that no Lokate `languages.json` describes
was kept). `generate --check` reports drift in the GabKit files too, and listed stale table files. A `gabkit` value in `loc.json` that is not an object with a
string `output` fails to load with a message that names it.
`example/gabkit-demo` covers styles, sprites, dynamic entries, links, missing
translations and escapes, and its `gabkit/` folder is the golden output.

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

ChatGPT authentication is stored outside the workspace in Lokate's local app
data. It does not reuse or modify the user's normal Codex CLI profile.

On Windows, Lokate prefers the native executable from an npm-installed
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
cargo run -p lokate-cli -- --workspace example/6p08 validate
cargo run -p lokate-cli -- --workspace example/6p08 generate --check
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
  preview, generation, package export/import, and CSV writes.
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
