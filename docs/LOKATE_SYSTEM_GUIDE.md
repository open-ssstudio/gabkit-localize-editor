# GabKit Localize Editor System Guide

## 1. What GabKit Localize Editor Is

GabKit Localize Editor is a desktop localization workspace manager for game and application
projects that keep localization data in CSV and JSON files. It adds editing,
validation, preview, reference analysis, generation, translator package
exchange, history, releases, AI-assisted drafts, and project-defined link data
without replacing the source files owned by the project.

The desktop application is built with:

- Rust for workspace processing and the desktop backend.
- Tauri 2 for the native desktop shell.
- Svelte 5 and Vite 6 for the user interface.
- SQLite for machine-local workflow metadata.

CSV and JSON workspace files remain the canonical localization source. A
database or generated file must never become the only copy of a translation.

For a task-oriented guide to workspace inputs and application navigation, see
the [GabKit Localize Editor Usage Guide](LOKATE_USAGE_GUIDE.md).

## 2. System Overview

```mermaid
flowchart LR
    W["Workspace CSV and JSON files"] --> C["lokate-core"]
    C --> V["Validation, preview, references, generation"]
    C --> G["Generated CSV, .link.json, and C# files"]
    C --> H["History, releases, glossary, and AI context"]
    D["lokate-db"] --> B["lokate-app orchestration"]
    A["lokate-ai"] --> B
    C --> B
    B --> T["Tauri backend"]
    B --> L["Headless CLI"]
    T <--> U["Svelte desktop UI"]
```

The main components are:

| Component | Responsibility |
| --- | --- |
| `lokate-core` | Workspace loading, parsing, validation, references, preview, generation, history, releases, staleness, caches, link manifests, and C# link generation |
| `lokate-ai` | OpenAI request and response shaping for reviewable localization drafts |
| `lokate-db` | Machine-local SQLite workflow metadata |
| `lokate-app` | Shared workspace sessions, filesystem orchestration, undo history, AI provider flow, and command results |
| `lokate-cli` | One-shot workspace commands, JSON output, and exit codes; no Tauri or Node dependency |
| `lokate-desktop/src-tauri` | Tauri command delegates and desktop-only opener actions |
| `lokate-desktop/src` | Svelte UI, editor views, command palette, settings, notifications, and frontend state |

## 3. Repository Layout

```text
lokate/
├─ crates/
│  ├─ lokate-core/
│  ├─ lokate-ai/
│  ├─ lokate-db/
│  ├─ lokate-app/
│  ├─ lokate-cli/
│  └─ lokate-desktop/
│     ├─ src/                 Svelte frontend
│     └─ src-tauri/           Tauri Rust backend
├─ docs/                      User and developer guides
├─ example/6p08/              Example localization workspace
├─ openspec/                  Feature proposals and specifications
├─ task/                      Design notes and implementation plans
├─ Cargo.toml                 Rust workspace
└─ README.md                  Project summary
```

## 4. Supported Development Environment

The maintained release path is Windows x64 using the Rust GNU ABI and MinGW.
The CI build uses Node.js 22 and the
`stable-x86_64-pc-windows-gnu` Rust toolchain.

### Required software

Install:

1. Git.
2. Node.js 22 with npm.
3. Rust through `rustup`.
4. MSYS2 with the MinGW x64 GCC and `pkg-config` packages.
5. Microsoft Edge WebView2 Runtime.

Tauri uses WebView2 to render the desktop UI on Windows. WebView2 is normally
already available on current Windows installations. See the official
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) if it is
missing.

The headless `lokate-cli` binary needs only the Rust toolchain to build. It
does not compile the Tauri crate or require Node.js, WebView2, or MSYS2 on a
platform with a working Rust compiler.

Rust should be installed through
[rustup](https://rust-lang.github.io/rustup/installation/). GabKit Localize Editor uses the GNU
toolchain because its Windows release pipeline is based on MinGW.

### Configure MSYS2

Open the **MSYS2 MinGW x64** shell and install the required packages:

```sh
pacman -S --needed mingw-w64-x86_64-gcc mingw-w64-x86_64-pkg-config
```

Make sure the following directory is available on `PATH` when running Cargo
from PowerShell:

```text
C:\msys64\mingw64\bin
```

### Configure Rust for this repository

From the repository root:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup override set stable-x86_64-pc-windows-gnu
rustup target add x86_64-pc-windows-gnu --toolchain stable-x86_64-pc-windows-gnu
rustc -vV
```

The `host` line printed by `rustc -vV` should contain:

```text
x86_64-pc-windows-gnu
```

The repository-scoped override avoids changing the Rust toolchain used by
unrelated projects.

## 5. Get the Application Running

### Install dependencies

From the repository root:

```powershell
cd crates/lokate-desktop
npm ci
```

Use `npm.cmd` instead of `npm` if PowerShell blocks the `npm.ps1` wrapper:

```powershell
npm.cmd ci
```

### Run the full desktop application

```powershell
cd crates/lokate-desktop
npm run tauri -- dev
```

Tauri starts the Vite frontend at `http://localhost:1420` and opens the native
desktop window.

### Run only the browser frontend

```powershell
cd crates/lokate-desktop
npm run dev -- --host 127.0.0.1
```

Browser-only mode is useful for UI work, but operations that depend on Tauri
commands require the full desktop application.

### Open the example workspace

In GabKit Localize Editor, choose the workspace folder:

```text
example/6p08
```

The selected folder must contain `language.json`, `loc.json`, `ref.json`, and
`style.json` at its root.

### Run the headless CLI

From the repository root, build the CLI without building the desktop app:

```powershell
cargo build -p lokate-cli
cargo run -p lokate-cli -- --workspace example/6p08 validate
```

Use `--json` for a structured result on standard output. Exit code `0` means
success, `1` means validation errors, generated-output drift, or package
conflicts, and `2` means invalid arguments or an operational error. Human
diagnostics go to standard error when `--json` is set.

| Task | Commands |
| --- | --- |
| Check a workspace | `validate`, `generate`, `generate --check`, `stale` |
| Inspect source data | `path <table>`, `rows <table>`, `get <table> <key>`, `preview <table> <key> <language>` |
| Exchange packages | `package export`, `package preview`, `package import`, `package merge` |
| Edit rows | `row set`, `row create`, `row set-format`, `row create-format`, `row delete`, `row duplicate` |
| Inspect references and metadata | `refs`, `json`, `style`, `workflow`, `history`, `release`, `changes` subcommands |
| Work with AI content | `ai`, `glossary`, `game-context` subcommands |
| Recover or reverse changes | `unlock`, `undo`, `undo --history`, `redo` |

Use `lokate <group> --help` for positional arguments and subcommands. Commands
that save a structured value take `--input-json` with a JSON literal or
`@filename` to read a UTF-8 JSON file. For example, this `edit.json` changes
one translator cell:

```json
{"table":"general","key":"available-class","language":"French(fr)","value":"Classes disponibles"}
```

```powershell
lokate --workspace path/to/localization row set --input-json @edit.json
lokate --workspace path/to/localization --json undo --history
```

To verify committed generated files in a consuming game repository, check out
that repository and run:

```powershell
lokate --workspace path/to/localization generate --check
```

For example, place the released `lokate.exe` at `tools/lokate.exe` in the
game repository and add this GitHub Actions job:

```yaml
jobs:
  localization:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - name: Check generated localization
        shell: pwsh
        run: |
          .\tools\lokate.exe --workspace .\Localization validate
          if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
          .\tools\lokate.exe --workspace .\Localization generate --check
          if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
```

Check mode validates first, generates every configured output in a temporary
directory, and compares the resulting bytes with the workspace files. It
reports missing or differing paths, exits `1` on drift, and leaves the
workspace unchanged. Run `generate` without `--check` to write outputs;
`--ignore-errors` permits generation when validation errors are present.

Each CLI invocation reloads the workspace from disk. Network AI requests use
`OPENAI_API_KEY` and do not use the desktop's ChatGPT browser
sign-in. The file-explorer opener and external CSV edit session are also
desktop-only. `ai suggest` stores a reviewable draft; glossary and game-context
generation return proposals that can be saved with their respective `save`
commands.

Mutations acquire the advisory `.lokate/cache/lock`. A competing writer gets
an error naming the holder; readers continue normally. `lokate --workspace
path/to/localization unlock` clears a lock older than one hour, and `--force`
is required for a fresh or malformed lock. Undo and redo history lives in
`.lokate/cache/undo.json`, survives process exit, and is shared with the
desktop app. Both files are machine-local and covered by existing ignore rules.

## 6. Build GabKit Localize Editor

### Build the frontend only

```powershell
cd crates/lokate-desktop
npm run build
```

The frontend output is written to:

```text
crates/lokate-desktop/dist/
```

### Check the Rust desktop backend

From the repository root:

```powershell
cargo check -p lokate-desktop
```

### Build the CLI

```powershell
cargo build -p lokate-cli --release
```

On Windows, this produces `target/release/lokate.exe`. The crate is also
buildable on machines that cannot build the desktop app.

### Build the release executable

```powershell
cd crates/lokate-desktop
npm run tauri -- build --target x86_64-pc-windows-gnu
```

The executable is produced at:

```text
target/x86_64-pc-windows-gnu/release/lokate-desktop.exe
```

`bundle.active` is currently `false` in `tauri.conf.json`, so this build
produces the application executable rather than an MSI or installer bundle.

The packaged CI artifact also includes `lokate.exe`, `WebView2Loader.dll`, and
the `example` folder.

### Important Windows build constraints

The Tauri Rust library must remain:

```toml
[lib]
name = "lokate_desktop_lib"
crate-type = ["rlib"]
```

Adding `cdylib` can make the MinGW link fail with an
`export ordinal too large` error.

The icon below is required by Windows resource generation:

```text
crates/lokate-desktop/src-tauri/icons/icon.ico
```

Use a GNU **host toolchain**, not only a GNU target added to an MSVC host. The
Tauri build script creates Windows resources using the host toolchain; an MSVC
host can emit `resource.lib`, which the MinGW linker cannot use.

## 7. Verify a Change

Run the narrowest relevant command first:

```powershell
cargo test -p lokate-core
cargo test -p lokate-ai
cargo test -p lokate-db
cargo test -p lokate-app
cargo test -p lokate-cli
cargo check -p lokate-desktop
```

Verify the frontend:

```powershell
cd crates/lokate-desktop
npm run build
```

Before a release or a change shared across the application, also run:

```powershell
cd crates/lokate-desktop
npm run tauri -- build --target x86_64-pc-windows-gnu
```

## 8. Create a Localization Workspace

The fastest starting point is the welcome screen's **Create starter workspace**
action. It creates a new child folder under the selected parent, verifies it
with the canonical workspace loader, and opens it immediately. The generated
Pocket Garden workspace contains:

```text
pocket-garden-localization/
├─ language.json
├─ loc.json
├─ ref.json
├─ style.json
├─ translator/
│  ├─ BasicsTranslator.csv
│  └─ PlantsTranslator.csv
├─ json/
│  └─ GardenConfig.json
└─ gabkit/                    Written by Generate
```

The starter uses English as its source and Vietnamese as its target. It
registers `json/GardenConfig.json` as `garden_config`, defines one top-level
`highlight` style, exports three GabKit tables, and leaves only
`basics#ready_to_grow` untranslated. Existing destination folders are rejected
and never overwritten.

For manual setup or custom languages, a minimal workspace has:

```text
my-workspace/
├─ language.json
├─ loc.json
├─ ref.json
├─ style.json
├─ translator/
│  └─ UITranslator.csv
├─ format/                    Optional
├─ json/                      Optional
├─ resource/                  Optional
├─ sprites/                   Optional
└─ gabkit/                    Generated GabKit files
```

All configured paths are relative to the workspace root. Do not use absolute
paths or paths that leave the workspace.

### `language.json`

This file is an ordered JSON array of CSV language column names:

```json
[
  "English(en)",
  "Vietnamese (Vietnam)(vi-VN)",
  "Japanese(ja)"
]
```

The first entry is the source language. Every translator CSV should use the
same language column names.

### Translator CSV files

A translator table stores source and target language values:

```csv
Key,Id,English(en),Vietnamese (Vietnam)(vi-VN),Japanese(ja)
menu_play,,Play,Chơi,プレイ
menu_exit,,Exit,Thoát,終了
```

`Key` identifies a row. `Id` is optional project data. Language columns follow
the names in `language.json`.

### Format CSV files

A format table defines generated localization rows:

```csv
Key,English(en)
Item1001_name,[item#1001]
Item1001_des,[:[item_format#description]::[keyword#106]:]
```

Format rows can contain literals, placeholders, CSV references, JSON
references, format expressions, and style tags.

### `loc.json`

`loc.json` registers translator and format tables:

```json
[
  {
    "key": "general",
    "path": "translator/UITranslator.csv",
    "istranslator": true
  },
  {
    "key": "UITranslator",
    "path": "translator/UITranslator.csv",
    "export": "UI",
    "istranslator": true
  },
  {
    "key": "ItemLocalize",
    "path": "format/ItemFormat.csv",
    "export": "Item",
    "style": "info"
  }
]
```

Supported fields are:

| Field | Meaning |
| --- | --- |
| `key` | Case-insensitive table alias used by references |
| `path` | Workspace-relative input CSV path |
| `output` | Optional generated localization CSV path |
| `istranslator` | `true` for language-column translator tables |
| `stylize` | Enables legacy stylized-reference behavior |
| `style` | Style group used for generated rich-text output |
| `keyword` | Legacy linked-keyword CSV path |
| `linkable` | Explicit normalized link-target configuration |
| `linkSource` | Explicit normalized link-source configuration |

Multiple aliases may point at the same CSV when their metadata differs by
reference role. GabKit Localize Editor keeps one canonical table and maps the other entries as
aliases.

### `ref.json`

`ref.json` registers JSON data that localization expressions may reference:

```json
[
  {
    "key": "item_const",
    "path": "json/ItemConst.json"
  },
  {
    "key": "spell_const",
    "path": "json/SpellConst.json"
  }
]
```

### `style.json`

Styles are a single dictionary of named rich-text rules:

```json
{
  "info": {
    "color": "#40800c"
  },
  "example": {
    "color": "#9ce357",
    "style": "bold,italic",
    "size": "120"
  }
}
```

Style entries may define `color`, `style`, `size`, `start`, and `end`.

### Optional resources and sprites

- CSV files under `resource/` are loaded as resource tables.
- JSON files are loaded through `ref.json`.
- Sprite sheets can be discovered from project sprite data such as
  TexturePacker `.tpsheet` files or sliced Unity `.png.meta` sidecars and their
  associated images. GabKit Localize Editor recursively scans physical directories beneath
  `sprites/` without following symlinks or junctions, so atlases may be grouped
  into nested folders. Unity metadata wins when both formats describe the same
  named sprite in the same PNG; unique entries from either format are kept.
  Unity single-sprite textures (`spriteMode: 1`) are not cataloged.

## 9. GabKit Localize Editor Syntax v1

Canonical inline syntax remains stored in CSV cells:

| Syntax | Purpose |
| --- | --- |
| `{name}` | Placeholder |
| `{table#key}` | CSV reference |
| `[json.file.path]` | JSON reference |
| `[j.file.path]` | Short JSON reference |
| `:P` | JSON format operation |
| `:D<number>` | JSON format operation |
| `:O<number>` | JSON format operation |
| `[:format::{0}:]` | Format expression |
| `<style>` | Open default style |
| `<style.name>` | Open named style |
| `</style>` | Close style |

The chip editor is an editing aid. Saving writes canonical inline syntax back
to the CSV files.

## 10. Normal Desktop Workflow

An expected project workflow is:

1. Open a workspace folder.
2. Browse translator or format tables.
3. Edit source or target-language cells.
4. Preview the fully resolved value.
5. Run validation and fix blocking diagnostics.
6. Inspect incoming and outgoing references when changing shared keys.
7. Generate the GabKit files.
8. Review stale translations and optional AI drafts.
9. Publish a release snapshot when the localization state is ready.

GabKit Localize Editor creates snapshots before overwriting generated or edited CSV files.
Machine-local workflow state is stored under `.lokate`.

Useful application shortcuts include:

- `Ctrl/Cmd+K`: Open the command palette.
- `Ctrl/Cmd+F`: Focus search in the active view or modal.
- `Escape`: Close the active popup or modal.

## 11. Validation

Validation covers:

- Malformed GabKit Localize Editor syntax.
- Missing translations.
- Placeholder mismatches between source and targets.
- Broken CSV, JSON, style, and sprite references.
- Reference cycles.
- Unused keys.
- Invalid link configuration and unresolved link targets.
- Stale target translations.
- AI draft structure and locked glossary terms.

Every cell is also checked against GabKit's rich-text grammar, and each JSON
reference against the value it will read (see the README, "GabKit Output").
Generation normally stops when blocking errors are present. The explicit
Generate Despite Errors flow skips affected link and dynamic artifacts rather
than overwriting an existing valid file with incomplete data.

## 12. Generated Outputs

Generate writes the GabKit files into the directory named by `gabkit.output`
(default `gabkit`):

```text
workspace/
└─ gabkit/
   ├─ languages.json
   ├─ Item.csv
   ├─ Item.links.json
   ├─ Spell.csv
   ├─ Spell.links.json
   ├─ dynamic.json
   └─ styles.json
```

Output roles are:

| Output | Role |
| --- | --- |
| `languages.json` | Locales (code, name, number symbols), the source language and the table list; carries the `"generator": "lokate"` marker |
| `<Table>.csv` | One GabKit rich-text table: `Key` plus one column per language code |
| `dynamic.json` | Typed runtime arguments of every dynamic row, including JSON data arguments with their `source` |
| `<Table>.links.json` | Normalized source-to-target link manifest for one table |
| `styles.json` | `style.json` in GabKit's style format |

All files are derived data: edit the format and translator inputs, then
regenerate. Generate deletes only files an earlier run listed in its
`languages.json`, never an unlisted file or a symlink, and refuses an output
directory that holds sources, resources, legacy outputs, JSON sources or
snapshots. The `gabkit/` folder of `example/gabkit-demo` is the golden output
that `cargo test` compares against; bake it with GabKit's
`zig build loc-bake -- <gabkit dir> <out dir>`.

Code layout: `crates/lokate-core/src/gabkit.rs` builds and writes the files,
`gabkit_text.rs` converts and checks one cell, `generation.rs` resolves
references (the preview shares it: JSON values are samples there and runtime
arguments in the export), `number_format.rs` has the number specifiers and
per-language symbols, `dynamic_schema.rs` the `dynamic.json` types and
`link_manifest.rs` the manifests.

For the complete keyword/link configuration, normalized schema, validation
rules, and manifest format, see
[Keyword and Link System Design](../task/KEYWORD_LINK_SYSTEM.md).

## 13. Keyword and Link Quick Setup

Mark a translator alias as linkable:

```json
{
  "key": "keyword",
  "path": "translator/KeywordTranslator.csv",
  "istranslator": true,
  "linkable": {
    "type": "keyword"
  }
}
```

Rows inherit link-target status from that table configuration. Use the optional
canonical `IsLink` CSV column only for exceptions:

```csv
Key,Id,English(en),IsLink
106,,Water,false
```

Blank or missing values remain linked. `false` omits the row from normalized
JSON targets while leaving localization generation unchanged. The desktop Strings inspector exposes the same state as single- and
multi-selection checkboxes; mixed selections use an indeterminate dash.

Mark a format table as a source:

```json
{
  "key": "ItemLocalize",
  "path": "format/ItemFormat.csv",
  "export": "Item",
  "linkSource": {
    "type": "item"
  }
}
```

Generate scans direct linkable references and writes `gabkit/Item.links.json`
(the source needs an `export` name). Targets use their referenced row keys. Source
IDs use the first contiguous ASCII number in each format-row key; rows with the
same derived number are merged.

## 14. Translator Packages

GabKit Localize Editor can export one translator table and target language as an exchange
package containing:

```text
translate.csv
manifest.json
```

The import flow checks:

- Whether source text changed after export.
- Whether the local target changed and conflicts with the package.
- Whether the package belongs to the expected workspace/table/language.

Use import preview before applying a package. A stale source or target conflict
is not silently overwritten.

## 15. History, Releases, and Staleness

GabKit Localize Editor records Git-friendly project metadata under:

```text
.lokate/history/
.lokate/releases/
.lokate/ai/
```

History stores source and target edits, row changes, AI draft decisions, and
release events. Staleness compares the current source revision with the source
revision associated with each target cell.

Publishing creates a release snapshot that can be compared with the current
workspace.

## 16. AI-Assisted Localization

AI localization is draft-first:

1. A source edit makes affected target cells stale.
2. The Changes view shows stale or missing target cells.
3. The user requests AI updates.
4. GabKit Localize Editor creates reviewable drafts.
5. Only explicitly accepted drafts are written to canonical CSV files.

Configure AI in:

```text
Settings → AI
```

The API key, base URL, and model are stored locally in:

```text
.lokate/ai/local_settings.json
```

That file is ignored by Git. Game context and glossary data under `.lokate/ai`
can be tracked with the project.

AI requests are batched and intentionally anonymous. They contain localization
content and project language context, but do not send internal table names,
keys, IDs, references, or file paths.

## 17. Canonical, Tracked, Generated, and Local Data

| Category | Examples | Policy |
| --- | --- | --- |
| Canonical project data | `language.json`, `loc.json`, translator/format CSV, referenced JSON, styles | Track in source control |
| Tracked GabKit Localize Editor metadata | `.lokate/history`, `.lokate/releases`, AI context and glossary | Track when useful to the team |
| Generated output | `gabkit/*` | Regenerate from canonical data; track according to project release policy |
| Machine-local state | database, cache, snapshots, imports, exports, credentials | Ignored by Git |

Machine-local paths include:

```text
.lokate/lokate.db
.lokate/cache/
.lokate/snapshots/
.lokate/imports/
.lokate/exports/
.lokate/ai/local_settings.json
.lokate/ai/secrets.json
```

Each workspace should express this split in `.lokate/.gitignore`:

```gitignore
# Ignore machine-local GabKit Localize Editor state.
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

On explicit workspace activation, `lokate-core` evaluates only this nested file
with Git-compatible wildcard and negation semantics. Root, repository-global,
and user-global ignore sources do not satisfy the workspace check. Missing,
incomplete, malformed, or unreadable rules produce non-blocking guidance in the
desktop app; the inspector never writes the file or makes an otherwise valid
workspace fail to load. Internal workspace refreshes do not repeat the notice.
For a missing file, the notice's OK action calls a create-new backend command
that writes the canonical content. It never overwrites an existing file; races,
permission failures, and other I/O errors leave the notice open and surface an
actionable error. Existing incomplete or malformed files remain manual fixes.
The starter-workspace staging flow writes the canonical file before validation
and atomic publication, so a newly created starter passes inspection on its
first open. Existing workspaces remain read-only to this guidance feature.

Cache files are disposable. Missing, stale, corrupt, or old-schema cache files
must rebuild without changing canonical data.

## 18. Performance and Diagnostics

The desktop backend retains a workspace session so read-heavy commands do not
reload all files on every request. Parsed syntax tokens are deduplicated and
cached in memory for validation, references, preview, generation, and AI
context building.

Set this environment variable before starting the app to print backend timing
logs:

```powershell
$env:LOKATE_PERF_LOG = "1"
npm run tauri -- dev
```

Useful timing labels include `workspace.load.cold`, `tokens.hit`,
`tokens.miss`, `references.graph`, `validation.full`, `stale.report`, and
`ai.context`.

## 19. CI and Release Builds

`.github/workflows/release-build.yml` runs on pushes to `main` and manual
dispatch. It:

1. Builds a commit changelog.
2. Installs Node.js 22.
3. Installs MSYS2 MinGW packages.
4. installs the stable Windows GNU Rust host toolchain.
5. Runs the Rust test suites.
6. Builds the Tauri release executable.
7. Packages the executable, `WebView2Loader.dll`, and the example workspace.
8. Uploads the zip as a GitHub Actions artifact.
9. Posts the result to Discord when `DISCORD_WEBHOOK` is configured.

The Discord webhook is optional. Without the repository secret, notification
is skipped while the build still runs.

## 20. Troubleshooting

### `npm` is blocked by PowerShell execution policy

Use the executable wrapper:

```powershell
npm.cmd ci
npm.cmd run tauri -- dev
```

### Cargo cannot find `gcc`, `dlltool`, or MinGW libraries

Confirm MSYS2 MinGW packages are installed and that this directory is on
`PATH`:

```text
C:\msys64\mingw64\bin
```

Then confirm `rustc -vV` reports the GNU host.

### The linker rejects `resource.lib`

The Rust host is probably MSVC while only the compilation target is GNU. Use
the repository-scoped GNU host override described in the setup section.

### `export ordinal too large`

Confirm `crates/lokate-desktop/src-tauri/Cargo.toml` uses only:

```toml
crate-type = ["rlib"]
```

### Windows resource generation cannot find the icon

Confirm this file exists:

```text
crates/lokate-desktop/src-tauri/icons/icon.ico
```

### The app opens but the UI is blank

Check that WebView2 Runtime is installed. For development, also confirm the
Vite server is running at `http://localhost:1420`.

### Generation does not write a link manifest

Check that:

- The table has a nonempty `output`.
- It is configured or inferred as a link source.
- Link-producing format-row keys contain the intended numeric source ID.
- Referenced target aliases are configured as `linkable`.
- Referenced target rows are not explicitly opted out with `IsLink=false`.
- Validation has no blocking link errors.

The expected companion name is `<localization-base>.link.json`.

## 21. Further Design Documents

- [GabKit Localize Editor Usage Guide](LOKATE_USAGE_GUIDE.md)
- [Keyword and Link System Design](../task/KEYWORD_LINK_SYSTEM.md)
- [AI Localization Workflow](../task/AI_LOCALIZATION_WORKFLOW.md)
- [System Architecture Invariants](../system_design.md)
- [OpenSpec Keyword Link Proposal](../openspec/changes/generate-keyword-link-manifests/proposal.md)
