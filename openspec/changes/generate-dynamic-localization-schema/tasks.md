## 1. Workspace Contract

- [x] 1.1 Add `isdynamic` and optional `dynamicAnalyzer` workspace metadata with backward-compatible defaults.
- [x] 1.2 Add versioned dynamic schema models, deterministic serialization, placeholder compilation reuse, and v1 sample type inference.

## 2. Validation and Generation

- [x] 2.1 Validate translator opt-in, source values, analyzer names/configuration, output collisions, and unknown inferred types.
- [x] 2.2 Integrate aggregate JSON and optional byte-identical `.additionalfile` output into generation, including stale artifact cleanup and forced-generation safety.
- [x] 2.3 Add focused `lokate-core` tests for schema shape, inference, deterministic order, diagnostics, companion output, and cleanup.

## 3. User-Facing Integration

- [x] 3.1 Add a dynamic translator sample to the starter workspace.
- [x] 3.2 Update desktop generation messaging for dynamic artifacts.
- [x] 3.3 Document authoring rules, schema shape, Unity/Roslyn consumption, compatibility, and limitations.

## 4. Verification

- [x] 4.1 Run Rust formatting and the narrowest relevant `lokate-core` tests.
- [x] 4.2 Run frontend checks affected by the desktop message update.
- [x] 4.3 Run `openspec validate generate-dynamic-localization-schema --strict` and mark completed tasks.
