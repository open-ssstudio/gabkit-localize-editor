## Context

Generate resolves references and expands `style.json` into TMP tags, then writes
`final/<Name>Localize.csv`. GabKit's rich-text parser (`ui/src/text/rich.zig`) is strict:
tags `b i style color size icon link fx nobr`, `{0}` to `{9}`, escapes `\<` `\{` `\\`,
proper nesting, explicit closes. The contract is `gabkit/artifacts/handoff/loc-contract.md`.

## Goals / Non-Goals

**Goals:** emit the five GabKit files; leave Unity outputs untouched; catch every cell
GabKit would reject before the baker does.

**Non-Goals:** missing-translation fallbacks, plural variants, a desktop toggle.

## Decisions

### Render mode in the resolver

`resolve_value_internal` takes a `RenderMode`. Unity is the existing behaviour. GabKit
emits `<style=name>` and `</style>` for style tokens and for stylize wrapping, so style
definitions stay in `styles.json`. Public resolve functions keep their signatures and use
Unity mode. Rejected: converting expanded TMP back to style names, which loses the name.

### A converter over resolved text, not a second resolver

`gabkit_text::tmp_to_gkrt` is a single pass over the resolved string with a frame stack.
It maps sprite, br, uppercase and lowercase, validates every tag the way the Zig parser
does, and returns issues. A case frame maps all of its text as one string when it closes, with markup replaced by a
case-ignorable sentinel, so context rules such as final sigma see across tags while tag
names, icon names and argument digits are never mapped. Text an inner case frame already
mapped is protected from the outer one. `tr` and `az` columns use the dotted and dotless `i`;
the converter takes the column's language code.
A rejected open tag still opens a frame, so its close does not cascade into a second
error. A small `check_gkrt` mirrors the Zig parser and runs on clean output as a guard.

### Escaping rules

A source `\<`, `\{` or `\\` is already the GKRT escape of that character and passes
through, so a translator has a way to write a literal `<` that looks like a tag. Any other
`\` is a literal backslash and is doubled. `<` not followed by a letter, `#`, or `/` and a
letter is prose and is escaped. `<#RRGGBB>` (also `#RGB`, `#RGBA`, `#RRGGBBAA`) is TMP's
colour shorthand: it opens a `color` frame closed by `</color>`, and a bad value is an
invalid tag, never prose. A `<` that starts a tag-looking token with no `>` is an error. `{d}`
is an argument. `{...}` with a name-like body (`{amount}`) and any index above 9 are errors
rather than silent escapes, because they are almost always an unresolved placeholder.
Other `{` are escaped.

### Missing versus empty

Lokate has no "empty on purpose": an empty or blank target is `missing_translation`, and
an empty source is accepted silently. A cell is therefore `\e` when its source text is
empty and empty (missing) when only the translation is. No source syntax is added, so a
translator cannot blank a non-empty source on purpose; that needs a marker later.

### A dedicated directory and list-driven cleanup

The GabKit directory belongs to Lokate. `gabkit.output` is rejected when it is `resource`, under
`.lokate/`, `character-set/` or `resource/`, has a symbolic link on its path, or is the parent directory of any workspace-owned file
(table sources and outputs, resource tables, keyword sources, derived link manifests, `ref.json`
JSON sources, the dynamic and link artifacts), so a GabKit file cannot land on one. As defence in depth, before each write the file's canonical
path is compared with the canonical paths of the owned files (a symlinked file would otherwise lead
there), and such a write is dropped with a `gabkit_output_invalid` warning. Cleanup is driven
by what Lokate wrote: before writing, the existing `languages.json` is read, and trusted only if it
has `version` and `"generator": "lokate"` (a hand-written file is not); `<T>.csv` and `<T>.links.json` are removed for a listed `T` that the new
run does not produce, by exact name; `<T>.links.json` goes too for a listed `T` that stays but has
no manifest this run (no link source, or skipped for errors). A listed name that equals a new table
under `eq_ignore_ascii_case` is never removed, on any filesystem. `dynamic.json` is removed only
when the previous file is marked; otherwise it is kept with a `gabkit_stale_kept` warning. Symlinks are never followed and the directory is never
scanned, so an unlisted file survives. `languages.json` is read from the workspace even for
`generate --check`, which reports the stale files in `stale_files` instead of removing them.
Rejected: sweeping every `*.csv`, which deleted user files when the directory held sources.

### Files and drift

`build_gabkit_output` builds every file and the diagnostics in memory. Validate uses the
diagnostics, Generate writes the files (skipping unchanged ones, so mtimes hold), and
`generate_workspace_to` puts them under the temp root, so `generate --check` compares
them with no CLI change. `dynamic.json` follows Unity's skip-on-errors rule and a stale
one is removed. Link manifests reuse the existing report; the file name uses the GabKit
table name. `dynamic.json` is the GabKit builder's own copy of the schema, so its
`sourceLanguage` is the language code (`en`), as in `languages.json`; the Unity schema is
unchanged. Table names are the output stem minus `Localize`; duplicates are errors.

## Risks / Trade-offs

- Legacy workspaces report many errors when enabled (`<size=30>`, `{name}` in format
  rows, broken references). That is the point of the mode; it is off by default.
- Format tables hold one text for every language, so GabKit gets the same prose in each
  locale column, as the Unity CSV does, and their issues are reported once, without a language.
- Style `start`/`end` markup cannot be carried to `styles.json`; it is a warning and
  GabKit uses the color, style and size fields only.
