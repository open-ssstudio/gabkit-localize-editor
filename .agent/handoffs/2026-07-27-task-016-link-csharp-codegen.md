# Task 016 Handoff: Aggregate C# Link Code Generation

## Branch / Worktree

- Branch: current workspace
- Worktree: `D:\Hexpion\lokate`

## What Changed

- Added `lokate-core::link_csharp`.
- Generate now aggregates every valid normalized link manifest into
  `final/LokateLinks.g.cs`.
- Generated C# contains:
  - a project-derived `LinkType` enum;
  - private `LinkEntry` values with generated `Range` fields;
  - separate private static readonly target-ID arrays for every project type;
  - direct methods such as
    `ReadOnlySpan<string> GetKeywordTargets(LinkType sourceType, int sourceId)`.
- Lookup uses generated enum and integer switches without runtime JSON parsing,
  dictionaries, LINQ, or public source-entry lookup. Target access uses
  zero-copy `AsSpan()[Range]` slices.
- Sources whose IDs fit signed C# `int` are generated; unconvertible sources
  and their targets are skipped with non-blocking warnings. Type-specific
  target methods preserve project-defined IDs such as `106` or `vaccum_name`.
- Duplicate source/type pairs merge and deduplicate targets.
- Added skip warnings for invalid source IDs plus blocking diagnostics for
  enum-member collisions and the fixed C# output-path collision.
- The C# artifact uses existing atomic writes and snapshots. Generate Despite
  Errors preserves an existing valid artifact when C# generation is invalid.
- Generated-file kind `link_csharp` and a separate desktop output count were
  added.
- The sample item pattern now groups variant rows such as `1001-1` under
  integer source ID `1001`.
- README, system design, and OpenSpec artifacts document the generated API.

## Verification

- `cargo test -p lokate-core` - passed, 61 tests.
- `cargo check -p lokate-desktop` - passed.
- `openspec.cmd validate generate-keyword-link-manifests --strict` - passed.
- Targeted Rust formatting checks - passed.
- `git diff --check` - passed with line-ending conversion warnings.
- `npm.cmd run tauri -- build` - passed.
- Release executable:
  `D:\Hexpion\lokate\target\release\lokate-desktop.exe`.

## Existing Changes Preserved

- The prior normalized JSON link-manifest work remains in the same uncommitted
  workspace.
- Unrelated existing modifications, including
  `crates/lokate-core/src/changes.rs` and
  `crates/lokate-desktop/src-tauri/Cargo.toml`, were not edited for this task.
