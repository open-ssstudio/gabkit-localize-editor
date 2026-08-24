## 1. Core Generation

- [x] 1.1 Infer each generated target type from all of its emitted IDs and serialize numeric-only types as C# integers.
- [x] 1.2 Keep mixed, out-of-range, and empty target types on the existing string API.

## 2. Tests And Documentation

- [x] 2.1 Add focused generator regressions for numeric, mixed, out-of-range, and empty target types.
- [x] 2.2 Update the generated-link API documentation for inferred integer target spans and migration behavior.

## 3. Verification

- [x] 3.1 Run the focused `link_csharp` tests and `cargo test -p lokate-core`.
- [x] 3.2 Run `openspec validate use-integer-link-targets --strict` and `git diff --check`.
- [x] 3.3 Record a handoff with changed files, verification, risks, and intentionally preserved changes.
