# Task 006: ChatGPT Subscription AI Provider

## Owner

Codex

## Branch

`feature/add-ai-sign-in`

## Status

Done

## Goal

Add ChatGPT subscription authentication through Codex App Server, fetch the
signed-in account's model catalog dynamically, and allow every network-backed
Lokate AI workflow to use either ChatGPT subscription access or the existing
OpenAI API-key provider.

## Scope

- Preserve existing API-key settings and `OPENAI_API_KEY` fallback behavior.
- Add provider-aware local settings with backward-compatible deserialization.
- Manage a local Codex App Server process over stdio JSON-RPC.
- Add managed ChatGPT browser login, auth status, logout, and model discovery.
- Route draft, batch draft, glossary generation, glossary translation, and game
  context generation through the selected provider.
- Keep subscription prompts anonymous and run Codex in an isolated read-only
  working directory.
- Replace hard-coded frontend model lists with provider-discovered models.
- Add tests for settings migration, protocol parsing, model catalogs, and
  structured subscription responses.

## Verification

- `cargo check -p lokate-desktop` passed.
- `cargo test -p lokate-ai` passed (7 tests).
- `npm.cmd run build` passed.
- A direct Codex App Server smoke test passed `initialize` and signed-out
  `account/read` against Codex CLI `0.145.0`.
- After a reported closed-channel startup failure, the Windows resolver was
  updated to prefer the npm native Codex executable. The exact resolved binary
  passed another isolated `initialize` and `account/read` smoke test.
- `cargo test -p lokate-desktop --lib` compiled the test executable, but the
  executable could not start in this Windows environment because of
  `STATUS_ENTRYPOINT_NOT_FOUND` in a native dependency.
- Browser-only preview loaded successfully, but cannot exercise workspace
  Settings because that preview has no Tauri IPC bridge.
- A real ChatGPT login and entitled `model/list` request still require the user
  to complete browser authentication in the packaged/dev Tauri app.

## Notes

- OpenAI documents Codex App Server as the supported deep-integration surface
  for custom clients using managed ChatGPT authentication.
- ChatGPT subscription access is a Codex entitlement, not a generic bearer
  token for the OpenAI Platform Responses API.
- The first implementation targets an installed `codex` runtime. Packaging it
  as a Tauri sidecar remains a distribution follow-up.
- Startup now captures bounded stderr and distinguishes a real response timeout
  from a child-process exit, including the resolved command and exit status in
  the user-facing error.
- See `.agent/handoffs/2026-07-29-task-006-chatgpt-subscription-provider.md`.
