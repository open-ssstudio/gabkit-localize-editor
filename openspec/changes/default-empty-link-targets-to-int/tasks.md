## 1. Specification

- [x] 1.1 Record the empty-target integer default, compatibility impact, and
  unchanged JSON behavior.

## 2. Core Generation

- [x] 2.1 Add a focused failing regression for integer empty-target storage,
  accessors, and empty returns.
- [x] 2.2 Make empty target collections use the integer C# API while preserving
  non-empty inference behavior.

## 3. Documentation

- [x] 3.1 Update generated-link documentation to describe the empty integer
  default and string fallback conditions.

## 4. Verification

- [x] 4.1 Run focused and full `lokate-core` tests.
- [x] 4.2 Run `cargo check -p lokate-desktop`, strict OpenSpec validation, and
  `git diff --check`.
- [x] 4.3 Record a handoff with branch, files, verification, risks, and preserved
  user changes.
