# Task 006 Handoff: ChatGPT Subscription AI Provider

## Branch

`feature/add-ai-sign-in`

## What Changed

- Added provider-aware, backward-compatible local AI settings.
- Preserved the OpenAI API-key provider and environment-variable fallback.
- Added a process-scoped Codex App Server JSON-RPC client with a Lokate-specific
  isolated `CODEX_HOME`.
- Added managed ChatGPT browser login, account status, logout, and dynamic
  `model/list` discovery.
- Routed single drafts, batched drafts, glossary creation, glossary translation,
  and game-context generation through the selected provider.
- Reused `lokate-ai` prompt, strict output-schema, and response-parser contracts
  across both transports.
- Added Settings UI for provider choice, connection state, account metadata,
  sign-in/sign-out, model refresh, and provider-specific model persistence.
- Kept saved models visible when a refreshed account catalog no longer exposes
  them instead of silently changing workspace configuration.
- Added the Tauri opener plugin so managed sign-in opens in the system browser.
- Fixed Windows startup discovery to prefer the npm package's native Codex
  executable before restricted WindowsApps/PATH candidates.
- Captured bounded Codex stderr and now distinguish child-process exit from an
  actual response timeout, with actionable launch diagnostics.
- Updated product and architecture documentation.

## Files And Areas Touched

- `crates/lokate-ai/src/lib.rs`
- `crates/lokate-desktop/src-tauri/src/codex_app_server.rs`
- `crates/lokate-desktop/src-tauri/src/lib.rs`
- `crates/lokate-desktop/src-tauri/Cargo.toml`
- `crates/lokate-desktop/src/App.svelte`
- `Cargo.lock`
- `README.md`
- `system_design.md`
- `task/AI_LOCALIZATION_WORKFLOW.md`
- `.agent/tasks/task-006-chatgpt-subscription-provider.md`
- `.agent/TASKS.md`

## Verification

- `cargo check -p lokate-desktop`: passed.
- `cargo test -p lokate-ai`: passed, 7 tests.
- `npm.cmd run build`: passed.
- Codex CLI `0.145.0` App Server smoke:
  - `initialize`: passed.
  - isolated signed-out `account/read`: returned the expected null account.
  - the post-fix npm native executable path passed both calls again.
- `cargo test -p lokate-desktop --lib`: compilation passed, but the Windows test
  executable failed to start with `STATUS_ENTRYPOINT_NOT_FOUND`.
- Browser-only Vite preview: loaded, but workspace commands cannot run without
  the Tauri IPC bridge.

## Risks And Follow-Ups

- A real ChatGPT login and entitled model-list/generation smoke test must be
  completed interactively in the Tauri app.
- The current distribution expects an installed `codex` executable. Bundle a
  compatible Codex CLI as a Tauri sidecar before shipping to users who may not
  have it installed.
- Codex App Server is an evolving integration protocol. Pin and test the bundled
  version if the app moves from installed-runtime discovery to a sidecar.
- ChatGPT subscription requests do not expose OpenAI Platform billing token
  usage, so the existing token log remains API-provider-only.
- `crates/lokate-core/src/changes.rs` has no textual diff but may appear modified
  locally because Rust formatting changed its worktree line endings.

## Intentionally Avoided

- Did not alter tracked workspace localization payloads or include internal
  table names, IDs, keys, or file paths in subscription requests.
- Did not reuse or mutate the user's normal Codex CLI authentication profile.
- Did not change unrelated in-progress task 002 coordination files.
