//! The `dynamic.json` schema GabKit's baker reads: per-key runtime arguments with a type.
//! `gabkit` builds it from the rows it exports.

use crate::workspace::WorkspaceError;
use serde::{Deserialize, Serialize};

pub const DYNAMIC_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicLocalizationSchema {
    pub schema_version: u32,
    /// The language code of the source texts, as in `languages.json`.
    pub source_language: String,
    pub tables: Vec<DynamicTableSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicTableSchema {
    pub key: String,
    pub source: String,
    pub output: String,
    pub entries: Vec<DynamicEntrySchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicEntrySchema {
    pub key: String,
    pub value: String,
    pub params: Vec<DynamicParameterSchema>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DynamicParameterSchema {
    pub index: usize,
    /// The sample the author wrote (`10.0`), or the current JSON value of a data argument.
    pub source_token: String,
    pub data_type: DynamicDataType,
    /// `json.file.path` of the game data that feeds this argument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DynamicDataType {
    Int,
    Float,
    Bool,
    String,
    Unknown,
}

pub fn serialize_dynamic_schema(
    schema: &DynamicLocalizationSchema,
) -> Result<Vec<u8>, WorkspaceError> {
    let mut bytes = serde_json::to_vec_pretty(schema)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// The type of a placeholder sample: whole 64-bit numbers are `int`, other finite numbers are
/// `float`, `true`/`false` are `bool`, other text is `string`, and numeric-looking text that
/// does not parse is `unknown`.
pub(crate) fn infer_data_type(sample: &str) -> DynamicDataType {
    if sample.eq_ignore_ascii_case("true") || sample.eq_ignore_ascii_case("false") {
        return DynamicDataType::Bool;
    }
    if is_integer_literal(sample) {
        return if sample.parse::<i64>().is_ok() {
            DynamicDataType::Int
        } else {
            DynamicDataType::Unknown
        };
    }
    if looks_like_numeric_sample(sample) {
        if let Ok(value) = sample.parse::<f64>() {
            if value.is_finite() {
                return DynamicDataType::Float;
            }
        }
        return DynamicDataType::Unknown;
    }
    DynamicDataType::String
}

fn looks_like_numeric_sample(sample: &str) -> bool {
    sample
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_digit() || matches!(character, '+' | '-' | '.'))
        || matches!(
            sample.to_ascii_lowercase().as_str(),
            "nan" | "inf" | "infinity"
        )
}

fn is_integer_literal(sample: &str) -> bool {
    let digits = sample
        .strip_prefix('+')
        .or_else(|| sample.strip_prefix('-'))
        .unwrap_or(sample);
    !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_types() {
        assert_eq!(infer_data_type("-3"), DynamicDataType::Int);
        assert_eq!(infer_data_type("+3"), DynamicDataType::Int);
        assert_eq!(infer_data_type("10.0"), DynamicDataType::Float);
        assert_eq!(infer_data_type("1e3"), DynamicDataType::Float);
        assert_eq!(infer_data_type("TRUE"), DynamicDataType::Bool);
        assert_eq!(infer_data_type("2147483648"), DynamicDataType::Int);
        assert_eq!(infer_data_type("9223372036854775807"), DynamicDataType::Int);
        assert_eq!(
            infer_data_type("9223372036854775808"),
            DynamicDataType::Unknown
        );
        assert_eq!(infer_data_type("NaN"), DynamicDataType::Unknown);
        assert_eq!(infer_data_type("damage"), DynamicDataType::String);
        assert_eq!(infer_data_type("hero_name"), DynamicDataType::String);
    }

    #[test]
    fn a_json_source_is_serialized_only_when_present() {
        let schema = DynamicLocalizationSchema {
            schema_version: 1,
            source_language: "en".to_string(),
            tables: vec![DynamicTableSchema {
                key: "ui".to_string(),
                source: "t.csv".to_string(),
                output: "UI.csv".to_string(),
                entries: vec![DynamicEntrySchema {
                    key: "k".to_string(),
                    value: "{0} {1}".to_string(),
                    params: vec![
                        DynamicParameterSchema {
                            index: 0,
                            source_token: "3".to_string(),
                            data_type: DynamicDataType::Int,
                            source: None,
                        },
                        DynamicParameterSchema {
                            index: 1,
                            source_token: "0.5".to_string(),
                            data_type: DynamicDataType::Float,
                            source: Some("json.a.b".to_string()),
                        },
                    ],
                }],
            }],
        };
        let value = serde_json::to_value(&schema).unwrap();
        let params = &value["tables"][0]["entries"][0]["params"];
        assert!(params[0].get("source").is_none());
        assert_eq!(params[1]["source"], "json.a.b");
        assert_eq!(params[1]["dataType"], "float");
    }
}
