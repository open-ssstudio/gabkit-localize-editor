## Why

The editor was built for a Unity pipeline (TextMeshPro text, `final/` CSVs, a Roslyn
additional file, C# link data, character sets) and later gained an opt-in GabKit mode.
The product now serves GabKit only, so the Unity output is dead weight, and the one
thing the Unity pipeline did that GabKit cannot copy, baking JSON game data into the
text, must instead become what GabKit expects: runtime arguments with number formats.

## What Changes

- **Rename the product** to "GabKit Localize Editor" (README, guides, window title,
  about text, CLI help). The crates, the `lokate` binary and the `.lokate/` folder keep
  their names.
- **Remove all Unity output and its code**: TMP rendering, `final/` tables, the
  `.additionalfile`, `LokateLinks.g.cs`, `.link.json` companions, `character-set/`, the
  `dynamicAnalyzer` setting, and their tests and examples.
- **GabKit output is the only output** and no longer opt-in. `gabkit.output` stays and
  defaults to `gabkit`. Every safety rule stays: dedicated directory, no symlinks,
  owned-path guards, list-driven stale cleanup with the `generator` marker, snapshots.
- **Tables are exported by name**: a table gets `export` (a GabKit table name) in
  `loc.json`; a legacy `output` still names it through its file stem minus `Localize`.
- **JSON references become runtime arguments**: `[json.file.path(:FMT)]` exports as
  `{k(:SPEC)}` numbered after the row's own placeholders, the row becomes dynamic, and
  `dynamic.json` records `"source"` and a `dataType` from the JSON value.
- **Number format specifiers** `F<d> P P<d> N N<d> D<w> O<k>` are valid in author
  placeholders and exported cells (GabKit contract v2). A translation must keep the
  source's specifier per argument. `languages.json` locales carry `number` symbols.
- Existing workspaces still load; Unity-only fields are ignored with a
  `deprecated_setting` warning.

Non-goals: renaming crates or the binary, a number-format preview for author
placeholders, plural or gender variants, changing sprite `.meta` reading (it is input,
not output), editing GabKit.

## Capabilities

### New Capabilities

- `gabkit-only-output`: GabKit is the sole, always-on output; table export names; the
  deprecation of Unity settings.
- `gabkit-runtime-arguments`: JSON references and number format specifiers as GabKit
  runtime arguments, and the per-language number symbols.

### Modified Capabilities

None (`gabkit-output` is an unarchived change; this change supersedes its opt-in rule).

## Impact

- `lokate-core`: `link_csharp.rs` deleted; `generation.rs`, `dynamic_schema.rs`,
  `link_manifest.rs` and `gabkit.rs` lose the Unity paths; new `number_format.rs`.
  `Workspace.dynamic_analyzer` is gone and `gabkit` is no longer optional.
- API: `StringTable.output`, `TableSummary.output` and `CreateTableRequest.output`
  become `export` (the desktop sends and shows `export`).
- Workspaces: the Unity outputs in them are no longer written or owned beyond their
  protection; `example/6p05`, `example/6p08` and `example/gabkit-demo` lose `final/`,
  `character-set/` and Unity `.meta` files. Text written for TMP can now fail GabKit
  validation (see 6p08).
- Generated output changes shape for existing GabKit users: JSON-fed rows are now
  dynamic and numbered, where before the value was baked into the text.
