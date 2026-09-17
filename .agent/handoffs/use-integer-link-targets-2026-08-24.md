# Use Integer Link Targets Handoff

## Branch / Worktree

- Branch: `feature/update-link`
- Worktree: `D:\Hexpion\lokate - Copy`
- OpenSpec change: `use-integer-link-targets`

## What Changed

- `LokateLinks.g.cs` now infers the C# target value type independently for
  every project link type.
- A target type with at least one value emits `int[]` storage and
  `ReadOnlySpan<int>` accessors when every ID parses as signed 32-bit integer.
- Mixed, nonnumeric, out-of-range, and empty target types keep `string[]` and
  `ReadOnlySpan<string>` and preserve original values.
- Numeric values are emitted as canonical integer literals; normalized JSON
  manifests remain unchanged.
- Public link API documentation and the OpenSpec contract describe the inferred
  return type and generated-API migration.

## Files / Areas Touched

- `crates/lokate-core/src/link_csharp.rs`
- `crates/lokate-core/src/link_manifest.rs` (integration expectation only)
- `README.md`
- `task/KEYWORD_LINK_SYSTEM.md`
- `docs/LOKATE_USAGE_GUIDE.md`
- `docs/LOKATE_SYSTEM_GUIDE.md`
- `openspec/changes/use-integer-link-targets/`

## Verification

- `cargo test -p lokate-core link_csharp -- --nocapture` — passed, 7 tests.
- `cargo test -p lokate-core` — passed, 112 tests plus doc tests.
- `cargo fmt --all -- --check` — passed.
- `openspec validate use-integer-link-targets --strict` — passed.
- `git diff --check` — passed (line-ending conversion warnings only).

## Risks / Follow-up

- Regenerating can change numeric-only `Get{Type}Targets` methods from
  `ReadOnlySpan<string>` to `ReadOnlySpan<int>`, so consuming C# call sites may
  need corresponding type updates.
- Adding a nonnumeric or out-of-range ID to a numeric target type intentionally
  changes the complete type back to strings so no target is discarded.
- IDs with numeric spelling such as `001` are canonicalized to the integer
  literal `1` in C# while JSON retains `"001"`.

## Preserved Changes

- The worktree was clean at task start; there were no unrelated user or agent
  changes to avoid or modify.
