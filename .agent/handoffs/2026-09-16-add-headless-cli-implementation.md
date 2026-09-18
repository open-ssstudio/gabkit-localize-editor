# Headless CLI implementation handoff

- Branch: `feature/headless-cli` in `D:\Hexpion\lokate - Copy`.
- Commits: one each for the `lokate-app` extraction, initial CLI and read-only generation check, locking and persistent undo, and remaining operations and distribution.
- Shared orchestration now lives in `crates/lokate-app`; desktop Tauri commands delegate to it. The Tauri-independent Codex App Server module moved with it. Browser sign-in, file-explorer opening, and external CSV edit sessions remain desktop-only.
- `crates/lokate-cli` builds the `lokate` binary with global `--workspace` and `--json`, direct structured results, exit codes 0/1/2, and `--input-json` for structured mutations. It exposes validation, generation/check, source paths, rows, previews, staleness, packages, locks and undo, row/reference/JSON/style/workflow/history/release/changes operations, and AI/glossary/game-context operations.
- Generation check validates first, generates into a temporary directory without snapshots, compares configured outputs byte for byte, and rejects `--ignore-errors`. Alternate-root generation rejects output paths that escape the temporary destination.
- Mutations use `.lokate/cache/lock` with ownership-checked cleanup. Undo/redo stacks are atomically persisted in `.lokate/cache/undo.json`, capped at 200 transactions, and refreshed across frontends. CLI network AI requests use only `OPENAI_API_KEY`.
- Documentation, architecture notes, and the existing Windows release workflow now include the CLI binary. The release archive name and notification step are unchanged.

## Verification

- `cargo test --workspace --offline` passed, including 29 app unit tests, the `example/6p08` shared-operation smoke test, 13 CLI integration tests, 83 core tests, and desktop compilation.
- `cargo build -p lokate-cli --offline`, `cargo check -p lokate-desktop --offline`, and `npm.cmd run build` passed.
- `cargo tree -p lokate-cli --offline --prefix none` had no Tauri, Wry, or WebView dependency.
- Visible desktop smoke on a temporary copy of `example/6p08`: opened successfully, Quality reported 0 errors and 219 warnings, a translation saved and was restored by Undo, and Generate reported 14 localization files, 5 link manifests, and 1 C# link file. The temporary workspace was removed afterward.
- `openspec validate add-headless-cli --strict` passed.

## Limits and follow-up

- No real OpenAI request was sent; missing-key behavior and saved desktop-provider override were tested without network access.
- The Windows GNU release workflow was reviewed but not executed locally. Its test step now exits after any failed suite.
- The desktop app may retain a recent-workspace entry for the removed temporary smoke directory in its local UI state. No repository files from that copy remain.
- The OpenSpec change remains active for integration; archive it when this branch is accepted into the canonical specs.
- No unrelated user or agent changes were reverted.
