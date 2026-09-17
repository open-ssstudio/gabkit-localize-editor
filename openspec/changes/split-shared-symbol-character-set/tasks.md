## 1. Shared Symbol Generation

- [x] 1.1 Add Unicode-category classification and the common printable ASCII symbol baseline.
- [x] 1.2 Route letters and combining marks to language files and all visible non-letter glyphs to the shared set.
- [x] 1.3 Reserve `symbol.txt`, preserve snapshot/atomic writes, and report the shared artifact.
- [x] 1.4 Add focused classification, baseline, deduplication, artifact-count, and filename-collision tests.

## 2. Product Integration

- [x] 2.1 Include character-set artifacts in the desktop Generate success summary.
- [x] 2.2 Update product, usage, system, and architecture documentation with the split output and font-atlas migration requirement.

## 3. Verification And Handoff

- [x] 3.1 Run focused and full `lokate-core` tests, desktop Rust check, and frontend build.
- [x] 3.2 Run the frontend detector, formatting checks, strict OpenSpec validation, and `git diff --check`.
- [x] 3.3 Write the implementation handoff with compatibility notes and verification results.
