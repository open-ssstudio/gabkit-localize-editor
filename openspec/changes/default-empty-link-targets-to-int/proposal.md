## Why

`LokateLinks.g.cs` currently emits target types with no values as C# strings.
Projects whose link identities are normally integers then receive a string
accessor only because all links of that type were removed or absent. Empty
target types should use the integer API as the stable default.

## What Changes

- Generate `int[]` storage and `ReadOnlySpan<int>` accessors for link types with
  no emitted target values.
- Preserve integer inference for numeric-only target types.
- Preserve string storage and accessors for mixed, nonnumeric, or out-of-range
  target IDs.
- Keep normalized `.link.json` manifests unchanged.
- **BREAKING**: An empty generated target accessor changes from
  `ReadOnlySpan<string>` to `ReadOnlySpan<int>`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `keyword-link-manifests`: Empty generated C# target types default to integer
  storage and accessors.

## Impact

- Changes C# serialization and focused tests in `lokate-core`.
- Changes generated-link API documentation.
- Requires no workspace configuration or JSON migration; consumers regenerate
  `LokateLinks.g.cs` and update any empty-target accessor declarations.
