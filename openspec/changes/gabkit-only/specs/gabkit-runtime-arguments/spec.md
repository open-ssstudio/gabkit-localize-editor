## ADDED Requirements

### Requirement: JSON references export as runtime arguments

The system SHALL export each `[json.file.path(:FMT)]` as `{k(:SPEC)}`, numbered after the
row's own placeholders, mark the row dynamic, and describe the argument in `dynamic.json`
with `"source": "json.file.path"`, `sourceToken` equal to the current JSON value and a
`dataType` inferred from that value.

#### Scenario: Percent reference

- **WHEN** a format row reads `[json.item_const.item_1001.Chance:P]` and the value is 0.25
- **THEN** the exported cell holds `{0:P}`
- **AND** `dynamic.json` has the parameter `{ "index": 0, "sourceToken": "0.25", "dataType": "float", "source": "json.item_const.item_1001.Chance" }`

#### Scenario: After own placeholders

- **WHEN** a translator row has `{7.5:F1}` and a JSON reference
- **THEN** the placeholder is `{0:F1}` and the reference is `{1}`

#### Scenario: Same reference twice

- **WHEN** a row uses the same reference with the same format twice
- **THEN** both occurrences use one index

#### Scenario: Translation drops a reference

- **WHEN** a translation uses a JSON reference (with its format) a different number of times
  than the source
- **THEN** Validate reports `gabkit_json_argument_mismatch` for that language

#### Scenario: Argument index without a parameter

- **WHEN** a dynamic row uses `{0}` but its JSON references are numbered from 1
- **THEN** Validate reports `gabkit_dynamic_parameter_gap`

#### Scenario: Unusable value or format

- **WHEN** a reference points to null, an object, an array or a whole number outside i64, or
  has a number format on a string, or `:D`/`:O` on a decimal
- **THEN** Validate reports `gabkit_json_argument_type` or `gabkit_json_argument_spec`

#### Scenario: Missing path

- **WHEN** a reference's path is not in its JSON file
- **THEN** Validate reports `missing_json_path`

#### Scenario: Preview

- **WHEN** the preview resolves a row with a JSON reference
- **THEN** it shows the current value formatted with the preview language's number symbols

### Requirement: Number format specifiers are valid GabKit text

The system SHALL accept `{n:F<d>}`, `{n:P}`, `{n:P<d>}`, `{n:N}`, `{n:N<d>}`, `{n:D<w>}` and
`{n:O<k>}` in author placeholders and exported cells, reject any other specifier, and
require a translation to keep the source's specifier for each argument.

#### Scenario: Author placeholder

- **WHEN** a source reads `Heal {12.34:F1} HP`
- **THEN** the exported cell reads `Heal {0:F1} HP` and the parameter keeps sample `12.34`

#### Scenario: Specifier drift

- **WHEN** a translation writes `{12.5:F2}` where the source has `{12.5:F1}`
- **THEN** Validate reports one `gabkit_argument_spec_mismatch`, not a missing and an extra placeholder

#### Scenario: Bad specifier or type

- **WHEN** a cell has `{0:Q}`, or `F` on a string sample
- **THEN** Validate reports `gabkit_argument_spec` or `gabkit_argument_spec_type`

### Requirement: Locales carry number symbols

The system SHALL write `"number": {"decimal", "group", "percent"}` on each `languages.json`
locale whose language is in the built-in table, looked up by its exact lowercase code,
and SHALL omit `number` for other languages.

#### Scenario: Known language

- **WHEN** a language code is `vi-VN`
- **THEN** its locale has decimal `,`, group `.` and percent `{}%`

#### Scenario: Unknown language

- **WHEN** a language is not in the table
- **THEN** its locale has no `number` and GabKit uses its defaults
