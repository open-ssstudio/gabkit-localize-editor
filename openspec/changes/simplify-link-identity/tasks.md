## 1. Core Identity Rules

- [x] 1.1 Simplify link metadata and table-creation request contracts to type-only values.
- [x] 1.2 Replace configured/legacy source patterns with first-number key extraction and always emit target keys.
- [x] 1.3 Update focused workspace, table-creation, manifest, and C# regression tests.

## 2. Desktop And Documentation

- [x] 2.1 Remove ID-source and ID-pattern state, validation, payload fields, and controls from new-table creation.
- [x] 2.2 Update the 6p08 example and keyword-link documentation for type-only configuration and migration behavior.

## 3. Verification

- [x] 3.1 Run `cargo test -p lokate-core`.
- [x] 3.2 Run `cargo check -p lokate-desktop` and `npm.cmd run build` in the desktop crate.
- [x] 3.3 Run `openspec validate simplify-link-identity --strict`, `git diff --check`, and write the implementation handoff.
