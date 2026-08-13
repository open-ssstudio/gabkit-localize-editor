## Why

Lokate has no headless entry point. Every operation — validate, generate, import a translator package, inspect stale rows — is reachable only by a human clicking in the desktop app. That blocks two workflows the product already implies:

- **CI.** A game repository that consumes `final/*.csv`, `character-set/*.txt`, and `final/LokateLinks.g.cs` cannot verify on a pull request that those generated outputs match their sources. Drift is found by a human, later.
- **Coding agents.** Agents edit the canonical CSV and JSON files directly today, because those files are the source of truth and nothing stops them. They cannot validate the result or regenerate outputs, so an agent-authored localization change is unverified until someone opens the app.

The work is small because the desktop crate is already a service layer wearing a Tauri hat. Across the 4571 lines of `crates/lokate-desktop/src-tauri/src/lib.rs` there are 72 `#[tauri::command]` attributes, 76 `State<'_, …>` parameters, and three lines of genuine Tauri (`Builder`, `generate_handler`, `generate_context`). There is no `AppHandle`, no `Manager`, no `Emitter`, no window handle. Command bodies are 1–50 lines of orchestration over `lokate-core` free functions.

## What Changes

- Extract the orchestration layer from `crates/lokate-desktop/src-tauri/src/lib.rs` into a new `crates/lokate-app` crate, with its existing tests. Desktop keeps a thin `#[tauri::command]` shim over it; GUI behavior does not change.
- Add a `crates/lokate-cli` binary exposing every headless-capable operation, with `--json` output on all commands and a non-zero exit code when validation reports errors.
- Persist the undo/redo stack so it survives process exit, making undo available to the CLI and shared with the desktop app.
- Add an advisory write lock so a CLI mutation and an open desktop session cannot silently clobber each other.
- Add a check mode that regenerates outputs into a temporary directory and fails when the committed outputs no longer match their sources, writing nothing into the workspace.
- Package the binary into the zip the existing release workflow already uploads, beside the desktop executable.
- Out of scope: an MCP server, the file-explorer opener, ChatGPT browser OAuth in the CLI (it uses `OPENAI_API_KEY`), and a cross-process external-CSV-edit lock.

## Capabilities

### New Capabilities

- `headless-cli`: Defines the command-line surface, its output contract, exit codes, the operations that are deliberately not exposed, and concurrent access to a workspace also open in the desktop app.
- `persistent-undo-history`: Defines an undo/redo stack that survives process exit and is shared by every Lokate frontend.

### Modified Capabilities

- None. No capability has been archived into `openspec/specs/` yet.

## Impact

- Adds `crates/lokate-app` and `crates/lokate-cli` to the Cargo workspace. `lokate-desktop` keeps its command surface and public behavior.
- Moves roughly 3800 lines of orchestration and 700 lines of tests between crates. Phase 1 is a pure move: no behavior change, and the moved tests are the proof.
- `cargo build -p lokate-cli` does not touch Tauri, npm, or MSYS2, because `default-members` already excludes the desktop crate. The CLI is buildable on a machine that cannot build the app.
- `release-build.yml` gains one build step and one copy step; it keeps its existing structure, artifact name, and notification.
- Workspace CSV and JSON files, their schemas, and every generated output stay byte-identical. No migration.
- Adds two machine-local files under the already-ignored `.lokate/cache/`. No change to the required `.gitignore` patterns, so existing workspaces do not start warning.
