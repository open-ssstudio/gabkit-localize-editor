# Split Shared Symbol Character Set

## Branch And Worktree

- Branch: `bugfix/character-set`
- Worktree: `D:\Hexpion\lokate - Copy`

## What Changed

- Replaced the temporary forced-`9` approach with one generated `character-set/symbol.txt`.
- Added a printable ASCII non-letter baseline containing space, digits `0-9`, punctuation, and symbols.
- Routed Unicode letters and applicable combining marks to per-language files; routed discovered numbers, separators, punctuation, symbols, emoji, and private-use glyphs to the shared set.
- Excluded rich-text markup, controls, format characters, and line/paragraph separators.
- Reserved `symbol.txt`, suffixing a colliding language stem, and preserved snapshot plus atomic-write behavior.
- Reported `symbol.txt` with `kind: character_set` and `key: symbol` and included all character-set artifacts in the desktop Generate summary.
- Updated README, architecture, usage, and system documentation with the required font-atlas combination.
- Replaced the superseded OpenSpec change with `split-shared-symbol-character-set`.

## Verification

- `cargo test -p lokate-core generation::tests:: --no-fail-fast` passed (13 tests).
- `cargo test -p lokate-core --no-fail-fast` passed (81 tests plus doc tests).
- `cargo check -p lokate-desktop` passed.
- `npm.cmd run build` passed.
- Impeccable detector passed with no findings.
- `rustfmt --check crates/lokate-core/src/generation.rs` passed.
- `openspec.cmd validate split-shared-symbol-character-set --strict` passed.
- `git diff --check` passed.

## Compatibility And Known Issues

- Existing canonical workspaces need no migration. Regeneration rewrites language files without shared symbols and creates `symbol.txt`.
- Font-atlas consumers must combine the selected language file with `symbol.txt`.
- `cargo fmt --all -- --check` still reports unrelated pre-existing formatting differences in `crates/lokate-core/src/changes.rs`; that file was intentionally left untouched.
- No unrelated user or agent changes were modified.
