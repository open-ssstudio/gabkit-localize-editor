## Context

The link aggregate groups targets into one generated array and accessor per
project link type. The current serializer always chooses `string`, although the
source IDs already use signed 32-bit integer parsing and many target types use
the same numeric identity convention. A target accessor has one static return
type, so inference must happen for the complete target type rather than for an
individual array element.

## Goals / Non-Goals

**Goals:**

- Generate integer storage and spans for target types whose emitted IDs all fit
  in a C# `int`.
- Preserve arbitrary project keys without dropping or rewriting them.
- Keep range slicing, source lookup, ordering, and JSON manifests unchanged.

**Non-Goals:**

- Adding union or generic target APIs.
- Changing source-ID validation.
- Changing normalized manifest IDs or deduplication rules.

## Decisions

### Infer one value kind per project link type

The serializer will inspect the target values collected for each link type. A
type becomes numeric only when it has at least one target and every target
parses as Rust `i32`, matching C#'s signed 32-bit `int`. Numeric arrays emit the
parsed canonical decimal values, and their accessors return
`ReadOnlySpan<int>`.

Inferring each element independently was rejected because a C# array and method
return need one compile-time element type. Generating parallel string and
integer APIs was rejected because it duplicates data and leaves consumers with
an unnecessary choice.

### Fall back atomically to strings

If any value of a target type is nonnumeric or outside the signed 32-bit range,
the complete type stays `string[]`/`ReadOnlySpan<string>`. Types with no target
values also stay strings because there is no evidence from which to infer a
numeric contract. String fallback preserves original spelling such as leading
zeros and custom keys.

Skipping only invalid targets was rejected because it would silently alter the
relationship graph. Treating out-of-range values as a wider numeric type was
rejected because the requested contract is specifically `int` and source lookup
already establishes the 32-bit boundary.

## Risks / Trade-offs

- [Generated accessor types can change for existing consumers] -> Document the
  behavior as a generated-API migration and keep string fallback deterministic.
- [Adding one nonnumeric ID changes the whole target type back to string] ->
  Infer across the complete type so no links are lost and mixed arrays remain
  representable.
- [Numeric spelling such as `001` is normalized to `1`] -> This is inherent in
  emitting an integer value; JSON manifests retain the original ID.

## Migration Plan

Regenerate `LokateLinks.g.cs` and update consumers of numeric-only accessors to
use `ReadOnlySpan<int>`. No workspace or JSON migration is required. Rollback
restores unconditional string serialization and regenerates the aggregate.

## Open Questions

None.
