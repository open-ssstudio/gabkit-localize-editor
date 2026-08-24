# Support Dynamic String Parameters

## Why

Dynamic localization currently infers numeric and boolean placeholder samples, but ordinary textual samples such as `{hero}` are serialized as `unknown`. The configured analyzer rejects that type, so dynamic strings cannot expose typed string arguments.

## What Changes

- Add `string` to the schema-version-1 dynamic parameter types.
- Infer ordinary non-numeric placeholder samples as `string` without an unknown-type warning.
- Preserve `unknown` for numeric-looking samples that cannot be represented by the supported numeric types.
- Update `Game.LocalizationGenerator` to accept `string` and emit C# `string` parameters.
- Document and test the end-to-end contract.

## Non-goals

- No payload schema-version bump.
- No nullable-string type or new placeholder syntax.
- No conversion of unsupported numeric literals to strings.

## Compatibility

Existing `int`, `float`, `bool`, and `unknown` payloads retain their behavior. Consumers that understand schema version 1 must add support for the new `string` enum value before consuming newly generated textual parameters.
