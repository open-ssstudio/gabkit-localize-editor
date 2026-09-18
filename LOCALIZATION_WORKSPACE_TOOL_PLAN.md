# Lokate Localization Workspace Tool Plan

## Current Implementation Snapshot

This repository now contains a working Rust/Tauri implementation of the first
local-workspace version of Lokate.

Implemented pieces:

- Cargo workspace with `lokate-core`, `lokate-ai`, `lokate-db`, `lokate-app`,
  `lokate-cli`, and `lokate-desktop`. The app and CLI share orchestration through
  `lokate-app`.
- Compatibility loader for `language.json`, `loc.json`, `ref.json`,
  `style.json`, configured CSV tables, `resource/*.csv`, and JSON references.
- Inline syntax parser for placeholders, CSV references, JSON references,
  format expressions, and style tags.
- Validation for malformed syntax, missing translations, missing/extra
  placeholders, broken references, unused keys, and cycles.
- Reference reports for the whole workspace and for a single `table#key`,
  including incoming, outgoing, and transitive reference edges.
- Preview support that resolves references/styles/JSON values and reports
  row-level syntax diagnostics.
- Final CSV generation for translator tables with configured outputs.
- Translator package export/import with `translate.csv`, `manifest.json`,
  source hashes, target hashes, stale-source detection, and conflict detection.
- SQLite metadata for row workflow state and package history.
- Tauri/Svelte desktop app with workspace open, table and row browsing,
  translation editing, format editing, validation/issues view, reference
  dashboard, row reference inspector, package export/import, merge-all import,
  workflow status/comment/context editing, and generate controls.

Recent Windows build adjustments:

- `crates/lokate-desktop/src-tauri/Cargo.toml` uses `crate-type = ["rlib"]`.
  This avoids MinGW `export ordinal too large` linker failures from building an
  unnecessary `cdylib`.
- `crates/lokate-desktop/src-tauri/icons/icon.ico` is present for Tauri Windows
  resource generation.

Known gaps and rough edges:

- Import currently stops on stale sources or target conflicts rather than
  offering an interactive conflict resolver.
- Package CSV uses `TargetLanguage` as the editable target column name.
- SQLite stores workflow metadata only; canonical translation text remains in
  CSV files.
- The desktop chip editor highlights syntax but does not yet provide structured
  token insertion/editing controls.
- Reference unused-key reporting is broad and may need product-specific
  filtering.
- No benchmark suite or golden-output test harness has been added yet.

## Goal

Build a high-performance Rust localization workspace manager for developers and translators.

The tool should help a developer maintain the English source strings, export work for each target language, let one translator per language edit safely, validate all placeholder/reference/style rules, import translator work back into the main workspace, and generate game-ready localization CSV outputs.

The existing `csv-localizer` README describes useful behavior to preserve:

- resource workspaces with `language.json`, `loc.json`, `ref.json`, `style.json`, `resource/*.csv`, `translator/*.csv`, `json/*.json`, and `final/*.csv`
- translator-facing CSV files with `Key,Id,<languages...>` columns
- English as the original/source language
- format expressions like `[:format::arg0::arg1:]`
- references like `{table#key}` and `[json.ref.path]`
- style tags such as `<style>` and `<style.info>`
- validation, preview, export, import, keyword generation, reference analysis, and final CSV generation

## Product Shape

Use one Rust core engine shared by:

1. A CLI for automation, CI, bulk operations, import/export, validation, and fast local workflows.
2. A desktop app for translators and developers.
3. Optional future web/server mode for team collaboration.

Recommended app stack:

- Rust core library: all parsing, validation, diffing, import/export, generation, and indexing.
- CLI binary: built with `clap`.
- Desktop app: Tauri with a Rust backend and a TypeScript frontend, unless you prefer a pure Rust UI such as egui.
- Local metadata database: SQLite for comments, assignments, review state, translator progress, snapshots, and change history.
- Workspace files remain the source of truth for localization data at first, so migration from the current tool is gentle.

## User Roles

### Developer

Developer owns the source workspace and can:

- configure languages
- add/edit/remove English source strings
- define tables, outputs, JSON references, style definitions, and keyword outputs
- validate the full workspace
- inspect broken references, unused keys, duplicate keys, malformed placeholders, and missing translations
- export per-language translator packages
- import translator packages
- review translator changes before accepting them
- generate final localization CSVs
- run the tool in CI

### Translator

Translator usually owns one target language and can:

- open a translator package or shared workspace
- see English source and their target translation side by side
- edit only their assigned language unless granted more permission
- see placeholder/reference/style validation while typing
- preview resolved output for their language
- mark rows as done, needs context, or blocked
- add comments/questions for the developer
- export completed work back to the developer

## Core Concepts

### Workspace

A localization workspace is a directory containing:

```text
workspace/
  lokate.toml
  language.json
  loc.json
  ref.json
  style.json
  resource/
  translator/
  json/
  final/
  .lokate/
    lokate.db
    cache/
    snapshots/
    imports/
    exports/
```

For compatibility, `language.json`, `loc.json`, `ref.json`, and `style.json` should initially match the current `csv-localizer` format.

`lokate.toml` adds tool-specific settings without breaking existing resource workspaces.

Example:

```toml
[workspace]
source_language = "English(en)"
key_case = "preserve"
fallback_language = "English(en)"

[validation]
strict_placeholders = true
strict_references = true
allow_missing_translation = false

[export]
format = "csv"
include_context = true
include_status = true
```

### Localization Entry

Internal normalized model:

```text
Entry {
  table_key
  row_key
  id
  source_text
  translations_by_language
  metadata
  references
  placeholders
  status_by_language
  comments
  source_hash
}
```

The Rust engine should load CSV/JSON/config files into this normalized model, operate on it, and write back only the files required by the command.

### Translator Package

Per-language export package should be friendly to non-technical translators.

Possible v1 format:

```text
ui_translator.vi-VN/
  translate.csv
  manifest.json
```

`translate.csv` columns:

```csv
Table,Key,Id,English(en),Vietnamese (Vietnam)(vi-VN),Status,Comment,Context
```

`manifest.json` stores hashes and workspace metadata so imports can detect stale files, changed English source, deleted keys, duplicate imports, and wrong-language imports.

## Main Workflows

### Developer: Initialize Workspace

Command:

```sh
lokate init /path/to/resources
```

Behavior:

- detect existing `csv-localizer` layout
- validate config files
- create `.lokate/lokate.db`
- build indexes and caches
- write `lokate.toml` if missing
- produce an initial health report

### Developer: Validate

Command:

```sh
lokate validate /path/to/resources
```

Validation categories:

- config schema errors
- missing files from `loc.json` or `ref.json`
- missing languages in translator CSVs
- duplicate table keys or row keys
- invalid CSV headers
- invalid placeholder mappings
- mismatched placeholder sets between source and target
- malformed format expressions
- malformed style tags
- unresolved `{table#key}` references
- unresolved `[json.ref.path]` references
- missing required translations
- changed English source after translator export

Output:

- human-readable terminal summary
- optional JSON report for CI
- optional HTML/desktop report for developers

### Developer: Export Translator Work

Command:

```sh
lokate export /path/to/resources --table ui_translator --from "English(en)" --to "Vietnamese (Vietnam)(vi-VN)" --out ./exports/ui.vi-VN
```

Behavior:

- export only rows that belong to the selected table/language
- include English source, current target translation, context, status, and comments
- include source hashes
- preserve placeholder/reference metadata
- optionally export only changed/untranslated rows

### Translator: Edit

Desktop flow:

- open workspace or translator package
- select assigned language
- table list on the left
- row grid in the center
- editor/preview panel on the right
- validation messages under the active text field
- status controls: Todo, In Progress, Done, Needs Context, Blocked
- comment thread per row

Important UI behavior:

- source English is read-only for translators
- placeholders should be visually highlighted
- invalid placeholder deletion should be caught immediately
- references and style tags should have compact previews
- filtering by untranslated/invalid/changed source should be fast

### Developer: Import Translator Work

Command:

```sh
lokate import /path/to/resources ./exports/ui.vi-VN
```

Behavior:

- read manifest
- verify workspace identity and target language
- compare source hashes
- detect conflicts
- show preview diff before writing unless `--yes`
- update only the target language cells
- preserve developer-owned columns and other languages
- backup changed files
- update statuses/comments in `.lokate/lokate.db`

Conflict categories:

- source changed since export
- row deleted since export
- row key changed
- target cell changed in workspace after export
- package language does not match import language
- package generated by old incompatible tool version

### Developer: Generate Final Outputs

Command:

```sh
lokate generate /path/to/resources
```

Behavior:

- load workspace
- resolve references
- convert translator-friendly placeholders back to indexed placeholders
- apply style tags
- write configured final CSVs
- generate keyword files if configured
- write warnings/report

### Developer: Analyze References

Command:

```sh
lokate refs /path/to/resources
```

Output:

- broken references
- unused keys
- reference dependency graph
- rows affected by a missing resource
- optional graph export

### Developer/Translator: Preview Row

Command:

```sh
lokate preview /path/to/resources --table ui_translator --key attack_desc --lang "Vietnamese (Vietnam)(vi-VN)"
```

Desktop behavior:

- live preview after each edit
- show before/after placeholder conversion
- show unresolved references with precise location

## Rust Architecture

Use a Cargo workspace:

```text
lokate/
  Cargo.toml
  crates/
    lokate-core/
    lokate-cli/
    lokate-desktop/
    lokate-db/
    lokate-ffi/          # optional future integration
  app/
    frontend/            # if using Tauri
  tests/
    fixtures/
```

### `lokate-core`

Responsibilities:

- load configs
- parse CSVs
- parse JSON refs
- normalize workspace into internal model
- validate entries
- resolve references
- convert placeholders
- generate final CSVs
- produce structured diagnostics
- expose stable Rust APIs for CLI and desktop

Suggested modules:

```text
config
workspace
csv_io
json_refs
parser
placeholders
references
styles
validation
generation
export
import
diagnostics
```

### `lokate-cli`

Commands:

```text
lokate init
lokate validate
lokate generate
lokate preview
lokate refs
lokate export
lokate import-preview
lokate import
lokate stats
lokate doctor
```

### `lokate-db`

SQLite metadata:

- workspace id
- file hashes
- row status per language
- comments
- translator assignments
- export/import history
- snapshots
- user preferences

Do not store canonical translation text only in SQLite for v1. Keep source files inspectable and version-control friendly.

### `lokate-desktop`

Desktop responsibilities:

- open workspace/package
- role switch
- table/language selector
- grid filtering/sorting
- row editor
- live diagnostics
- preview
- export/import dialogs
- developer reports
- generation button

The UI should call Rust commands through Tauri and never reimplement localization logic in TypeScript.

## Parser Strategy

Avoid ad hoc string replacement. Build small parsers for localization syntax:

- placeholders: `{percent}`, `{0}`, `{table#key}`
- format expressions: `[:format::arg0::arg1:]`
- JSON references: `[json.ref.path]`, `[j.ref.path]`
- style tags: `<style>`, `<style.info>`, `</style>`

Represent parsed text as tokens:

```text
TextToken::Literal
TextToken::Placeholder
TextToken::CsvReference
TextToken::JsonReference
TextToken::FormatExpression
TextToken::StyleOpen
TextToken::StyleClose
TextToken::Missing
```

Benefits:

- precise diagnostics with spans
- fast preview
- safe placeholder comparison
- reliable generation
- easier future support for ICU/plurals

## Performance Plan

Expected high-performance choices:

- use Rust `csv` reader/writer for streaming CSV IO
- use `serde` for JSON/config
- use `rayon` to validate/generate independent tables and rows in parallel
- cache parsed rows by file hash plus row hash
- cache JSON reference indexes
- use `ahash` or equivalent fast hash maps internally
- use `indexmap` where stable output order matters
- avoid repeated string allocations during generation
- use compact diagnostic structs instead of formatting strings early
- keep large file operations streaming where possible
- separate cold load from hot edit path in desktop app

Target v1 performance goals to measure:

- load 100k localization rows in under 2 seconds on a developer laptop
- validate 100k rows in under 3 seconds after warm cache
- live-validate one edited row in under 20 ms
- generate final CSVs for 100k rows in under 5 seconds
- keep desktop filtering/search responsive under 100 ms

Benchmarks should be added early with realistic fixtures.

## Reliability Plan

Before writing any workspace file:

- write a backup or snapshot
- write to a temporary file
- fsync if practical
- atomic rename into place
- record import/generation metadata

For imports:

- default to preview mode
- show exact changed rows
- require confirmation for conflicts
- never update non-target languages from a translator package
- preserve line endings where possible

For generation:

- fail before writing outputs on fatal validation errors
- write partial reports for debugging
- keep warning severity distinct from error severity

## Testing Plan

### Unit Tests

- CSV loading/writing
- config parsing
- placeholder parser
- format expression parser
- JSON reference parser
- style parser
- placeholder conversion
- reference resolution
- diagnostics spans

### Golden Tests

Use fixture workspaces and expected generated CSVs.

Important because the Rust tool should match existing Go behavior before replacing it.

### Import/Export Tests

- export one language
- import target language only
- detect stale source
- detect workspace changes after export
- preserve other languages
- preserve comments/status

### Performance Tests

- generated fixtures with 1k, 10k, 100k, and 1M rows
- cold load
- warm validation
- generation
- desktop search/filter model

### Desktop Smoke Tests

- open workspace
- select role/language/table
- edit cell
- see validation
- save
- export/import
- generate

## Migration From Current Tool

Phase 1 should preserve the current workspace format and behavior.

Compatibility checklist:

- same `language.json`
- same `loc.json`
- same `ref.json`
- same `style.json`
- same translator CSV shape
- same generated CSV shape
- same reference syntax
- same placeholder behavior
- same warnings or better structured replacements

Migration commands:

```sh
lokate doctor /path/to/current/resources
lokate migrate-preview /path/to/current/resources
lokate init /path/to/current/resources
```

The first production milestone should be able to run side-by-side with the Go tool and compare generated outputs.

## Milestones

### Milestone 0: Confirm Product Rules

Deliverables:

- answer clarification questions
- freeze v1 scope
- choose desktop stack
- define canonical workspace format
- define translator package format

### Milestone 1: Rust Core Skeleton

Deliverables:

- Cargo workspace
- `lokate-core`
- `lokate-cli`
- config loading
- CSV loading
- basic diagnostics
- fixture copied from current sample workspace

### Milestone 2: Validation Engine

Deliverables:

- placeholder parser
- reference parser
- style parser
- config validation
- row validation
- `lokate validate`
- JSON diagnostic output

### Milestone 3: Generation Engine

Deliverables:

- reference resolution
- placeholder conversion
- style application
- final CSV writer
- keyword generation
- golden tests against current Go outputs

### Milestone 4: Export/Import

Deliverables:

- per-language export package
- manifest/source hashes
- import preview
- conflict detection
- safe write with backups
- metadata DB

### Milestone 5: Desktop MVP

Deliverables:

- open workspace/package
- developer/translator role
- language/table selector
- row grid
- row editor
- live validation
- preview
- save cell
- export/import/generate buttons

### Milestone 6: Developer Reports

Deliverables:

- reference analysis UI
- missing translation dashboard
- stale export dashboard
- progress by language/table
- CSV/JSON report export

### Milestone 7: Performance Hardening

Deliverables:

- benchmark fixtures
- parallel validation/generation
- incremental cache
- desktop virtualization for large tables
- memory profiling

### Milestone 8: Packaging

Deliverables:

- Windows desktop build
- macOS developer build if desired
- standalone CLI binaries
- installer or zip release
- update/release notes

## Suggested V1 Scope

Keep v1 focused:

- local workspace only
- CSV/JSON compatibility with current tool
- one translator per language
- manual export/import packages
- developer review before import
- final CSV generation
- desktop app plus CLI

Avoid in v1 unless critical:

- real-time multi-user collaboration
- web server deployment
- cloud sync
- machine translation
- glossary enforcement beyond simple warnings
- complex plural/gender/ICU support

These can be designed as future extensions without slowing down the first useful version.

## Open Questions

### Current Workspace

1. Should the Rust tool be a replacement for `csv-localizer`, or a new tool that imports/exports compatible workspaces while the Go tool remains available?
2. Is `/Users/ngophuocminhhai/Documents/workspace/lokate` intended to be the new Rust repo?
3. Do you want to keep the current `language.json`, `loc.json`, `ref.json`, and `style.json` formats exactly?
4. Are the current CSVs always UTF-8?
5. Do your translators use Excel, Google Sheets, LibreOffice, or only the desktop app?
6. Do translator CSV files need to preserve exact formatting, comments, column order, BOM, or line endings?

### Languages And Ownership

7. Is English always the only source language?
8. Can one translator ever own multiple languages?
9. Can multiple translators ever work on the same language/table?
10. Should translators be prevented from editing non-assigned languages at the file level, or only in the app UI?
11. Do you need reviewer roles separate from developer and translator?

### Data Model

12. Are `Key` values globally unique, or only unique inside each table?
13. Is `Id` required, optional, generated, or externally owned by the game?
14. Can `Id` change after a string is created?
15. Should deleted keys remain as tombstones so old translator packages import cleanly?
16. Do rows need context fields such as screenshot, speaker, scene, max length, gender, or notes?
17. Do you need string statuses like New, Needs Translation, Translated, Reviewed, Approved, Locked?

### Placeholder And Syntax Rules

18. Are readable placeholders like `{percent}` always mapped from format-expression arguments?
19. Can translators reorder placeholders for grammar?
20. Should target translations be required to contain exactly the same placeholder names as English?
21. Are `{table#key}` references allowed in translator-edited target text, or only in English/source?
22. Are nested format expressions allowed?
23. Are escaped braces/brackets needed, such as `{{` or `\{`?
24. Should the Rust tool match current Go behavior exactly, even for edge cases, or can it fix behavior with migration warnings?

### JSON And Resource References

25. Are JSON files large enough that we need streaming/lazy indexing?
26. Can JSON reference paths include keys with dots, spaces, or special characters?
27. Are missing references fatal errors or warnings?
28. Do references resolve per language or only from neutral resource values?

### Output

29. What game engine or runtime consumes the final CSVs?
30. Is the generated final CSV schema fixed as `Key,Id,<languages...>`?
31. Do you need multiple output formats later, such as JSON, Unity tables, Unreal data tables, Android XML, iOS strings, or gettext PO?
32. Should generation fail if any target language is incomplete?
33. Should fallback-to-English be allowed in generated output?

### Desktop App

34. Is Windows the only production desktop target?
35. Do you prefer Tauri with a web frontend, or a pure Rust desktop UI?
36. Should translators install the app, or should they receive only CSV files?
37. Does the app need offline-only behavior?
38. Should the app show screenshots or game context images per row?
39. Do you need keyboard-first editing like a spreadsheet?
40. Do you need find/replace across a language?

### Collaboration And Version Control

41. Is the workspace stored in Git?
42. Should the tool create commits, branches, or pull requests?
43. Should import create a review report that can be attached to a PR?
44. Should translator packages be encrypted or signed?
45. Do you need audit history: who changed what and when?

### Performance And Scale

46. Approximately how many tables do you have?
47. Approximately how many rows total?
48. How many languages?
49. What is the largest single CSV file?
50. Is startup speed more important than memory usage?
51. Do you expect million-row workspaces, or is 100k rows already larger than reality?

### Build And Distribution

52. Do you want a single executable CLI?
53. Do you want a Windows `.exe` desktop installer?
54. Should builds run from GitHub Actions or another CI?
55. Should the tool auto-update?
56. Do translators need portable no-install zip builds?

### Future Features

57. Do you want translation memory?
58. Do you want glossary/term consistency checks?
59. Do you want machine translation suggestions?
60. Do you want plural/gender/ICU message support?
61. Do you want pseudo-localization for UI testing?
62. Do you want length checks for mobile/game UI constraints?

## Recommended Next Decision

Start with a compatibility-first Rust rewrite:

1. Keep existing workspace files as source of truth.
2. Build `lokate-core` and `lokate-cli` first.
3. Match current Go outputs using golden tests.
4. Add export/import with manifests and conflict detection.
5. Build the desktop app once the core behavior is stable.

This gives you performance, testability, and a safer translator workflow without forcing a full process change on day one.
