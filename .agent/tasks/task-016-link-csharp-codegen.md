# Task 016: Aggregate C# Link Code Generation

## Owner

Codex

## Branch

current workspace

## Status

Done

## Goal

Generate `final/LokateLinks.g.cs` alongside normalized JSON link manifests.
The generated API stores all sources and targets as compiled static data and
provides allocation-free access through:

```csharp
LokateLinks.GetKeywordTargets(LinkType sourceType, int sourceId)
LokateLinks.GetItemTargets(LinkType sourceType, int sourceId)
```

## Scope

- Aggregate every valid normalized link manifest into one generated C# file.
- Generate project-defined `LinkType` enum members.
- Include source lookup IDs that fit C# `int`; skip unconvertible sources with
  warnings. Targets remain complete strings and may use project-defined
  nonnumeric keys.
- Store target IDs in separate static readonly arrays for each project type.
- Use private `LinkEntry` range slices plus generated enum/int switches; do not
  expose source-entry lookup or generate runtime JSON parsing, dictionaries, or
  LINQ.
- Write and snapshot the artifact through the existing Generate transaction.
- Return a distinct generated-file kind and report its count in the desktop UI.
- Add validation, deterministic serialization tests, documentation, and
  OpenSpec coverage.

## Notes

- The normalized JSON manifests remain generated outputs.
- The C# namespace is `Lokate.Generated`.
- The output path is `final/LokateLinks.g.cs`.
- Existing unrelated working-tree changes must remain untouched.

## Verification

- `cargo test -p lokate-core` - passed, 61 tests.
- `cargo check -p lokate-desktop` - passed.
- `openspec.cmd validate generate-keyword-link-manifests --strict` - passed.
- Targeted Rust formatting checks - passed.
- `git diff --check` - passed with line-ending conversion warnings.
- `npm.cmd run tauri -- build` - passed; release executable rebuilt.
