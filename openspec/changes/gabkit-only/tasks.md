## 1. Specification

- [x] 1.1 Record the sole-output rule, export names, runtime arguments, number formats and symbols.

## 2. Remove Unity output

- [x] 2.1 Delete `link_csharp.rs`, the TMP render mode, `final/`, `.additionalfile`, `.link.json` and `character-set/` generation, `dynamicAnalyzer`, and their tests.
- [x] 2.2 Make the GabKit output unconditional with a default directory; keep every safety rule.
- [x] 2.3 Add `export`; read a legacy `output` as the name with `deprecated_setting` warnings; update table creation, the CLI, the app and the desktop form.

## 3. Runtime arguments and number formats

- [x] 3.1 Add `number_format.rs` (specs, formatting, symbols) with unit tests.
- [x] 3.2 Accept and check `{n:SPEC}` in the converter and checker; keep specs per index.
- [x] 3.3 Resolve JSON references as samples (preview) or arguments (export); number arguments after own placeholders; fix single-pass placeholder rewriting.
- [x] 3.4 Write `source` and the inferred `dataType` in `dynamic.json`; write `number` on locales.
- [x] 3.5 Validate: spec mismatch, spec type, JSON argument mismatch, type and spec.

- [x] 3.6 Review fixes: multiset argument, icon and link counts; exact `Spec.parse`; `gabkit_dynamic_parameter_gap`; exact-binary preview rounding; spec-aware format templates; `missing_json_path` at export; `gabkit_duplicate_key`; dynamic entries with errors are skipped alone; symbol table limited to certain CLDR values; `"gabkit": null` loads as default.

## 4. Tests and samples

- [x] 4.1 Port the output, safety and CLI tests; remove the Unity ones.
- [x] 4.2 Extend `example/gabkit-demo` (a `:P` JSON reference, `{12.34:F1}`, number symbols) and regenerate its golden output; remove Unity files from the examples.

## 5. Documentation

- [x] 5.1 Rebrand; document the GabKit output, runtime arguments, number formats, symbol table and every `gabkit_*` code.

## 6. Verification

- [x] 6.1 `cargo test` for `lokate-core`, `lokate-ai`, `lokate-db`, `lokate-app`, `lokate-cli`; `cargo fmt --check`.
- [x] 6.2 `npm run build` in `crates/lokate-desktop`.
- [x] 6.3 `openspec validate gabkit-only --strict`.
- [x] 6.4 Generate the 6p10 workspace and bake it with `loc-bake`.
- [x] 6.5 `cargo check -p lokate-desktop` (passes once the GTK and WebKitGTK development packages are installed; the app icon is now RGBA, which Tauri requires).
