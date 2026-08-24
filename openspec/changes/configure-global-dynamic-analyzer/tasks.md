## 1. Workspace Contract

- [x] 1.1 Add canonical and legacy `loc.json` parsing with the resolved global analyzer default and focused load tests.
- [x] 1.2 Remove per-table analyzer state and update workspace construction sites.

## 2. Generation and Validation

- [x] 2.1 Use the global analyzer for validation, filename construction, schema output, collision checks, and stale cleanup.
- [x] 2.2 Add default, override, invalid, ignored-legacy, schema-version, and artifact-lifecycle tests.

## 3. Mutation and Desktop Integration

- [x] 3.1 Support object and array forms in table creation while preserving unknown settings and original shape.
- [x] 3.2 Update desktop dependency discovery and tests for object-form `loc.json`.

## 4. Examples and Documentation

- [x] 4.1 Convert the starter `loc.json` to the canonical envelope with the explicit default analyzer.
- [x] 4.2 Update README, usage guide, system design, and handoff documentation.

## 5. Verification

- [x] 5.1 Run core tests and desktop backend checks/tests.
- [x] 5.2 Run the frontend build and starter generation smoke coverage.
- [x] 5.3 Run `openspec validate configure-global-dynamic-analyzer --strict` and complete the handoff.
