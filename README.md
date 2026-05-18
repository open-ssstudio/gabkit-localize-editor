# Lokate

Lokate is a Rust localization workspace manager for developer-owned source strings and per-language translator workflows.

It keeps existing CSV Localizer workspace files as the source of truth, while adding:

- fast validation and generation
- row preview
- reference graph analysis
- per-language translator package export/import
- SQLite metadata for status, comments, context, snapshots, and history
- a Tauri + Svelte desktop shell

## CLI

```sh
cargo run -p lokate-cli -- validate /path/to/resources
cargo run -p lokate-cli -- refs /path/to/resources
cargo run -p lokate-cli -- preview /path/to/resources --table ui_translator --key attack_desc --lang "Vietnamese (Vietnam)(vi-VN)"
cargo run -p lokate-cli -- generate /path/to/resources
```

## Workspace Compatibility

V1 reads the existing workspace files:

- `language.json`
- `loc.json`
- `ref.json`
- `style.json`
- `resource/*.csv`
- `translator/*.csv`
- `final/*.csv`

Canonical inline syntax is preserved in files. The desktop app is responsible for making placeholders, refs, styles, and format expressions easier to edit through chips/builders.
