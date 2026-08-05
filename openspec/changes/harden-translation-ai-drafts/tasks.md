## 1. Translation Preview

- [x] 1.1 Add composer-local preview-language state and wire Edit Value rendering to it.
- [x] 1.2 Increase rendered translation text size and verify the Translation details and Edit Value layouts.
- [x] 1.3 Synchronize Edit Value language switching across the editable value, rendered preview, and save destination while preserving unsaved modal values.

## 2. AI Draft Workflow

- [x] 2.1 Rename the Translation details action to AI and simplify the modal identity line.
- [x] 2.2 Generate drafts for all non-source table languages through the batch AI command.
- [x] 2.3 Merge pending draft-only keys and cells into the Review Attention grid.

## 3. Error Handling

- [x] 3.1 Add row identity and recovery guidance to stale-key save and orphaned-draft errors.
- [x] 3.2 Add or update focused tests for contextual key-not-found failures.
- [x] 3.3 Preserve Translation and Format selection through post-save refresh and remove the empty-key inspection that caused false key-not-found logs.
- [x] 3.4 Replace Review's per-cell full-text actions with a global aligned-cell expansion toggle while retaining compact virtualization.
- [x] 3.5 Polish the expansion toggle and keep status chips and actions compact in expanded Review rows.
- [x] 3.6 Keep compact Review value text top-aligned with expanded Review cells.
- [x] 3.7 Keep Review metadata and action controls bottom-aligned in expanded cells.

## 4. Verification and Handoff

- [x] 4.1 Run the frontend build, focused Rust tests/checks, Impeccable detector, and strict OpenSpec validation.
- [x] 4.2 Verify the native UI in the branch worktree and record the implementation handoff.
