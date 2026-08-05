# Handoff: Harden Translation AI Drafts

- Branch: `codex/translation-tools-review`
- Branch worktree: `D:\Hexpion\lokate\.worktrees\codex-translation-tools-review`
- Implementation worktree: `C:\Users\ADMIN\.codex\worktrees\fadc\lokate`

## What changed

- Isolated Edit Value preview language from the Translation details preview.
- Synchronized Edit Value language switching across the editable box, rendered preview, unsaved per-language modal values, and the explicit save destination.
- Increased rendered Translation text to 14px with a 1.55 line height.
- Renamed Translation details `Context` to `AI`, removed the language from the dialog identity line, and changed generation to all target languages through `ai_suggest_batch`.
- Listed per-language drafts in the AI dialog and merged pending draft-only keys into Review's Attention grid.
- Added actionable stale-key save recovery and contextual orphaned AI-draft errors.
- Fixed the post-save refresh to capture the saved key, retain the active Translation/Format selection atomically, and avoid inspecting an empty key after `loadRows()` clears mutable editor fields.
- Replaced per-cell Review full-text dialogs with an `Expand cells` control that uses the Focus Rail's solid selected state; compact mode stays virtualized, both modes keep value text top-aligned plus metadata/actions bottom-aligned, and expanded mode reveals complete selectable text in equal-height cells without stretching status chips or controls.
- Added a focused core test for accepting an orphaned AI draft.

## Files and areas touched

- `crates/lokate-desktop/src/App.svelte`
- `crates/lokate-desktop/src/style.css`
- `crates/lokate-core/src/ai_context.rs`
- `crates/lokate-core/src/history.rs`
- `crates/lokate-core/src/workspace.rs`
- `openspec/changes/harden-translation-ai-drafts/`

## Verification

- `npm.cmd run build` — passed in the branch worktree.
- `cargo +stable-x86_64-pc-windows-gnu test -p lokate-core accepting_orphaned_draft_identifies_full_row_and_recovery` — passed.
- `cargo +stable-x86_64-pc-windows-gnu check -p lokate-desktop` — passed.
- `rustfmt --check` for the three touched Rust files — passed.
- Impeccable layout detector for `App.svelte` and `style.css` — clean.
- Branch-backed native app reopened and rendered without shell/layout breakage.

## Notes

- AI generation was not sent to an external provider during verification, so the batch request was compile- and UI-verified without spending tokens.
- Existing unrelated changes in the worktree, including `FocusRail.svelte`, `src-tauri/Cargo.toml`, the prior OpenSpec change, and prior handoff, were preserved.
