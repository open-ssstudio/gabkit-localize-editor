## 1. Shared Sprite Catalog

- [x] 1.1 Add failing regressions for Unity atlas parsing, PNG dimensions, mixed-source precedence, malformed metadata, and single-sprite exclusion.
- [x] 1.2 Implement the shared `lokate-core` sprite catalog for `.tpsheet` and sliced `.png.meta` inputs.
- [x] 1.3 Add a validation regression proving Unity-only sprite names are recognized while unknown names still fail.

## 2. Desktop Integration

- [x] 2.1 Replace the desktop-only `.tpsheet` parser with the shared core catalog while preserving the Tauri payload.
- [x] 2.2 Add `.png.meta` files to sprite cache dependencies and cover invalidation inputs with a focused test.

## 3. Documentation And Verification

- [x] 3.1 Document `.png.meta` support and coexistence behavior in the usage and system guides.
- [x] 3.2 Run `cargo test -p lokate-core`, `cargo test -p lokate-desktop`, and `cargo check -p lokate-desktop` (desktop tests compile but the host loader exits with `STATUS_ENTRYPOINT_NOT_FOUND` before test execution).
- [x] 3.3 Run `openspec validate support-unity-sprite-meta --strict` and `git diff --check`.
- [x] 3.4 Record a handoff with the branch, changes, verification, risks, and intentionally preserved work.
