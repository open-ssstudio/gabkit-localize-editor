## Why

Lokate generates Unity TextMeshPro text. The Zig engine GabKit (`gabkit.loc`) needs
the same localized strings as strict GabKit rich text (GKRT), plus typed dynamic
entries, link manifests and a style table, so its baker can validate and compile
them. Both outputs come from one workspace, and the Unity side must not change.

## What Changes

- `loc.json` gains an optional `gabkit` object (`{ "output": "gabkit" }`). It turns
  on GabKit output mode for that workspace; the default is off.
- Generate writes `languages.json`, `<Table>.csv`, `dynamic.json`,
  `<Table>.links.json` and `styles.json` into the output directory, in addition to
  the Unity files. `generate --check` reports drift for them.
- Cells are converted to GKRT: styles stay `<style=name>`, `<sprite name=X>` becomes
  `<icon=X/>`, `<br>` becomes a newline, TMP `<#RRGGBB>` becomes `<color=#RRGGBB>`,
  `<uppercase>` and `<lowercase>` are applied (Unicode-aware, with the Turkish and Azeri `i`),
  literal `<` and `{` and stray `\` are escaped, and a source `\<`, `\{` or `\\` passes
  through as the GKRT escape.
- The GabKit directory is dedicated to Lokate: a directory holding sources, Unity outputs,
  resource tables or Lokate state is rejected (`gabkit_output_invalid`). `languages.json` lists the
  tables written, and Generate removes only the files of tables that the previous list had and the
  new one lacks; `generate --check` reports them as stale.
- Validate, in this mode only, reports per cell: unsupported tags, unbalanced tags,
  unknown styles, argument indices above 9, and unescaped characters, plus bad tag
  values and style definitions GabKit cannot carry.

Non-goals: changing any Unity output, plural or gender variants, a missing-translation
fallback policy (the GabKit baker owns it), a desktop UI toggle, and editing GabKit.

## Capabilities

### New Capabilities

- `gabkit-output`: opt-in GabKit output mode: configuration, generated files, text
  conversion, validation and drift checking.

### Modified Capabilities

None.

## Impact

- New `gabkit` and `gabkit_text` modules in `lokate-core`; `Workspace` and
  `LocDocument` gain an optional `gabkit` field.
- The value resolver gains an internal render mode so styles can stay as names; the
  Unity mode is the existing code path and a test proves its outputs are unchanged.
- Existing workspaces need no migration. Enabling the mode on a legacy workspace can
  surface many validation errors (for example `<size=30>`, `{name}` in format rows).
- New sample workspace `example/gabkit-demo` with golden GabKit output.
