# Agent Guide For GabKit Localize Editor

This repository is the GabKit Localize Editor (crates `lokate-*`, binary
`lokate`; the old names stay on purpose). It is a Rust workspace with a
Tauri/Svelte desktop app for localization workflows whose only output is
GabKit's `gabkit/` file set (no Unity, TMP or C# output). Agents should treat it as a product codebase with a
spec-driven planning and coordination under `openspec/`.

## First Read

Before changing code, read:

- `README.md` for product scope, crate layout, and common commands.
- `CODEX_HANDOFF.md` for the latest implementation state.
- `openspec/config.yaml` for the active workflow schema.
- `openspec list` for active changes, then the selected change's `proposal.md`,
  `design.md`, specs, and `tasks.md` before implementing it.

The `.agent/TASKS.md` index and `.agent/tasks/` files are retained as historical
records only. Do not create or claim new work there.

If your task touches AI localization behavior, also read:

- `task/AI_LOCALIZATION_WORKFLOW.md`

## Repository Shape

- `crates/lokate-core`: workspace loading, parsing, validation, references,
  preview, generation, history, releases, glossary, staleness, and AI context.
- `crates/lokate-ai`: OpenAI-backed draft generation client code.
- `crates/lokate-db`: SQLite metadata for local workflow state.
- `crates/lokate-desktop`: Tauri backend plus Svelte frontend.
- `example/`: sample localization workspaces.
- `task/`: project/product planning notes.
- `openspec/`: active change proposals, designs, specifications, and task
  checklists.
- `.agent/`: legacy task records and implementation handoffs.

## Coordination Rules

- Use one Git branch and one Git worktree per OpenSpec change when possible.
- Create new work with `openspec new change <change-name>` and keep its scope,
  decisions, requirements, and checklist in that change directory.
- Use `openspec list` and `openspec status --change <change-name>` to coordinate
  active work. Do not edit another agent's active change unless they explicitly
  ask for help.
- Check off the selected change's `tasks.md` as work is completed, and run
  `openspec validate <change-name> --strict` before handing it off.
- Archive completed changes with `openspec archive <change-name>` when the
  change is ready to become part of the canonical specs.
- Write final handoffs to `.agent/handoffs/` with a unique filename.
- Prefer small commits or clearly grouped changes so other agents can review or
  cherry-pick your work.
- Never revert unrelated user or agent changes. If you find unexpected changes,
  work around them or ask before touching them.

## Worktree Workflow

The main checkout should stay usable as the coordination and integration point.
Create sibling worktrees for parallel tasks:

```powershell
git fetch
git worktree add ..\lotake-worktrees\codex-my-task -b codex/my-task main
cd ..\lotake-worktrees\codex-my-task
```

If your base branch is not `main`, replace `main` with the agreed branch. If Git
reports dubious ownership on Windows, use a per-command safe directory flag or
configure the safe directory for your machine:

```powershell
git -c safe.directory=D:/WS/lotake status
git config --global --add safe.directory D:/WS/lotake
```

Before merging or handing off:

```powershell
git status --short
git diff --stat
```

When a worktree is done and merged, remove it from the main checkout:

```powershell
git worktree remove ..\lotake-worktrees\codex-my-task
git branch -d codex/my-task
```

## Build And Test Commands

Use the narrowest command that proves your change, then broaden if the touched
surface is shared.

Core Rust crates:

```powershell
cargo test -p lokate-core
cargo test -p lokate-ai
cargo test -p lokate-db
```

Desktop backend:

```powershell
cargo check -p lokate-desktop
```

Frontend:

```powershell
cd crates/lokate-desktop
npm run build
```

Browser-only frontend preview:

```powershell
cd crates/lokate-desktop
npm run dev -- --host 127.0.0.1
```

Full Tauri dev app:

```powershell
cd crates/lokate-desktop
npm run tauri -- dev
```

## Code Guidelines

- Follow the existing crate boundaries. Put pure localization logic in
  `lokate-core`, API client behavior in `lokate-ai`, local database metadata in
  `lokate-db`, and app orchestration/UI in `lokate-desktop`.
- Keep workspace CSV files as the canonical localization source. SQLite is for
  local workflow metadata.
- Keep tracked Lokate metadata under `.lokate/history`, `.lokate/releases`, and
  `.lokate/ai`, while keeping local credentials, caches, imports, exports,
  snapshots, and databases ignored.
- For frontend changes, match the existing Svelte style and verify with the app
  or a browser preview when layout behavior matters.
- For keyboard-navigated scrollable lists or modal result panes, keep the active
  item clipped inside its scroll container with `scrollIntoView({ block:
  'nearest' })`, and do not let passive mouse hover move the active selection
  after keyboard navigation.
- Treat `Ctrl/Cmd+F` as focus-search for the active view or modal. If a modal
  has its own search field, focus that before falling back to the background
  view search.
- For AI changes, preserve the anonymous request design: do not send internal
  table names, keys, file paths, or IDs unless the product decision changes.

## Handoff Expectations

A useful handoff includes:

- Branch/worktree name.
- What changed.
- Files or areas touched.
- Commands run and whether they passed.
- Known risks, skipped checks, or follow-up tasks.
- Any user or agent changes you intentionally avoided.
