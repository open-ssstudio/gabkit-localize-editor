## Context

`lokate-core` already exposes every localization behavior as free functions over a loaded `Workspace`: `Workspace::load`, `validate_workspace`, `generate_workspace`, `stale_report`, `export_package`, `import_preview`, `import_package`, the row mutators, history, releases, changes, glossary, and AI context. Convenience wrappers that take no token cache already exist, so a one-shot process needs no cache plumbing.

What does not exist headless is the layer above: session caching, undo bookkeeping, workflow-metadata joins, and the small orchestrations that combine several core calls (package merge, AI accept, change reconcile). All of it lives in the Tauri crate, and all of it is process state rather than Tauri state. `WorkspaceSessionStore` is three `Mutex<BTreeMap<…>>` fields — sessions, undo sessions, external CSV edits — reachable only through `State<'_, WorkspaceSessionStore>`.

Two consequences shape this design. Undo has **no persistence at all**: `grep undo` across `lokate-core` and `lokate-db` returns nothing, so an undo stack dies with the process and a second process cannot see the first one's history. And the external-edit "lock" is an in-memory map with no on-disk representation, so it is invisible to any other process.

## Goals / Non-Goals

**Goals:**

- One orchestration implementation shared by the desktop app and the CLI.
- A CLI that can validate and generate a workspace in CI and fail the build on errors.
- Machine-readable output for every command so an agent can consume results without scraping text.
- Undo that survives process exit, shared across frontends.
- Safe concurrent use of a workspace that is also open in the desktop app.

**Non-Goals:**

- An MCP server. Coding agents invoke command-line tools directly; a second protocol surface would wrap the same argv for no new capability. Revisit only for a host that cannot spawn processes.
- A long-running daemon or server mode.
- Exposing the file-explorer opener or ChatGPT browser OAuth headlessly.
- Making the external-CSV-edit session span processes.
- Any change to workspace file formats, generated output, or the desktop UI.

## Decisions

### Extract `lokate-app` instead of building orchestration twice

The CLI needs the same ~3800 lines that the desktop commands already contain. Duplicating them into a CLI crate would create two implementations of package merge, AI accept, and change reconcile that drift silently, because only one of them has tests.

This crosses the crate-boundary rule in `openspec/config.yaml`, which places "desktop orchestration/UI in lokate-desktop". The rule's intent is that pure localization behavior must not leak into a frontend; the extraction serves that intent by moving frontend-independent orchestration *out* of a frontend. The refined boundary is: `lokate-core` pure behavior, `lokate-app` workspace sessions and orchestration, `lokate-desktop` Tauri and Svelte, `lokate-cli` argv and stdout.

**Rejected:** a `lokate-ffi` crate re-exporting the desktop internals — it needs the same extraction first, plus an unsafe boundary nothing here requires. **Rejected:** driving the running desktop app over IPC — it demands the GUI be open, which is exactly what CI does not have.

### Phase 1 is a pure move, proven by the moved tests

The orchestration functions and helpers on both sides of `run()` move to `lokate-app`; `State<'_, WorkspaceSessionStore>` parameters become `&WorkspaceSessionStore`, and the 72 command attributes drop. The existing tests move without changed assertions or fixtures. Three desktop-only opener effects stay in the Tauri delegates: opening an external CSV, reopening it, and opening the ChatGPT sign-in URL. `codex_app_server.rs` moves to `lokate-app` because it has no Tauri dependency.

Desktop keeps macro-generated delegating commands plus explicit delegates for those opener effects. The `generate_handler!` list and frontend command signatures stay unchanged.

**Rejected:** moving code and adding CLI behavior in one commit. The diff would be unreviewable — a rename of 3800 lines with real changes hidden inside it.

### The CLI is one-shot, with no session cache

Each invocation loads the workspace, performs one operation, and exits. The session cache exists to make a GUI feel fast across many small interactions; a CLI process has exactly one. This removes cache invalidation, `refresh_session`, and freshness checks from the CLI path entirely.

Cost is a full workspace load per invocation. Acceptable: CI runs one or two commands per job, and an agent loop is edit-then-verify, not thousands of calls. Revisit only if a measured workflow shows the load dominating.

### Every command emits JSON on `--json`; validation drives the exit code

Return types already derive `Serialize` for the Tauri IPC boundary, so machine-readable output costs nothing. Default output is a short human summary; `--json` prints the same structure the desktop frontend receives.

`validate` exits 1 when the report contains errors, 0 otherwise; warnings do not fail. `generate` refuses to write when validation has errors unless `--ignore-errors` is passed, mirroring the desktop control. This makes `lokate validate` a usable CI gate with no output parsing.

### Persist undo under `.lokate/cache/`, not a new tracked path

The undo stack serializes to `.lokate/cache/undo.json`, and the advisory lock is `.lokate/cache/lock`. `cache/` is already in the required ignore patterns, so `REQUIRED_PATTERNS` in `lokate-core/src/gitignore.rs` needs no new entry and no existing workspace starts reporting a missing pattern after upgrading.

Undo history is machine-local and disposable, which matches `cache/` semantics: losing it costs a user their undo depth, never their data. The canonical CSV files remain recoverable through git and through the existing `.lokate/snapshots/`.

**Rejected:** `.lokate/undo.json` with new required ignore patterns — the missing-gitignore warning shipped in #36, so every existing workspace would warn until regenerated, for a file nobody tracks. **Rejected:** storing undo in `lokate.db` — it is the workflow-metadata store, and undo rows are transient blobs with a different lifetime.

### The lock is advisory, coarse, and honored by both frontends

A writer creates `.lokate/cache/lock` containing pid, frontend name, and an ISO timestamp, then removes it when the operation completes. Readers never take it. Both `lokate-app` mutation entry points check it and refuse with an actionable message naming the holder.

A stale lock older than a configurable threshold is reported as stale and can be cleared with `lokate unlock`. Locks are not honored across network filesystems, and this is not a correctness barrier against a determined concurrent writer — it converts the common accident, a CLI import while the app is open, into an explicit error.

<!-- ponytail: whole-workspace lock, not per-table. Split only if a real workflow needs two concurrent writers on one workspace. -->

**Rejected:** OS advisory file locks — they release on process crash, which sounds better, but they cannot carry the holder identity that makes the error message actionable, and the desktop app holds no long-lived writer to lock with.

### Ship the binary from the existing release job

`release-build.yml` already builds a Windows release and packages `lokate-desktop.exe`, `WebView2Loader.dll`, and `example/` into an uploaded zip. The command-line binary joins that package: one `cargo build -p lokate-cli --target x86_64-pc-windows-gnu` step and one `Copy-Item` into the existing package directory. No second workflow, no separate release channel, and a user who already has the app has the CLI beside it.

**Rejected: put the command line inside `lokate-desktop.exe`** and dispatch on argv before `Builder::run()`. It would work — `main.rs` declares no `windows_subsystem` attribute, so the binary is console-subsystem and its standard output reaches the caller. The problem is the build, not the output. `tauri.conf.json` sets `beforeBuildCommand: npm run build` with `frontendDist: ../dist`, so that binary cannot be produced without Node, the Svelte bundle, the WebView2 chain, and on Windows the MSYS2 toolchain; the release job also ships `WebView2Loader.dll` next to it. A continuous-integration job that only wants `validate` would pay for the entire graphical build, and a Linux runner could not build it at all. `default-members` already excludes the desktop crate for this reason. A thin binary keeps `cargo build -p lokate-cli` toolchain-free, which is the point.

Argv passthrough on the desktop binary remains available later as a small addition for single-file convenience; it is not a substitute for the separate binary.

**Rejected: `cargo install --path crates/lokate-cli` as the only distribution** — it requires a Rust toolchain on every consumer, including the game repositories that only want to run a check.

### Verify generated outputs without writing them

`generate --check` regenerates every configured output into a temporary directory, compares each result byte-for-byte against the file currently on disk, writes nothing into the workspace, and exits non-zero listing the paths that differ or are missing. This is the continuous-integration gate the change exists for: a game repository asserts that its committed `final/*.csv`, `character-set/*.txt`, `final/*.link.json`, and `final/LokateLinks.g.cs` still match their sources, without dirtying the tree or needing a follow-up `git diff --exit-code`.

Generation is deterministic, so a byte comparison is the correct check. `--check` implies validation: an error-level report fails the command before any comparison, because outputs generated from an invalid workspace are not a meaningful baseline.

**Rejected: generate in place and let the caller run `git diff --exit-code`** — it requires a git checkout, mutates the tree on a failing run, and reports nothing when a workspace is consumed outside version control.

### Operations that stay desktop-only

- `open_source_in_explorer` — shells out to a file manager; meaningless without a session.
- `chatgpt_login_start`, `chatgpt_account_status`, `chatgpt_logout` — browser OAuth. The CLI reads `OPENAI_API_KEY`; AI commands fail with an actionable message when it is absent.
- `start_external_csv_edit`, `get_external_csv_edit`, `reopen_external_csv_edit`, `finish_external_csv_edit` — the lock is per-process and cannot span a CLI invocation that exits. The CLI exposes `lokate path <table>` to print the canonical CSV path; the agent edits it with its own tools, and the next `validate` or `generate` reloads from disk anyway.

## Risks / Trade-offs

- **A 3800-line move can hide a behavior change.** Mitigated by moving tests unedited and by keeping phase 1 in its own commit and its own pull request, reviewable as a rename.
- **CLI writes reach files the desktop app has cached.** Mitigated by the advisory lock; the residual case is a desktop session left open across a CLI run that took the lock cleanly, where the app's view is stale until reloaded. Detecting that needs the file-watching Lokate deliberately does not do.
- **Undo semantics widen.** A CLI-recorded transaction becomes undoable in the GUI. Transactions already carry an origin label, so the history list can name the frontend that produced each entry.

## Migration Plan

No workspace migration. Existing workspaces work unchanged with both frontends. `.lokate/cache/undo.json` is created on first mutation; a missing or malformed file is treated as an empty stack, never an error.

Phases land as separate pull requests, each independently revertable: extraction, then CLI, then persistence and locking, then the remaining verbs.

## Open Questions

None. Both questions raised in review are resolved above, under "Ship the binary from the existing release job" and "Verify generated outputs without writing them".
