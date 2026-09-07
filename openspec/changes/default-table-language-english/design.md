## Context

The desktop editor stores both `selectedLanguage` and a global `preferredLanguage`. Table activation calls `preferredTableLanguage`, which prioritizes that global preference and therefore carries a language chosen in one table into every later table that contains it. The workspace already exposes a canonical source language, which is English in Lokate's supported workspaces and examples.

## Goals / Non-Goals

**Goals:**

- Make every newly activated translator table start on English.
- Keep explicit navigation to a specific language intact.
- Keep a manual language change active until the user activates another table.
- Provide deterministic fallbacks for tables whose language metadata is incomplete.

**Non-Goals:**

- Persist a separate preferred language per table or workspace.
- Change the workspace language order or source-language data contract.
- Change translation generation, AI target selection rules, or CSV contents.

## Decisions

1. Use a small pure frontend helper to select the table default. It first finds an English language label or `en` locale code, then uses the workspace source language when the table contains it, and finally falls back to the first table language. This keeps selection deterministic and independently testable.
2. Remove the global preferred-language state. A manual picker change updates only the active table state; activation of another table invokes the English-first helper again. Keeping the existing global value with different precedence was rejected because it would retain state whose semantics no longer match the product behavior.
3. Preserve explicit navigation language parameters before applying the default. Navigation history, issue links, and other targeted actions remain authoritative because they represent user intent rather than a default.
4. Preserve a valid active language during workspace refresh. Refreshing metadata is not table activation and should not interrupt the user's current editing context.

## Risks / Trade-offs

- **Workspaces whose source language is not English** → English remains the requested editor default; the configured source is the safe fallback when no English column exists.
- **Unusual English labels are not recognized** → Locale parsing accepts common `English(...)`, `English`, and `(en)`/`-en` forms, then safely falls back to the first language.
- **Users previously relied on cross-table language carry-over** → The changed behavior is intentional and limited to table activation; explicit navigation remains available.

## Migration Plan

No data migration is required. The behavior ships as a desktop UI update and can be rolled back by restoring the previous selection helper and preference state.

## Open Questions

None.
