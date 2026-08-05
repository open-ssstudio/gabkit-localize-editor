## Context

Translation details and Edit Value currently share one preview-language variable. AI generation from Translation details creates one language draft, while Review derives rows only from change/staleness data, so otherwise healthy rows with pending drafts can disappear. Core errors identify only a bare key even though the caller knows the table, language, and action.

## Goals / Non-Goals

**Goals:**

- Isolate modal preview state without duplicating preview rendering logic.
- Use the existing batch AI command for every target language and expose the stored pending drafts in Review.
- Preserve the existing Review grid and selection model by merging synthetic draft markers into its row model.
- Make stale-key failures identify the failed operation and provide recovery guidance.

**Non-Goals:**

- Changing prompts, providers, AI draft storage, or acceptance semantics.
- Generating a draft for the source language.
- Migrating existing workspace or AI metadata.

## Decisions

1. Add a dedicated composer language and per-language modal value map. Edit Value will use the same preview renderer, load the selected language into the editor, preserve unsaved values while switching, and pass that local language explicitly to Save. Reusing the global language was rejected because it causes state leaks and can write a switched value to the wrong language.
2. Submit all target-language cells through `ai_suggest_batch`. Sequential single-language requests were rejected because the batch path already validates and stores drafts consistently and reports aggregate token usage.
3. Merge pending drafts into Review rows on the client. Changing the release/staleness summary format was rejected because pending AI drafts are workflow state, not canonical change data. Draft markers make the existing Attention filter and cell rendering include them.
4. Enrich stale-key errors at their source and at the save boundary. Silently retrying was rejected because a renamed/deleted row requires the user to confirm the current row before overwriting anything.
5. Capture the saved key before refreshing rows and make selection-preserving refresh atomic. Clearing `draftKey` before the post-save inspection was rejected because it causes a successful save to be followed by an empty-key lookup and a false error.
6. Keep Review virtualized in compact mode and render the complete filtered row set only while Expand cells is enabled. Present expansion as a compact pressed button alongside the filters, keep status and value content top-aligned in both modes, and retain a flexible middle track so metadata and actions remain bottom-aligned when expanded value text determines the row height. Per-cell dialogs were rejected because they interrupt comparison, and variable-height rows cannot share the fixed-height virtual window safely.

## Risks / Trade-offs

- [A table with many target languages creates a larger AI request] → Reuse the existing chunked batch command and exclude languages with an existing pending draft.
- [Synthetic Review rows have no release diff] → Hydrate current values normally and mark only pending-draft cells as attention items.
- [A local preview language can become invalid after switching tables] → Reconcile it to the selected language whenever the composer opens or the target table changes.
- [Refreshing after a stale-key save failure discards an obsolete selection] → Keep the user-entered draft in memory and explain that the current row must be reselected.

## Migration Plan

No data migration is needed. The UI and error text can be rolled back independently; stored draft and workspace formats remain compatible.

## Open Questions

None.
