## 1. Core Style Model

- [x] 1.1 Replace the nested workspace style map with a flat style-name map and add validated legacy single-wrapper loading.
- [x] 1.2 Update rich-text generation to resolve styles directly and cover flat and legacy workspace behavior with focused tests.

## 2. Desktop Style Workflow

- [x] 2.1 Flatten the Tauri workspace payload and `save_styles` command contract.
- [x] 2.2 Remove style-theme fields, prompts, labels, and qualified identifiers from the Svelte style editor, previews, references, and command palette.

## 3. Workspace Data and Documentation

- [x] 3.1 Flatten bundled example `style.json` files and document the single-collection format and legacy normalization behavior.

## 4. Verification

- [x] 4.1 Run focused core tests, `cargo check -p lokate-desktop`, and the frontend production build.
- [x] 4.2 Run `openspec validate flatten-style-definitions --strict` and confirm the removed wrapper identifier no longer appears in active code, examples, or documentation.
