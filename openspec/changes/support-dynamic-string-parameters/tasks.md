## 1. Lokate schema

- [x] 1.1 Add the serialized `string` dynamic data type and inference behavior.
- [x] 1.2 Add focused tests for text inference, numeric unknown preservation, warnings, and schema version 1.

## 2. Analyzer consumer

- [x] 2.1 Map schema `string` to C# `string` in `Game.LocalizationGenerator`.
- [x] 2.2 Extend generator tests for string method signatures, formatting, documentation, and unknown rejection.

## 3. Documentation

- [x] 3.1 Update Lokate and analyzer documentation with the schema-version-1 string contract.

## 4. Verification

- [x] 4.1 Run focused and full Lokate core tests plus formatting checks.
- [x] 4.2 Validate the OpenSpec change strictly and document the Unity verification limitation.
