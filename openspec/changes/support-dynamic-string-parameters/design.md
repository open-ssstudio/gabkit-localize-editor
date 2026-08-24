# Design

## Inference

Inference remains ordered: case-insensitive booleans, in-range signed 32-bit integers, and finite floating-point literals are recognized first. A token that lexically looks numeric but is out of range, malformed, or non-finite remains `unknown`, preserving the warning that a likely numeric contract needs author attention. Every other non-empty placeholder sample is `string`.

This makes `{hero}` a string while keeping `{2147483648}` unknown. The parser already rejects empty placeholder names, so no empty-string inference path is needed.

## Payload and consumer

`DynamicDataType::String` serializes as lowercase `string` under the existing schema-version-1 payload. The Roslyn consumer maps it directly to the C# keyword `string`; its existing builder and TextMeshPro paths already pass typed arguments through generically and require no special formatting branch.

## Repository boundary

Lokate owns inference and payload serialization. `Game.LocalizationGenerator` lives in the GabCore submodule of the 6p10 workspace and owns payload consumption. Both sides receive focused tests. Unity verification remains external because the game repository forbids Codex from running Unity or `dotnet build`.
