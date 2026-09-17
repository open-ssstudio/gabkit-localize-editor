## Why

`LokateLinks.g.cs` currently emits every target ID as a C# `string`, even when
all IDs of a project link type are signed 32-bit integers. Numeric-only link
types should expose their natural runtime representation and avoid downstream
string parsing.

## What Changes

- Infer the generated C# target value type independently for each project link
  type.
- Emit `int[]` storage and `ReadOnlySpan<int>` accessors when that type has at
  least one target and every target ID parses as a signed 32-bit integer.
- Preserve `string[]` storage and `ReadOnlySpan<string>` accessors for types
  containing any nonnumeric or out-of-range target ID, and for types without
  target values.
- Keep normalized JSON link manifests unchanged.
- **BREAKING**: A generated `Get{Type}Targets` method can change from
  `ReadOnlySpan<string>` to `ReadOnlySpan<int>` when all of that target type's
  generated IDs are numeric.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `keyword-link-manifests`: Generated C# accessors use integer target values
  when the complete target type can be represented as signed 32-bit integers.

## Impact

- Changes C# serialization and focused tests in `lokate-core`.
- Changes the generated C# API and its documentation; consuming projects may
  need to update numeric target call sites from strings to integers.
- Existing workspace configuration and normalized `.link.json` files require
  no migration.
