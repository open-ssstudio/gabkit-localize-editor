Each numbered section lands as its own pull request, stacked in order. Sections 1 and 2 are independently useful; 3 and 4 can be dropped without invalidating them.

## 1. Extract The Orchestration Crate

- [x] 1.1 Add `crates/lokate-app` to the Cargo workspace members and `default-members`, depending on `lokate-core`, `lokate-ai`, and `lokate-db`.
- [x] 1.2 Move desktop orchestration and its trailing helpers into `lokate-app`, replacing `State<'_, …>` with references and removing `#[tauri::command]`. Keep Tauri opener calls in the desktop delegates so `lokate-app` remains Tauri-free. Make the session store, result types, and command functions public.
- [x] 1.3 Move the existing test module unedited into `lokate-app` and confirm it compiles with no assertion or fixture changes; treat any required edit as a review item, not a fix.
- [x] 1.4 Reduce the Tauri layer to macro-generated delegates, with explicit delegates for desktop-only opener effects. Keep the `generate_handler!` list and every command name and signature unchanged.
- [x] 1.5 Keep `codex_app_server.rs` in `lokate-desktop` if it depends on Tauri process or window behavior; otherwise move it with the rest.
- [x] 1.6 Run `cargo test -p lokate-app`, `cargo test -p lokate-core`, `cargo check -p lokate-desktop`, and `npm.cmd run build` in `crates/lokate-desktop`.
- [ ] 1.7 Launch the desktop application, open `example/6p08`, and confirm open, validate, edit, undo, and generate behave as before.

## 2. Command-Line Binary

- [x] 2.1 Add `crates/lokate-cli` with a `clap` derive command tree, a global `--json` flag, and a global workspace path argument.
- [x] 2.2 Implement `validate`, exiting non-zero when the diagnostic report contains errors and zero when it contains only warnings.
- [x] 2.3 Implement `generate` with `--ignore-errors`, refusing to write when validation reports errors and no force flag is given.
- [x] 2.4 Implement `generate --check`: validate first, regenerate into a temporary directory, compare every configured output byte-for-byte against the workspace copy, write nothing, and exit non-zero listing differing or missing paths.
- [x] 2.5 Implement `path <table>`, printing the configured source path and never the generated output path.
- [x] 2.6 Implement `rows`, `get`, `preview`, and `stale` over the existing orchestration entry points.
- [x] 2.7 Implement `package export`, `package preview`, `package import`, and `package merge`, moving `discover_package_dirs` and the merge loop into `lokate-app`. Exit non-zero when a preview reports stale sources, target conflicts, or unknown keys.
- [x] 2.8 Emit the frontend's structured result as JSON on standard output under `--json`, keeping all human-facing text on standard error.
- [x] 2.9 Add integration tests that run `validate`, `generate`, `generate --check` in both the current and stale cases, `path`, and a package round trip against a copy of `example/6p08` in a temporary directory, asserting exit codes, generated file presence, and that check mode leaves the copy unmodified.
- [x] 2.10 Run `cargo test -p lokate-cli` and `cargo build -p lokate-cli` on a checkout with no Node or Tauri toolchain available.

## 3. Locking And Persistent Undo

- [x] 3.1 Add an advisory workspace lock at `.lokate/cache/lock` recording pid, frontend name, and an ISO timestamp; take it around every mutation entry point in `lokate-app` and release it on both success and failure.
- [x] 3.2 Refuse a mutation while another frontend holds the lock, with a message naming the holder, and leave read-only operations unaffected.
- [x] 3.3 Add `lokate unlock`, reporting and clearing a lock older than the staleness threshold and refusing to clear a fresh one without an explicit override.
- [x] 3.4 Serialize the undo and redo stacks to `.lokate/cache/undo.json` on mutation, load them on first access, and treat a missing, empty, or malformed file as an empty history.
- [x] 3.5 Record the originating frontend on each transaction and surface it in the undo history listing.
- [x] 3.6 Apply the existing stack limit to the persisted history, discarding the oldest transactions first.
- [x] 3.7 Add `lokate undo`, `lokate redo`, and `lokate undo --history`.
- [x] 3.8 Add tests for lock acquisition and refusal, stale-lock clearing, persistence round trip, malformed-file recovery, limit trimming, and cross-frontend undo of a command-line mutation.
- [x] 3.9 Confirm `REQUIRED_PATTERNS` in `crates/lokate-core/src/gitignore.rs` is unchanged and that opening an existing workspace reports no new missing-pattern warning.

## 4. Remaining Operations And Documentation

- [ ] 4.1 Expose the row mutators, references, JSON files, styles, workflow metadata, history, releases, and changes commands.
- [ ] 4.2 Expose the AI context, glossary, game-context, and draft commands, authenticating from `OPENAI_API_KEY` and failing with an actionable message when it is absent.
- [ ] 4.3 Confirm the file-explorer opener, browser sign-in, and external-CSV-edit commands are absent from the command tree.
- [ ] 4.4 Document the command-line surface, exit codes, JSON output, locking, and the desktop-only operations in `docs/LOKATE_SYSTEM_GUIDE.md`, and add a CI usage example that validates and generates a workspace.
- [ ] 4.5 Note in `docs/LOKATE_USAGE_GUIDE.md` that undo history now survives restarts and can include command-line changes.
- [ ] 4.6 Update `README.md` for the new crates and correct `LOCALIZATION_WORKSPACE_TOOL_PLAN.md`, which claims a `lokate-cli` crate that has never existed.
- [ ] 4.7 Add a `cargo build -p lokate-cli --target x86_64-pc-windows-gnu` step to `release-build.yml` and copy the binary into the existing package directory, keeping the artifact name, archive layout, and notification step unchanged.
- [ ] 4.8 Document the continuous-integration recipe for a consuming game repository: check out, run `generate --check`, fail the build on drift.
- [ ] 4.9 Run `cargo test --workspace`, `cargo check -p lokate-desktop`, and `npm.cmd run build`.
- [ ] 4.10 Run `openspec validate add-headless-cli --strict` and write the implementation handoff to `.agent/handoffs/`.
