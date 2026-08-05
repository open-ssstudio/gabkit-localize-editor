## Why

Translation preview state and AI draft state currently leak across views or disappear from Review, which makes editing feel unpredictable. Save failures also omit enough context that users cannot tell which workspace row became stale.

## What Changes

- Keep the Edit Value language local to that modal and synchronize its editable value, rendered preview, and save destination without changing Translation details.
- Increase rendered translation text slightly for easier reading.
- Rename the Translation details Context action to AI and simplify the modal identity line.
- Generate AI drafts for every target language of the active translator table and review them together.
- Include pending AI drafts in Review even when their rows are not stale, missing, or part of a release diff.
- Report stale-key save and AI-accept failures with the table, key, language, and recovery guidance.
- Refresh saved Translation and Format rows atomically so their table, key, and language selection remains active without a false post-save key lookup.
- Replace per-cell full-text dialogs in Review with a Working changes toggle that expands all selectable cells in aligned rows.
- No workspace files, schemas, or existing stored drafts require migration.

## Capabilities

### New Capabilities

- `translation-ai-draft-workflow`: Covers isolated translation preview state, all-language AI generation, Review visibility, and actionable stale-key failures.

### Modified Capabilities

None.

## Impact

The change affects the Svelte Translation and Review UI plus error text in `lokate-core`. Existing Tauri command names, stored AI draft files, localization CSV files, and workspace compatibility remain unchanged.
