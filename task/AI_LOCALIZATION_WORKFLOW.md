# AI Localization Workflow Summary

Latest checked commit: `580ab95 ongoing: ai intergration`.

This file summarizes the AI-assisted localization work completed tonight and the current product workflow.

## Workflow Goal

Lokate is now moving toward a draft-first AI localization workflow for game localization. English remains the source language. When source text changes, target languages can become stale. AI can generate reviewable drafts for stale or missing target cells, but generated text only becomes part of the CSV workspace after the user explicitly keeps it.

The intended loop is:

1. Developer edits source localization.
2. Lokate marks target languages stale when their stored source revision no longer matches the current source revision.
3. Changes view shows changed keys in a grid with all language cells visible.
4. Developer requests AI updates for stale changed cells.
5. AI returns drafts.
6. Developer selects which cells, whole keys, or all drafts to keep.
7. Accepted drafts update the workspace CSV values and write history events.
8. Publish creates a release snapshot for later diffing.

## Core Data Model

Implemented core modules include:

- `history`: append-only events for source edits, target edits, AI drafts, AI accept/reject, row changes, and release creation.
- `release`: semver release snapshots that can be compared against the current workspace.
- `staleness`: source revision hashing and stale target detection.
- `glossary`: tracked glossary data and locked-term validation.
- `ai_context`: game context, glossary, language policy, and AI context packet construction.
- `validation`: extended diagnostics for stale translations, AI draft validation, and locked glossary rules.

Tracked project data now lives under `.lokate/history`, `.lokate/releases`, and `.lokate/ai`. Local caches, the SQLite db, imports, exports, snapshots, and local AI credentials remain ignored.

## Desktop App

The desktop app is now the focus; CLI work was removed from the active workflow.

Implemented app-facing features:

- Settings view with categories for AI settings, glossary, game context, and appearance, plus a dedicated Style data workspace tool.
- AI provider selection between a workspace-local OpenAI API key and a ChatGPT
  subscription authenticated through Codex App Server.
- ChatGPT sign-in, account status, sign-out, and dynamic subscription model
  discovery are available in Settings.
- API key, base URL, provider, and provider-specific model choices are stored in
  ignored local settings. ChatGPT credentials are stored separately in Lokate's
  local app data.
- Model selection is a dropdown instead of free text. Subscription options come
  from `model/list`; a saved unavailable model remains visible until changed.
- Helper link/button for opening the OpenAI API key page.
- Glossary and game context management from the app.
- Changes view with a compact grid instead of log-only output.
- Sticky key column with fixed-width language columns and wrapped long text.
- Publish button moved outside Changes, opening a Publish modal.
- Release selector and release diff support.
- Preview of every language for each changed key.
- AI update action for out-of-date cells in changed keys.
- Network-backed AI generation actions show a modal progress screen that blocks
  pointer and keyboard actions until the request succeeds or fails.
- Draft review controls that allow keeping selected cells, all cells for a key, or everything.
- Click and drag selection for draft cells.
- Generated drafts are auto-selected so the user can keep all quickly.

## AI Request Design

AI calls reuse the same prompt and strict JSON-schema contracts from the
`lokate-ai` crate. The API-key provider sends them through the OpenAI Responses
API. The ChatGPT provider sends them through ephemeral, read-only Codex App
Server threads and parses the same structured output.

The request was changed from per-cell calls to compact batched requests. Retries were removed to avoid unexpected quota usage after rate limits.

The payload intentionally avoids internal table names, keys, ids, references, or file paths. The model receives only workspace context and anonymous request rows:

```json
{
  "workspace_context": {
    "source_language": "English(en)",
    "game_context": "...",
    "glossary": []
  },
  "request_keys": [
    {
      "request_key": "0",
      "source_text": "English source text",
      "out_date_loc": [
        {
          "target_language": "Vietnamese (Vietnam)(vi-VN)",
          "current_value": "Existing target value"
        }
      ]
    }
  ]
}
```

Responses return drafts by anonymous `request_key` and `target_language`. The backend maps them back to the real workspace rows internally.

## CSV Workspace Fixes

Some `loc.json` table definitions pointed at identical output CSV files with only `stylize = true` differing. Since stylized and non-stylized values should represent the same logical data, duplicate translator/final paths now load as aliases instead of duplicating or conflicting with workspace data. `stylize` no longer wraps values in style tags when reading or writing the logical localization value.

## Verification Run During Implementation

The AI localization changes were checked with:

```powershell
cargo test -p lokate-core
cargo test -p lokate-ai
cargo check -p lokate-desktop
npm.cmd run build
```

No additional build or test run was needed for this markdown-only summary update.

## Known Follow-Ups

- Add an ignore-errors generation mode so non-critical validation issues do not block AI generation.
- Add recent workspace shortcuts to the Home page.
- Run a final visual QA pass over the Changes grid at desktop and narrow widths.
- Exercise the compact AI payload against a real API key after quota/rate-limit concerns are resolved.

