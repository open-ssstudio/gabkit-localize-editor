## 1. Canonical Row Contract

- [x] 1.1 Add per-entry Dynamic state, optional CSV parsing/writing, safe invalid-value diagnostics, and row lifecycle behavior.
- [x] 1.2 Add an atomic core batch setter with focused parsing, writing, and mutation tests.

## 2. Schema and Validation

- [x] 2.1 Replace `isdynamic` discovery with marked-entry discovery and emit schema version 1 entries, including empty parameter lists.
- [x] 2.2 Scope dynamic validation and forced-generation suppression to marked keys while retaining analyzer and artifact lifecycle behavior.
- [x] 2.3 Add deterministic aggregation, lifecycle, analyzer, and validation tests.

## 3. Desktop Integration

- [x] 3.1 Add the Tauri batch command, session refresh, grouped undo/redo, and backend tests.
- [x] 3.2 Add the inspector checkbox, row badge, Dynamic filter, and multi-selection Mark/Unmark actions with role and focus handling.

## 4. Examples and Documentation

- [x] 4.1 Update the starter CSV and remove its table-level `isdynamic` metadata.
- [x] 4.2 Update README, usage guide, and system design for the per-key schema version 1 contract.

## 5. Verification

- [x] 5.1 Run focused Rust formatting/tests and desktop backend checks/tests.
- [x] 5.2 Run the frontend build, UI detector, and a bounded interaction smoke test where available.
- [x] 5.3 Run `openspec validate mark-dynamic-localization-keys --strict` and complete the handoff.
