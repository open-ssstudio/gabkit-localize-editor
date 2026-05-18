# Lokate

Lokate is a Rust localization workspace manager for developer-owned source
strings and per-language translator workflows. It keeps the existing CSV
Localizer workspace files as the source of truth, while adding validation,
preview, reference analysis, generation, translator package exchange, workflow
metadata, and a Tauri/Svelte desktop app.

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
- Creates snapshots before overwriting generated or edited CSV files.
- Exports one translator table/language as a package with `translate.csv` and
  `manifest.json`.
- Imports translator packages with stale-source and target-conflict checks.
- Stores per-row workflow metadata in SQLite: status, comment, context,
  screenshot path, and update timestamp.
- Provides a desktop editor for opening workspaces, browsing tables and rows,
  editing translations, previewing rendered values, checking references,
  validating issues, exporting/importing packages, merging packages, and
  generating outputs.

## CLI

Run commands from the repository root.

```sh
cargo run -p lokate-cli -- init example/6p08
cargo run -p lokate-cli -- validate example/6p08
cargo run -p lokate-cli -- validate example/6p08 --format json
cargo run -p lokate-cli -- refs example/6p08
cargo run -p lokate-cli -- refs example/6p08 --key ui_translator#attack_desc
cargo run -p lokate-cli -- preview example/6p08 --table ui_translator --key attack_desc --lang "Vietnamese (Vietnam)(vi-VN)"
cargo run -p lokate-cli -- generate example/6p08
cargo run -p lokate-cli -- export example/6p08 --table ui_translator --to "Vietnamese (Vietnam)(vi-VN)" --out exports/ui.vi-VN
cargo run -p lokate-cli -- import-preview example/6p08 exports/ui.vi-VN
cargo run -p lokate-cli -- import example/6p08 exports/ui.vi-VN
cargo run -p lokate-cli -- stats example/6p08
cargo run -p lokate-cli -- doctor example/6p08
```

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

## Crates

- `lokate-core`: workspace loading, parsing, validation, reference analysis,
  preview, generation, package export/import, and CSV writes.
- `lokate-cli`: command-line workflows for automation and CI.
- `lokate-db`: SQLite metadata for row workflow state and package history.
- `lokate-desktop`: Tauri backend plus Svelte frontend.

## Current Limitations

- Workspace files remain the canonical storage format; SQLite stores metadata
  only.
- Import refuses packages with stale source strings or target conflicts; use
  `import-preview` to inspect conflicts first.
- Translator package CSV uses a generic `TargetLanguage` column rather than the
  target language name.
- Reference analysis reports unused keys broadly across loaded tables.
- The desktop chip editor is an editing aid; canonical inline syntax is still
  written to CSV files.
