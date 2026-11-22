## Context

`gabkit.rs` already converted resolved TMP text to GabKit rich text, so removing
Unity meant removing the Unity writers, not rewriting the converter. Two things
needed real design: how a JSON reference becomes an argument, and where the table's
export name lives now that `output` was a Unity path.

## Decisions

### Table export name

`loc.json` tables get `export`. A legacy `output` stays readable only as a fallback
(file stem minus `Localize`) so a workspace such as 6p10 exports the same table names
it did under the old GabKit mode, and each legacy `output` and `dynamicAnalyzer`
produces a `deprecated_setting` warning. `StringTable.output_path()` became
`export_name()`.

Alternatives: reuse `output` as the export name (rejected: a path-shaped field naming a
table is the confusion we are leaving); require migration before loading (rejected:
existing workspaces must open).

### Resolver modes

The resolver renders JSON references in one of two modes. `Sample` (preview, CSV
reference keys, format expression sources) prints the current value formatted with the
preview language's symbols. `Arguments` (export) registers the reference and prints
`{k}` or `{k:SPEC}`. One resolver, so the preview cannot drift from the export. The
Unity render mode and `style_open`/`style_close` are deleted; styles stay `<style=name>`
everywhere.

### Argument numbering

Arguments are deduplicated by (source, spec) per row, in the order the source language
meets them. A translator row numbers them after its own placeholders. A format row has
no own placeholders, so it starts at 1 + the highest `{d}` its source text already holds
(its `[:format::arg:]` arguments), or 0. Every language of a row must use the source
language's set of references (`gabkit_json_argument_mismatch`): GabKit has one argument
list per key.

### Types

`dataType` follows the JSON value (i64 int, other number float, bool, string); there is
no promotion. Null, object, array and oversized numbers are `gabkit_json_argument_type`.
A number spec on a string or bool, or `D`/`O` on a decimal, is
`gabkit_json_argument_spec`. Author placeholders infer their type from the sample as
before and get `gabkit_argument_spec_type` for the same misuse.

### Placeholder rewriting

`{10.0:F1}` splits at the last `:` when the tail is an uppercase letter and digits.
Rewriting placeholders to `{0}`/`{1:F1}` is a single pass over the tokens: the old
sequential replace corrupted a row whose own placeholders were swapped (`{1}` before
`{0}`), and the same fix applies to format-argument substitution.

When a translation's placeholder differs from the source only by spec,
validation reports one `gabkit_argument_spec_mismatch` instead of a missing and an
extra placeholder.

### Number symbols

`languages.json` locales get `number` from a built-in table (`number_symbols`), looked
up by the full lowercase code, then the primary subtag, using CLDR values only where
certain. Unknown languages omit `number` (GabKit defaults). Not modelled: the minimum
grouping digits of es and pl, pt-PT's space group, de-CH. French uses U+202F (CLDR) and
needs a font that has it.

### Link manifests

Discovery and normalization are unchanged. The manifest path comes from the source
table's export name (`<Export>.links.json`); `link_output_collision` and the Unity path
derivation are gone (a name collision is `gabkit_table_name_collision`).

### Reserved and owned paths

Reserved first segments are `.lokate` and `resource` (`character-set` is no longer ours).
Legacy `output` and `keyword` paths stay owned, so an old `final/UI.csv` is never
overwritten by a misaimed output directory.

### Naming

The product is renamed; crates, binary and `.lokate/` are not. Renaming them changes
paths every existing workspace, script and CI depends on and adds a mechanical diff of
thousands of lines with no user-visible gain.

## Risks

- Text authored for TMP fails GabKit validation (6p08 has 66 errors). That is the
  point of validating, but it is a behaviour change for existing users of this editor.
- `gabkit: null` is now an error instead of "off".
