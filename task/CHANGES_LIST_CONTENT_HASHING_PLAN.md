# Changes List Content Hashing Plan

## Problem

The Changes view should answer two separate questions:

1. What localization content changed?
2. Which target cells need translator attention?

Today those answers are partly derived from app-maintained history metadata.
That works when every edit goes through Lokate, but it is fragile because the
CSV files are the canonical workspace data and users can edit them directly.
When a CSV changes outside the app, Lokate can reload the new content, but the
history state may still describe the old source and target revisions. That can
make stale detection wrong, hide useful target edits, or make the Changes view
look more authoritative than it really is.

The fix is to treat app events as helpful provenance, not the source of truth
for detecting content changes. The source of truth should be a content-derived
index built from the canonical workspace files, with hashes and metadata that
can be compared like a small localization-specific git tree.

## Current Behavior

Relevant code:

- `crates/lokate-core/src/history.rs`
- `crates/lokate-core/src/release.rs`
- `crates/lokate-core/src/staleness.rs`
- `crates/lokate-core/src/cache.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src/App.svelte`

Current mechanisms:

- Release snapshots are content-based. `create_release` writes all current
  rows and cell hashes to `.lokate/releases/<version>.json`.
- `release_diff` rebuilds a current release-shaped snapshot and compares cell
  hashes against the selected release. This can detect direct CSV edits after a
  release baseline exists.
- Staleness is metadata-based. `stale_report` compares the current source
  revision with each target cell's `translated_from_source_revision` from
  `.lokate/history/state.json`.
- App edits update history through `record_cell_edit`, `record_row_created`,
  and `record_row_deleted`.
- Direct CSV edits bypass those recording functions.
- The desktop session detects external file changes with relative path,
  existence, file length, and modified time. Persistent derived caches use full
  file content fingerprints, but only for cache correctness.

This means the current Changes grid is strongest when a release exists and
weakest when it is trying to infer "what changed" or "what is stale" from
history state alone.

## Desired Model

Add a workspace content index that is generated from parsed canonical workspace
content. The index should be cheap enough to build when the Changes view or
stale report needs it, cacheable by the existing workspace content fingerprint,
and deterministic across machines.

Conceptually:

```text
workspace tree hash
  table tree hash
    row tree hash
      cell blob hashes
```

The index should represent logical localization data, not raw CSV bytes. CSV
formatting, row order changes, or newline differences should not create false
semantic changes unless the product explicitly decides row order matters.

## Proposed Core Types

Add a new core module, likely `lokate-core::content_index` or
`lokate-core::changes`.

```rust
pub struct WorkspaceContentIndex {
    pub schema_version: u32,
    pub source_language: String,
    pub workspace_hash: String,
    pub tables: BTreeMap<String, TableContentIndex>,
}

pub struct TableContentIndex {
    pub table: String,
    pub path: Option<String>,
    pub table_hash: String,
    pub rows: BTreeMap<String, RowContentIndex>,
}

pub struct RowContentIndex {
    pub table: String,
    pub key: String,
    pub id: String,
    pub entry_uid: String,
    pub source_revision: String,
    pub source_hash: String,
    pub row_hash: String,
    pub cells: BTreeMap<String, CellContentIndex>,
}

pub struct CellContentIndex {
    pub language: String,
    pub value_hash: String,
    pub value_preview: String,
    pub empty: bool,
}
```

The implementation can reuse existing pieces:

- `entry_uid_for_table`
- `source_revision_for_entry`
- `hash_text`
- `normalize_text`
- `build_release_snapshot` shape as prior art
- `fingerprint_files` and `CacheKey` for persistent caching

## Hashing Rules

Use SHA-256 with explicit type prefixes and field separators so hashes are
stable and unambiguous.

Recommended cell hash:

```text
cell\0<language>\0<normalized-value-byte-length>\0<normalized-value>
```

Recommended row hash:

```text
row\0<table>\0<entry-uid>\0<source-revision>\0
cell\0<language>\0<cell-hash>\0
cell\0<language>\0<cell-hash>\0
...
```

Recommended table and workspace hashes should fold child hashes in sorted key
order. Keep row order out of the semantic hash unless a separate "row moved"
feature is added later.

Normalize text the same way current history does: convert CRLF and CR to LF.
Do not trim values. Whitespace in localization strings is meaningful.

## Metadata Comparison

Add a comparison between:

- `current_index`: rebuilt from current canonical CSV/format/resource data.
- `recorded_index`: the last known content state from tracked Lokate metadata.
- optional `release_snapshot`: selected release baseline.

The comparison should produce typed changes:

```rust
pub enum ContentChangeKind {
    RowAdded,
    RowDeleted,
    RowRenamed,
    SourceChanged,
    TargetChanged,
    FormatChanged,
    IdChanged,
    LanguageAdded,
    LanguageRemoved,
}

pub struct ContentChange {
    pub table: String,
    pub key: String,
    pub entry_uid: String,
    pub language: Option<String>,
    pub kind: ContentChangeKind,
    pub old_hash: Option<String>,
    pub new_hash: Option<String>,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub provenance: ChangeProvenance,
}

pub enum ChangeProvenance {
    AppHistory,
    ExternalCsvEdit,
    ReleaseDiff,
    Inferred,
}
```

The first implementation does not need every variant in the UI. It does need
the backend to distinguish "content changed" from "metadata says stale".

## Reconciliation Rules

When the app sees direct CSV edits, it should reconcile metadata
conservatively. The goal is to make staleness correct without pretending the
app knows the user's intent.

Suggested rules:

- Source changed, target unchanged:
  - Append an `external_source_edit` event.
  - Update the tracked entry's current `source_revision` and `source_hash`.
  - Leave target cells translated from the old source revision.
  - Result: target languages become stale.
- Target changed, source unchanged:
  - Append an `external_target_edit` event.
  - Update that target cell's `value_hash`.
  - Set `translated_from_source_revision` to the current source revision.
  - Result: the direct target edit is treated as a current translation.
- Source changed and target changed in the same scan:
  - Append external source and target events.
  - Update value hashes.
  - Keep the target stale by default with a reason like
    `source_and_target_changed_external`.
  - Offer an explicit "Mark current" action if the user confirms the target was
    updated for the new source.
- Row added:
  - Add a tracked entry with origin `external_scan`.
  - Non-empty target values can be marked as translated from the current source
    only if the source did not also change from a known previous row.
  - Empty targets remain missing.
- Row deleted:
  - Append an `external_row_deleted` event and remove it from current history
    state.
  - Release diff can still show the deletion against a release snapshot.
- Row renamed:
  - If a stable non-duplicate `Id` exists, treat this as a rename.
  - Without a stable `Id`, start with delete plus add. Later, an inferred
    rename heuristic can match by row hash or source hash.
- Format tables:
  - Treat the format value as a synthetic `format` language, matching the
    current release snapshot behavior.

These rules make direct CSV edits visible and keep the app honest when it
cannot know whether a translator intentionally updated a target for a changed
source.

## Storage Decision

Use a separate tracked content scan file:

```text
.lokate/history/content_index.json
```

Keep `.lokate/history/state.json` focused on workflow revision state and keep
the new content index focused on last-seen canonical content. This adds one
metadata file, but it makes the model easier to reason about: history answers
"what does Lokate believe about workflow state?" and the content index answers
"what canonical content did Lokate last scan?"

If the content index is missing, stale, or corrupt, rebuild it from the current
workspace and treat the first scan as a baseline after explicit initialization.

Rejected alternative: extending `.lokate/history/state.json`. It has fewer
files, but it blurs workflow state with content scan state and makes future
reconciliation harder to audit.

## Storage Alternatives Considered

There were two reasonable storage paths.

### Option A: Extend `.lokate/history/state.json`

Pros:

- It already stores tracked entries, source revisions, and per-language value
  hashes.
- It is already tracked project metadata.
- Fewer files and fewer concepts.

Cons:

- Requires a schema bump and migration path.
- The state file becomes both workflow history state and last-seen content
  index.

### Option B: Add `.lokate/history/content_index.json`

Pros:

- Clean separation between event/history state and content scan state.
- Easier to rebuild or delete if it is wrong.
- Better fit for a git-like content tree.

Cons:

- More tracked metadata.
- Reconciliation has to keep two metadata files in sync.

Decision: use Option B from the start.

## Backend API Shape

Add one backend command that returns the complete Changes view model, rather
than having the frontend stitch together release diff, stale report, row
details, and AI draft state.

Possible command:

```rust
changes_summary(path, baseline)
```

Where `baseline` can be:

```rust
enum ChangesBaseline {
    WorkingMetadata,
    Release(String),
}
```

Response:

```rust
pub struct ChangesSummary {
    pub history_initialized: bool,
    pub baseline: String,
    pub rows_changed: usize,
    pub cells_changed: usize,
    pub stale: usize,
    pub missing: usize,
    pub external_edits: usize,
    pub rows: Vec<ChangeRowSummary>,
}
```

Each row can include both cell diffs and attention state:

- `changed`: value hash differs from baseline.
- `stale`: target translated from an older source revision.
- `missing`: target value is empty.
- `external`: change was detected from CSV comparison, not app event history.
- `ambiguous`: source and target both changed externally.

## Changes View UX

The UI should stop presenting all rows as one kind of "changed".

Suggested modes:

- `Needs attention`: stale and missing target cells, plus ambiguous direct CSV
  edits.
- `Changed content`: rows with content hash differences from the current
  metadata baseline or selected release.
- `Release diff`: rows changed since a release snapshot.

Cell flags should be more precise:

- `source`
- `changed`
- `stale`
- `missing`
- `external`
- `ambiguous`
- `AI`

When direct CSV edits are detected, show a compact notice:

```text
12 direct CSV edits detected since Lokate last scanned this workspace.
Review them before updating the metadata baseline.
```

Possible actions:

- `Refresh`: rebuild the current content index.
- `Update metadata baseline`: reconcile unambiguous external edits.
- `Mark selected current`: for ambiguous target edits that the user confirms
  are valid for the current source.
- `Open`: jump to the row.

The AI update action should use "Needs attention" cells, not simply all changed
cells. A direct target edit should not automatically become an AI candidate if
the source did not change.

## Cache And Performance

Do not hash all workspace contents on app open.

Use the existing pattern:

- Session freshness snapshot: relative path, existence, length, modified time.
- Full content fingerprint: only when a content-derived command needs it.
- Persistent cache key: existing `CacheKey` using workspace fingerprint plus
  any options such as selected release.

Potential cache entries:

- `content_index`
- `changes_summary`
- `stale_report`

Correctness must come from content hashes. Timestamp snapshots are only a fast
way to decide whether the session should reload.

## Implementation Plan

1. Add core content index builder.
   - Build from `Workspace`.
   - Exclude resource tables unless product wants resource changes in Changes.
   - Include translator tables and format tables.
   - Preserve duplicate path alias behavior from the current workspace loader.
2. Add pure diff functions.
   - `diff_content_indexes(old, current)`
   - `diff_release_snapshot(snapshot, current_index)` or adapt
     `release_diff` to use the new index.
   - Unit test direct source edits, target edits, both changed, added rows,
     deleted rows, format rows, duplicate IDs, and renamed rows with stable IDs.
3. Add metadata reconciliation.
   - Detect differences between history state and current index.
   - Append explicit external edit events.
   - Update history state using the conservative rules above.
   - Keep a dry-run mode so the UI can preview before mutating metadata.
4. Add `changes_summary`.
   - Return one backend-shaped view model for the Changes grid.
   - Include release diff, current content changes, stale/missing states, and
     direct-edit provenance.
5. Update the frontend Changes view.
   - Replace frontend grouping logic with backend rows.
   - Add filters or segmented modes for attention, content changes, and release
     diff.
   - Add direct-edit notice and reconciliation actions.
6. Verification.
   - Core Rust tests for index/diff/reconcile.
   - Desktop command test or integration fixture for direct CSV edits.
   - Manual app check: edit CSV outside Lokate, return to Changes, verify the
     row appears and stale status is conservative.

## Near-Term Minimal Version

If the full design is too large, the smallest useful improvement is:

1. Build a `current_index` from workspace content.
2. Compare it to `.lokate/history/state.json`.
3. Return a read-only "external CSV edits detected" section in Changes.
4. Mark source-changed external rows as stale even if history metadata is stale.
5. Do not auto-reconcile yet.

That would fix the worst trust problem without changing metadata writes. The
second pass can add reconciliation and "Mark current" actions.

## Decisions

- Store last-seen content state in `.lokate/history/content_index.json`, not in
  `.lokate/history/state.json`.
- Automatically mark a direct target edit as current only when the source hash
  is unchanged from the last content scan. If source and target both changed,
  keep the target stale until the user marks it current.
- Ignore row order changes in the Changes grid. The grid should focus on
  semantic localization content: added rows, deleted rows, renamed rows,
  source changes, target changes, format changes, and language columns.
- Exclude generated `final/*.csv` files from change detection. Only canonical
  translator and format inputs should drive Changes.
- Exclude resource CSV tables from the first implementation. They can get a
  separate "Referenced assets/resources changed" signal later if users need it,
  but they should not pollute translator attention workflows.
- Use neutral UI language: "direct CSV edits detected", "needs review", and
  "source and target both changed". Avoid phrasing like "conflict" or
  "out-of-sync" unless a real conflict blocks an action.

These decisions bias toward correctness, low surprise, and keeping the Changes
view centered on translator work rather than filesystem bookkeeping.
