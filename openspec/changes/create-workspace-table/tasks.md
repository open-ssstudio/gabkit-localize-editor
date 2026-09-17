## 1. Core Table Creation

- [x] 1.1 Add typed create-table request/result contracts and safe path/configuration validation.
- [x] 1.2 Create canonical empty CSV bytes, preserve and append `loc.json` values, snapshot configuration, and roll back a new CSV on failure.
- [x] 1.3 Add focused tests for translator/format success, advanced settings, preservation, reloadability, validation failures, and rollback.

## 2. Desktop Creation Flow

- [x] 2.1 Add and register the Tauri command with write-lock enforcement, session refresh, and refreshed workspace response.
- [x] 2.2 Add the anchored table-browser action and accessible common/advanced creation dialog with editable path suggestions and inline errors.
- [x] 2.3 Navigate to the created table and open the existing first-row composer after success.
- [x] 2.4 Verify theme, keyboard, focus, and compact-window behavior in one bounded visual pass.

## 3. Documentation And Verification

- [x] 3.1 Update the usage guide for in-app table creation and manual advanced configuration.
- [x] 3.2 Run `cargo test -p lokate-core`, `cargo check -p lokate-desktop`, and `npm.cmd run build`.
- [x] 3.3 Run `openspec.cmd validate create-workspace-table --strict`, `git diff --check`, and write the implementation handoff.
