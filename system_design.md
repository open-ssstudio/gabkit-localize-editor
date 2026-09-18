# Lokate System Design

This document is the source of truth for agents changing Lokate architecture.
Keep it current when refactoring crate boundaries, cache behavior, command
contracts, or syntax rules.

## Product Invariants

- Workspace CSV/JSON files are the canonical localization data.
- Generated `.link.json` manifest files are derived, versioned relationship
  manifests. They are regenerated beside localization outputs and are never
  canonical inputs.
- Generated `final/LokateLinks.g.cs` is a derived aggregate of those manifests.
  It exposes static readonly data through allocation-free span APIs and is
  never a canonical input.
- Normalized link targets always use referenced CSV row keys. Link sources use
  the first contiguous ASCII number in each format-row key, preserving the
  generated C# API's integer source lookup without per-table ID expressions.
- Rows in a linkable translator table are relationship targets by default. An
  optional translator CSV `IsLink` value overrides that inherited state per
  row; explicit `false` removes the row from JSON and C# link targets without
  removing it from localization output.
- Generated `character-set/*.txt` files are derived Unicode glyph sets
  collected from resolved localization outputs. Per-language files contain
  letters and their combining marks; `symbol.txt` contains shared numbers,
  separators, punctuation, and symbols. Rich-text markup, controls, and format
  characters are excluded.
- Generated `final/LokateDynamic.[AnalyzerName].additionalfile` is a derived,
  versioned JSON aggregate of translator CSV rows whose optional `Dynamic`
  column is true. All marked keys across all tables share this one artifact.
  The workspace-wide `loc.json` `dynamicAnalyzer` setting defaults to
  `Game.LocalizationGenerator`; legacy array-form files receive that default
  without migration. Per-table analyzer fields are ignored. Lokate emits one
  dynamic metadata file; it is never a canonical input.
- `.lokate/history`, `.lokate/releases`, and `.lokate/ai` are tracked project
  metadata.
- `.lokate/cache`, `.lokate/snapshots`, `.lokate/imports`, `.lokate/exports`,
  local databases, and local settings are machine-local state and are ignored by
  Git.
- Cache files are disposable. Missing, stale, corrupt, or old-schema cache data
  must rebuild silently and must never block the app.
- Lokate syntax is currently `Lokate Syntax v1`. Do not change syntax without a
  documented migration path and compatibility note.

## Crate Boundaries

- `lokate-core`: pure workspace logic: loading, parsing, generation,
  validation, references, releases, history, cache keys, reusable indexes,
  character sets, normalized link manifests, aggregate C# link, and dynamic
  localization schemas.
- `lokate-ai`: provider-neutral prompt, structured-schema, and response shaping,
  plus the direct OpenAI Responses API transport. It should not own workspace
  mutation, authentication state, or UI policy.
- `lokate-db`: local SQLite workflow metadata only. It is not canonical
  translation storage.
- `lokate-app`: shared workspace sessions, undo history, filesystem
  orchestration, command result types, and AI provider orchestration. API key
  requests call `lokate-ai`; ChatGPT subscription requests use a process-scoped
  Codex App Server client with an isolated `CODEX_HOME`, ephemeral read-only
  threads, network-disabled turns, and dynamically fetched `model/list` results.
- `lokate-desktop/src-tauri`: Tauri command delegates and desktop-only opener
  effects. It preserves the existing frontend command names and wire shapes.
- `lokate-desktop/src`: UI shell, feature views, state stores, command palette,
  notifications, and API wrapper.
- `lokate-cli`: one-shot argument parsing, human or JSON output, and exit-code
  policy. It loads each workspace from disk and does not depend on Tauri.

## Cache Policy

- Persistent cache root: `.lokate/cache/v1/`.
- Cache key inputs:
  - cache schema version
  - cache kind
  - dependency fingerprint
  - command options that affect output
- Fingerprints must hash relative file paths and file contents. Do not trust
  timestamps alone for correctness.
- Cache format is JSON first for debuggability. Binary formats require a
  separate design update.
- Cache writes must be atomic: write a temporary file in the target directory,
  then rename it into place.
- Old cache files are never migrated. Bump the cache schema version when parser,
  model, or index semantics change.
- Cache pruning is for disk usage only. Correctness must come from cache keys.
- Do not persist the entire loaded `Workspace`. Cold session load reads
  canonical files directly; persistent caches are only for derived indexes whose
  rebuild cost is worth the extra fingerprint/read/deserialize work.
- Parsed Lokate syntax tokens are session memory only. Desktop sessions build
  the token cache lazily, deduplicate by raw text hash, and reuse it from
  validation, reference analysis, preview/generation, and AI context commands.
  Do not pre-tokenize the whole workspace on open unless profiling shows that
  prewarming is faster for the active workflow.

## Backend Session Model

The desktop backend should use a Tauri-managed workspace session cache instead
of loading the workspace from disk for every command.

- One `WorkspaceSessionStore` owns sessions keyed by workspace root.
- Each `WorkspaceSession` contains the loaded `Workspace`, a lightweight
  dependency snapshot, an optional content fingerprint for derived cache keys,
  a memory token index, derived indexes, diagnostics, open time, and last-use
  time.
- Read-only commands use cached sessions.
- Mutating commands write canonical files first, then refresh the affected
  session scope.
- External edits are detected with file existence, length, and modified-time
  snapshots on session access. Full content fingerprints are recomputed only
  when reading or writing persistent derived caches.
- An explicit external CSV edit temporarily overrides normal freshness: the
  process-scoped workspace lock serves reads from the frozen session and rejects
  workspace writes until the user completes a forced reload. Completion replaces
  the whole session and clears undo state only after canonical files parse.

Refresh scopes:

- `All`
- `Tables`
- `Json`
- `Styles`
- `Sprites`
- `History`
- `AiMetadata`

## Persistent Derived Indexes

The following data may be cached under `.lokate/cache/v1/`:

- `completion_index`: CSV reference items, JSON reference items, labels, and
  previews.
- `reference_graph`: outgoing/incoming edges, broken refs, and recursive refs.
- `json_path_index`: JSON file key, path, scalar preview, and optional line hint.
- `sprite_catalog`: sprite name, sheet path, image path, x/y/w/h.
- `history_index`: compact entry UID/source/language revision map derived from
  `.lokate/history/state.json`.

## Frontend Architecture Rules

- `App.svelte` should be a thin shell. Feature logic belongs in stores,
  utilities, and feature components.
- No async work in reactive `$:` blocks.
- Large lists must be virtualized: rows, command palette results, JSON editor
  lines, sprite grids, and changes grid rows.
- Expensive derived data should be memoized by explicit version counters.
- Preview/render calls must debounce and ignore stale responses.
- Notifications are non-blocking. Token usage logs are UI-session state, not
  persistent workspace cache.

## Performance Observability

Set `LOKATE_PERF_LOG=1` to print backend timing logs for expensive operations.
Use stable labels:

- `workspace.load.cold`
- `cache.read`
- `cache.write`
- `tokens.index`
- `tokens.hit`
- `tokens.miss`
- `completion.index`
- `references.graph`
- `validation.full`
- `stale.report`
- `ai.context`

## Agent Checklist

Before changing architecture:

1. Read this file, `AGENTS.md`, and `CODEX_HANDOFF.md`.
2. Keep canonical data and cache data separate.
3. Add or update tests for cache invalidation and stale response behavior.
4. Run the narrowest relevant checks, then the full checks before handoff.
5. Do not revert unrelated user or agent changes.
