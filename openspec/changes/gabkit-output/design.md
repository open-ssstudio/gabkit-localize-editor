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
does, and returns issues. Case frames are applied to the text run in place when closed or
when a tag interrupts, so tag names, icon names and argument digits are never case-mapped.
A rejected open tag still opens a frame, so its close does not cascade into a second
error. A small `check_gkrt` mirrors the Zig parser and runs on clean output as a guard.

### Escaping rules

Literal `\` is always escaped. `<` not followed by a letter, or `/` and a letter, is
prose and is escaped. A `<` that starts a tag-looking token with no `>` is an error. `{d}`
is an argument. `{...}` with a name-like body (`{amount}`) and any index above 9 are errors
rather than silent escapes, because they are almost always an unresolved placeholder.
Other `{` are escaped.

### Missing versus empty

Lokate has no "empty on purpose": an empty or blank target is `missing_translation`, and
an empty source is accepted silently. A cell is therefore `\e` when its source text is
empty and empty (missing) when only the translation is. No source syntax is added, so a
translator cannot blank a non-empty source on purpose; that needs a marker later.

### Files and drift

`build_gabkit_output` builds every file and the diagnostics in memory. Validate uses the
diagnostics, Generate writes the files (skipping unchanged ones, so mtimes hold), and
`generate_workspace_to` puts them under the temp root, so `generate --check` compares
them with no CLI change. `dynamic.json` follows Unity's skip-on-errors rule and a stale
one is removed. Link manifests reuse the existing report; the file name uses the GabKit
table name. Table names are the output stem minus `Localize`; duplicates are errors.

## Risks / Trade-offs

- Legacy workspaces report many errors when enabled (`<size=30>`, `{name}` in format
  rows, broken references). That is the point of the mode; it is off by default.
- Format tables hold one text for every language, so GabKit gets the same prose in each
  locale column, as the Unity CSV does.
- Style `start`/`end` markup cannot be carried to `styles.json`; it is a warning and
  GabKit uses the color, style and size fields only.
