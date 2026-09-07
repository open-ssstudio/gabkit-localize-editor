## Why

Lokate currently carries the last selected translation language across tables, so opening a different table can unexpectedly start in a non-English column. Each table should instead open on English by default while still allowing users and explicit navigation to select another language.

## What Changes

- Default newly activated translator tables to their English language column.
- Prefer an English language label or locale code, with the workspace source language and first table language as safe fallbacks.
- Preserve an explicitly requested navigation language and preserve the active language during workspace refreshes.
- Stop treating a manual language choice in one table as the default for other tables.
- Do not change workspace files, localization generation, AI behavior, or the available language list.

## Capabilities

### New Capabilities

- `table-language-selection`: Defines how Lokate chooses the initial language when a translator table becomes active.

### Modified Capabilities

None.

## Impact

- Desktop editor language-selection state in `crates/lokate-desktop/src/App.svelte`.
- Focused frontend utility tests for deterministic language fallback behavior.
- Existing workspaces require no migration because the change only affects transient UI selection state.
