## 1. Refresh Contracts

- [x] 1.1 Add failing frontend unit tests for contextual scope selection and affected dirty-state labels.
- [x] 1.2 Implement the pure refresh-context helpers and make the focused tests pass.
- [x] 1.3 Add failing desktop backend tests for forced session reload and external-CSV refresh rejection.
- [x] 1.4 Implement `refresh_table` and `refresh_workspace`, register them with Tauri, and compile the backend assertions.

## 2. Desktop Shell

- [x] 2.1 Add failing Focus Rail behavior coverage for persistent manual Tools state and keyboard dismissal.
- [x] 2.2 Implement manual Tools toggling without outside-click or route-selection closure.
- [x] 2.3 Add the contextual refresh control, safe discard confirmation, selection restoration, derived-state invalidation, and accessible loading/error states.
- [x] 2.4 Add the authored refresh icon and responsive top-bar styling across retained themes and compact widths.

## 3. Documentation And Verification

- [x] 3.1 Update the usage guide for persistent Tools and contextual refresh; no sample workspace changes are required.
- [ ] 3.2 Run focused frontend tests, `npm.cmd run build`, `cargo test -p lokate-desktop`, and `cargo check -p lokate-desktop`. Frontend tests, build, check, and desktop test compilation pass; the Windows loader blocks the test executable before the harness starts (`0xc0000139`).
- [x] 3.3 Inspect expanded/collapsed and wide/compact interaction states, run the Impeccable detector once, and resolve material findings.
- [x] 3.4 Run `openspec validate refine-tools-and-contextual-refresh --strict`, run `git diff --check`, and write a unique implementation handoff.
