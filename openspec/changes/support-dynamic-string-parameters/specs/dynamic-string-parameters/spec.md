## ADDED Requirements

### Requirement: Text placeholder inference

The system SHALL serialize ordinary textual dynamic placeholder samples as schema-version-1 `string` parameters.

#### Scenario: Text sample is inferred
- **WHEN** a marked entry contains a placeholder such as `{hero}`
- **THEN** its parameter has `dataType: "string"`
- **AND** no `dynamic_parameter_type_unknown` warning is produced for that parameter

#### Scenario: Unsupported numeric sample remains unknown
- **WHEN** a placeholder lexically represents a numeric value outside the supported `int` or finite `float` ranges
- **THEN** its parameter remains `dataType: "unknown"`
- **AND** validation reports `dynamic_parameter_type_unknown`

### Requirement: Analyzer string API generation

The configured `Game.LocalizationGenerator` consumer SHALL accept schema-version-1 `string` parameters and emit strongly typed C# APIs.

#### Scenario: String parameter is consumed
- **WHEN** the additional file contains a parameter with `dataType: "string"`
- **THEN** generated `GetText` and `SetText` methods declare the corresponding argument as C# `string`
- **AND** formatting passes the argument in its positional index

#### Scenario: Unknown parameter remains rejected
- **WHEN** the additional file contains `dataType: "unknown"`
- **THEN** the analyzer continues to report its unsupported-type diagnostic
