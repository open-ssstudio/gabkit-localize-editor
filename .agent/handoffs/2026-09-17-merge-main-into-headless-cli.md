# Merge main into headless CLI

- Branch: `feature/headless-cli` in `D:\Hexpion\lokate - Copy`.
- Merged `origin/main` at `4f313f1` into the headless CLI branch. The merge had conflicts in `crates/lokate-core/src/generation.rs` and `crates/lokate-desktop/src-tauri/src/lib.rs`.
- Combined main's symbol character set and dynamic metadata generation with the CLI's alternate destination generation. `generate --check` now writes those artifacts to its temporary destination and leaves the source workspace untouched.
- Ported main's create-table, explicit refresh, dynamic-key, and link-key desktop commands into shared `lokate-app` orchestration and retained the Tauri delegates. Undo snapshots now preserve dynamic and link flags, including when loading older persisted snapshots.
- Moved main's recursive Unity sprite catalog integration and canonical `loc.json` envelope dependency tracking into `lokate-app`. Added focused tests for those behaviors, refresh, undo state, and alternate destination dynamic output.
- The new main branch frontend, core behavior, documentation, and OpenSpec changes were retained. No unrelated user or agent changes were reverted.

## Verification

- `cargo test --workspace`: passed (7 AI, 36 app, 1 app smoke, 13 CLI, 129 core tests, plus desktop and doc tests).
- `cargo check -p lokate-desktop`: passed.
- `npm.cmd run build` in `crates/lokate-desktop`: passed.
- `node --test` in `crates/lokate-desktop`: 30 passed.
- `cargo fmt --all --check`: passed.
- `openspec validate add-headless-cli --strict`: passed.

## Limits

- No live OpenAI request or visible desktop smoke was run during this merge.
- The OpenSpec change remains active until the PR is integrated.
