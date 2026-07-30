# Task 015 Handoff: Normalized Link Manifests

## Branch / Worktree

- Branch: current workspace
- Worktree: `D:\Hexpion\lokate`

## What Changed

- Added optional `linkable` and `linkSource` metadata to `loc.json`.
- Added backward-compatible inference from existing non-translator `keyword`
  source markers and `stylize: true` target aliases, so legacy projects emit
  manifests without first adopting the new metadata.
- Added `lokate-core::link_manifest` for:
  - project-defined element types;
  - regex-based source ID extraction;
  - direct reference discovery inside format rows and format-expression
    arguments;
  - target `Key`/`Id` selection;
  - deduplication and exact self-link removal;
  - normalized, deterministic versioned JSON serialization;
  - configuration, target, and output-collision diagnostics.
- Generate now derives `.json` paths from localization outputs while preserving
  their base names, snapshots existing companions, writes atomically, and
  classifies generated files as
  `localization` or `link_manifest`.
- Generate Despite Errors skips affected link manifests instead of overwriting
  them with incomplete data.
- Desktop Generate feedback reports localization and link-manifest counts
  separately.
- Configured five `example/6p08` format outputs for link generation.
- Updated README, system design, and the OpenSpec proposal/design/spec/tasks to
  use normalized `.json`.

## Output Contract

`final/ItemLocalize.csv` produces `final/ItemLocalize.json`:

```json
{
  "version": 1,
  "entries": [
    {
      "source": { "type": "item", "id": "1001" },
      "targets": [
        { "type": "item", "id": "1002" },
        { "type": "buff", "id": "201" }
      ]
    }
  ]
}
```

Existing hand-maintained `keyword/*.csv` paths may be read to infer legacy
source IDs, but are never overwritten.

## Files / Areas Touched

- `crates/lokate-core/src/link_manifest.rs`
- `crates/lokate-core/src/workspace.rs`
- `crates/lokate-core/src/validation.rs`
- `crates/lokate-core/src/generation.rs`
- `crates/lokate-core/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`
- `example/6p08/loc.json`
- `README.md`
- `system_design.md`
- `openspec/changes/generate-keyword-link-manifests/`

## Verification

- `cargo test -p lokate-core` - passed, 55 tests.
- `cargo check -p lokate-desktop` - passed.
- `npm.cmd run tauri -- build` from `crates/lokate-desktop` - passed; executable
  built at `D:\Hexpion\lokate\target\release\lokate-desktop.exe`.
- `openspec.cmd validate generate-keyword-link-manifests --strict` - passed.
- `git diff --check` - passed with line-ending conversion warnings.

Tests cover the normalized model, nested format arguments, duplicate and
self-links, invalid patterns, unresolved/empty targets, collisions, stable
bytes, snapshots, generated-file kinds, the real sample configuration, and
legacy metadata inference and keyword CSV preservation.

## Known Risks / Follow-Up

- Explicit `linkSource.idPattern` remains recommended for projects whose source
  IDs cannot be inferred from legacy keyword CSVs or the numeric fallback.
- Link discovery is intentionally direct-only. It does not inherit targets from
  separately referenced shared templates.
- The repository-wide `cargo fmt --all -- --check` still reports pre-existing
  formatting differences in `crates/lokate-core/src/changes.rs`; the new
  `link_manifest.rs` passes `rustfmt --check`.
- The pre-existing working-tree modification to
  `crates/lokate-desktop/src-tauri/Cargo.toml` was not changed.
