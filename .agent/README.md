# Lokate Multi-Agent Workflow

The goal of this folder is to let several agents work on Lokate at the same
time without constantly colliding in Git. The root `AGENTS.md` contains shared
rules. This folder contains live coordination files.

## Folder Layout

- `.agent/TASKS.md`: lightweight index of active, blocked, and completed tasks.
- `.agent/tasks/`: one task file per agent task.
- `.agent/templates/`: copyable templates for task notes and handoffs.
- `.agent/handoffs/`: final summaries from agents when they finish or pause.

## Normal Flow

1. Pick or create a task in `.agent/TASKS.md`.
2. Copy `.agent/templates/task-template.md` to
   `.agent/tasks/task-###-short-name.md`.
3. Create a branch and sibling worktree for the task.
4. Work mostly inside product files and your own task file.
5. Keep `.agent/TASKS.md` updates short: claim, block, finish, hand off.
6. When done, write a handoff in `.agent/handoffs/`.

## Naming

Use stable, sortable names:

- Task files: `task-001-ai-draft-errors.md`
- Handoffs: `2026-05-19-task-001-ai-draft-errors.md`
- Branches: `codex/ai-draft-errors`
- Worktrees: `..\lotake-worktrees\codex-ai-draft-errors`

## Worktree Commands

From the main checkout:

```powershell
git fetch
git worktree add ..\lotake-worktrees\codex-ai-draft-errors -b codex/ai-draft-errors main
```

Then work in the new folder:

```powershell
cd ..\lotake-worktrees\codex-ai-draft-errors
git status --short --branch
```

When the task is merged and the worktree is no longer needed:

```powershell
cd D:\WS\lotake
git worktree remove ..\lotake-worktrees\codex-ai-draft-errors
git branch -d codex/ai-draft-errors
```

## Conflict Avoidance

- One task file per task keeps coordination changes isolated.
- Avoid rewriting `.agent/TASKS.md`; append or edit only the relevant row.
- Avoid broad formatting-only changes in product files.
- If two agents must touch the same file, record the overlap in both task files.
- If a task depends on another branch, name that branch in the task file.

## Status Values

Use these in `.agent/TASKS.md` and task files:

- `Open`: ready to claim.
- `Claimed`: an agent is working on it.
- `Blocked`: waiting on input, another branch, or an external dependency.
- `Review`: implementation is ready for review or integration.
- `Done`: merged or otherwise complete.
- `Paused`: intentionally stopped with a handoff.

## What Belongs Here

Good `.agent/` content:

- Coordination notes.
- Task ownership.
- Handoff summaries.
- Verification records.
- Known conflict areas.

Keep product decisions, long design notes, and user-facing roadmap material in
the existing `task/` folder unless they are only useful for agent coordination.
