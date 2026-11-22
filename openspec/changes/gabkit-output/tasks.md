## 1. Specification

- [x] 1.1 Record the opt-in mode, generated files, conversion and validation rules.

## 2. Core

- [x] 2.1 Parse `gabkit` in `loc.json` into `LocDocument` and `Workspace`.
- [x] 2.2 Add the resolver render mode and keep Unity output unchanged.
- [x] 2.3 Add the TMP to GabKit rich-text converter and parser-mirroring checker, with
  unit tests for every tag, escapes, nesting, case and errors.
- [x] 2.4 Build and write `languages.json`, tables, `dynamic.json`, links and
  `styles.json`; hook validation and generation.

## 3. Tests and samples

- [x] 3.1 Prove the Unity outputs of `example/` workspaces are byte-identical with the
  mode on and off.
- [x] 3.2 Add `example/gabkit-demo` with golden GabKit output and a golden test.
- [x] 3.3 Test per-cell validation, generation blocking, output path safety and
  `generate --check` drift.

## 4. Review fixes

- [x] 4.1 Dedicated GabKit directory, `tables` in `languages.json`, list-driven stale removal and `--check` drift.
- [x] 4.2 Source escapes pass through; `<#RRGGBB>` shorthand; `</b >`; sprite name message.
- [x] 4.3 Case mapping across tags, Turkish and Azeri `i`; whitespace-only cells; format-row issues once.
- [x] 4.4 Clear error for a malformed `gabkit` value that leaves the typed `loc.json` parse in charge; `sourceLanguage` as language code; `\{0}` is an error.

- [x] 4.5 Symlinked output rejected plus a per-file canonical guard; stale links files; `generator` marker; case-insensitive skip; `stale_files` only when not empty.

## 5. Documentation

- [x] 5.1 Document the mode and every `gabkit_*` code in the README and usage guide.

## 6. Verification

- [x] 6.1 Run `cargo test` for `lokate-core`, `lokate-ai`, `lokate-db`, `lokate-app`
  and `lokate-cli`.
- [x] 6.2 Run `openspec validate gabkit-output --strict` and `git diff --check`.
- [x] 6.3 Generate GabKit output for the 6p10 workspace and review it.
