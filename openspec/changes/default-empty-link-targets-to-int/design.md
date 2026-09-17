## Context

Target value types are inferred once per project link type. The serializer
currently requires at least one emitted value before choosing `int`, which
makes an empty type fall back to `string` even though empty arrays contain no
value that requires string representation.

## Goals / Non-Goals

**Goals:**

- Make the generated C# API default empty target types to `int`.
- Preserve all existing behavior for non-empty target types and normalized JSON.

**Non-Goals:**

- Changing source-ID validation or lookup.
- Changing target IDs in `.link.json`.
- Adding configuration for a project's preferred empty target type.

## Decisions

### Use universal integer inference

A target type is numeric when every emitted ID parses as Rust `i32`. The
universal check is true for an empty collection, so empty types generate
`int[]` and `ReadOnlySpan<int>` without a separate special case. Numeric-only
types continue to normalize their emitted C# literals, while mixed,
nonnumeric, and out-of-range values continue to fall back atomically to
strings.

Configuring the fallback per link type was rejected because the requested
integer default is deterministic and requires no workspace schema change.

## Compatibility

The normalized JSON contract is unchanged. Regenerating can change an empty
accessor from `ReadOnlySpan<string>` to `ReadOnlySpan<int>`; this is an
intentional generated C# API change.
