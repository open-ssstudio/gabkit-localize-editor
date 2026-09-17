## 1. Recursive Core Discovery

- [x] 1.1 Add failing catalog and validation regressions for nested Unity and TexturePacker metadata, nested relative paths, PNG dimensions, and unknown sprite reporting.
- [x] 1.2 Implement deterministic recursive sprite dependency discovery in `lokate-core` without following symlinks or junctions.
- [x] 1.3 Make the shared sprite catalog consume the recursive dependency paths while preserving parse and merge behavior.

## 2. Desktop Cache Integration

- [x] 2.1 Add a failing desktop regression proving nested metadata and PNG inputs participate in the sprite cache fingerprint.
- [x] 2.2 Replace desktop-only flat dependency enumeration with the shared core dependency paths.

## 3. Documentation And Verification

- [x] 3.1 Document arbitrary nested sprite layouts in the usage and system guides; no sample workspace changes are required.
- [x] 3.2 Run the focused and full core tests, desktop tests or documented loader fallback, and desktop check.
- [x] 3.3 Run strict OpenSpec validation and `git diff --check`.
- [x] 3.4 Record a unique handoff with branch, changes, verification, risks, and intentionally preserved work.
