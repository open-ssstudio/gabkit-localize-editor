## 1. Canonical Row Contract

- [x] 1.1 Add inherited `IsLink` CSV parsing/writing, effective alias linkability, row response fields, and lifecycle preservation.
- [x] 1.2 Add the atomic core Link batch setter with parsing, preservation, alias, and missing-key tests.

## 2. Relationship Generation

- [x] 2.1 Filter opted-out resolved targets from normalized manifests while retaining valid empty sources and diagnostics behavior.
- [x] 2.2 Add manifest and aggregate C# regression tests proving excluded targets are absent.

## 3. Desktop Integration

- [x] 3.1 Add the Tauri batch command, session refresh, grouped undo/redo state, and backend tests.
- [x] 3.2 Add accessible single- and multi-selection Dynamic/Link property checkboxes above AI with all, none, and mixed states.

## 4. Examples and Documentation

- [x] 4.1 Add an `IsLink=false` example row and document inheritance and generated-output behavior.
- [x] 4.2 Update system and usage documentation for the canonical row override and inspector controls.

## 5. Verification

- [x] 5.1 Run focused core and desktop Rust tests/checks.
- [x] 5.2 Run the frontend build, bounded UI smoke check, and Impeccable detector.
- [x] 5.3 Run strict OpenSpec validation, `git diff --check`, and write the implementation handoff.
