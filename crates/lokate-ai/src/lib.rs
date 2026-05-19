use lokate_core::{ai_prompt_text, AiContextPacket, AiSuggestion, Glossary, GlossaryTerm};
use reqwest::blocking::Client;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("OPENAI_API_KEY is not set")]
    MissingApiKey,
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, AiError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiConfig {
    pub api_key: String,
    #[serde(default = "default_model")]
    pub model: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiDraftResponse {
    pub model: String,
    pub suggestion: AiSuggestion,
    pub raw_response_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiBatchDraftResponse {
    pub model: String,
    pub suggestions: Vec<OpenAiBatchSuggestion>,
    pub raw_response_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiBatchSuggestion {
    pub request_key: String,
    pub target_language: String,
    #[serde(flatten)]
    pub suggestion: AiSuggestion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAiBatchPayload {
    drafts: Vec<OpenAiBatchSuggestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiKnowledgeInput {
    pub source_language: String,
    pub target_languages: Vec<String>,
    #[serde(default)]
    pub existing_game_context: String,
    #[serde(default)]
    pub existing_glossary: Glossary,
    pub samples: Vec<AiSourceSample>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSourceSample {
    pub table: String,
    pub key: String,
    pub source_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAiGlossaryPayload {
    terms: Vec<OpenAiGlossaryTerm>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAiGlossaryTerm {
    source: String,
    meaning: String,
    notes: String,
    locked: bool,
    translations: Vec<OpenAiGlossaryTranslation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAiGlossaryTranslation {
    language: String,
    value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAiGameContextPayload {
    game_context: String,
}

pub fn suggest_with_openai(
    config: OpenAiConfig,
    context: &AiContextPacket,
) -> Result<OpenAiDraftResponse> {
    let client = Client::builder().timeout(Duration::from_secs(90)).build()?;
    let value = post_responses_json(
        &client,
        &config,
        request_body(&config.model, context),
        Duration::from_secs(90),
    )?;
    let raw_response_id = value
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let output_text = extract_output_text(&value).ok_or_else(|| {
        AiError::Message("OpenAI response did not include output text".to_string())
    })?;
    let suggestion: AiSuggestion = serde_json::from_str(&output_text)?;
    Ok(OpenAiDraftResponse {
        model: config.model,
        suggestion,
        raw_response_id,
    })
}

pub fn suggest_batch_with_openai(
    config: OpenAiConfig,
    contexts: &[(String, AiContextPacket)],
) -> Result<OpenAiBatchDraftResponse> {
    if contexts.is_empty() {
        return Err(AiError::Message(
            "batch must include at least one cell".to_string(),
        ));
    }
    let client = Client::builder()
        .timeout(Duration::from_secs(180))
        .build()?;
    let value = post_responses_json(
        &client,
        &config,
        batch_request_body(&config.model, contexts),
        Duration::from_secs(180),
    )?;
    let raw_response_id = value
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let output_text = extract_output_text(&value).ok_or_else(|| {
        AiError::Message("OpenAI response did not include output text".to_string())
    })?;
    let payload: OpenAiBatchPayload = serde_json::from_str(&output_text)?;
    Ok(OpenAiBatchDraftResponse {
        model: config.model,
        suggestions: payload.drafts,
        raw_response_id,
    })
}

pub fn generate_glossary_with_openai(
    config: OpenAiConfig,
    input: &AiKnowledgeInput,
) -> Result<Glossary> {
    let client = Client::builder()
        .timeout(Duration::from_secs(180))
        .build()?;
    let value = post_responses_json(
        &client,
        &config,
        glossary_request_body(&config.model, input, false),
        Duration::from_secs(180),
    )?;
    let output_text = extract_output_text(&value).ok_or_else(|| {
        AiError::Message("OpenAI response did not include output text".to_string())
    })?;
    let payload: OpenAiGlossaryPayload = serde_json::from_str(&output_text)?;
    Ok(glossary_payload_to_glossary(payload))
}

pub fn translate_glossary_with_openai(
    config: OpenAiConfig,
    input: &AiKnowledgeInput,
) -> Result<Glossary> {
    let client = Client::builder()
        .timeout(Duration::from_secs(180))
        .build()?;
    let value = post_responses_json(
        &client,
        &config,
        glossary_request_body(&config.model, input, true),
        Duration::from_secs(180),
    )?;
    let output_text = extract_output_text(&value).ok_or_else(|| {
        AiError::Message("OpenAI response did not include output text".to_string())
    })?;
    let payload: OpenAiGlossaryPayload = serde_json::from_str(&output_text)?;
    Ok(glossary_payload_to_glossary(payload))
}

fn glossary_payload_to_glossary(payload: OpenAiGlossaryPayload) -> Glossary {
    Glossary {
        terms: payload
            .terms
            .into_iter()
            .map(|term| GlossaryTerm {
                source: term.source,
                meaning: term.meaning,
                notes: term.notes,
                locked: term.locked,
                translations: term
                    .translations
                    .into_iter()
                    .filter(|translation| !translation.language.trim().is_empty())
                    .map(|translation| (translation.language, translation.value))
                    .collect(),
            })
            .collect(),
    }
}

pub fn generate_game_context_with_openai(
    config: OpenAiConfig,
    input: &AiKnowledgeInput,
) -> Result<String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(120))
        .build()?;
    let value = post_responses_json(
        &client,
        &config,
        game_context_request_body(&config.model, input),
        Duration::from_secs(120),
    )?;
    let output_text = extract_output_text(&value).ok_or_else(|| {
        AiError::Message("OpenAI response did not include output text".to_string())
    })?;
    let payload: OpenAiGameContextPayload = serde_json::from_str(&output_text)?;
    Ok(payload.game_context)
}

fn post_responses_json(
    client: &Client,
    config: &OpenAiConfig,
    body: Value,
    timeout: Duration,
) -> Result<Value> {
    let url = format!("{}/responses", config.base_url.trim_end_matches('/'));
    let response = client
        .post(&url)
        .bearer_auth(&config.api_key)
        .timeout(timeout)
        .json(&body)
        .send()?;
    if response.status().is_success() {
        return Ok(response.json()?);
    }
    let status = response.status();
    let body_text = response.text().unwrap_or_default();
    if status == StatusCode::TOO_MANY_REQUESTS {
        return Err(AiError::Message(format!(
            "OpenAI rate limit reached (429). No automatic retry was attempted. Reduce the number of cells or wait before trying again. Response: {}",
            compact_error_body(&body_text)
        )));
    }
    Err(AiError::Message(format!(
        "OpenAI request failed with HTTP {status}. Response: {}",
        compact_error_body(&body_text)
    )))
}

fn compact_error_body(body: &str) -> String {
    let body = body.trim();
    if body.len() > 500 {
        format!("{}...", &body[..500])
    } else {
        body.to_string()
    }
}

pub fn config_from_env(model: Option<String>) -> Result<OpenAiConfig> {
    let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| AiError::MissingApiKey)?;
    Ok(OpenAiConfig {
        api_key,
        model: model.unwrap_or_else(default_model),
        base_url: std::env::var("OPENAI_BASE_URL").unwrap_or_else(|_| default_base_url()),
    })
}

fn batch_request_body(model: &str, contexts: &[(String, AiContextPacket)]) -> Value {
    let stable_rules = "You are a professional game localization assistant. Return only the requested JSON object. Use the workspace context for tone and terminology. Each draft must keep the same request_key and target_language it was given.";
    let shared_context = contexts
        .first()
        .map(|(_, context)| context.game_context.clone())
        .unwrap_or_default();
    let source_language = contexts
        .first()
        .map(|(_, context)| context.source_language.clone())
        .unwrap_or_default();
    let glossary = contexts
        .first()
        .map(|(_, context)| context.glossary.clone())
        .unwrap_or_default();
    let mut grouped: BTreeMap<String, (String, Vec<Value>)> = BTreeMap::new();
    for (request_key, context) in contexts {
        let entry = grouped
            .entry(request_key.clone())
            .or_insert_with(|| (context.source_text.clone(), Vec::new()));
        entry.1.push(json!({
            "target_language": context.target_language,
            "current_value": context.current_target
        }));
    }
    let request_keys = grouped
        .into_iter()
        .map(|(request_key, (source_text, out_date_loc))| {
            json!({
                "request_key": request_key,
                "source_text": source_text,
                "out_date_loc": out_date_loc
            })
        })
        .collect::<Vec<_>>();
    let prompt = json!({
        "workspace_context": {
            "source_language": source_language,
            "game_context": shared_context,
            "glossary": glossary
        },
        "request_keys": request_keys
    });
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": stable_rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": prompt.to_string() }]
            }
        ],
        "text": {
            "format": {
                "type": "json_schema",
                "name": "lokate_translation_draft_batch",
                "strict": true,
                "schema": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "drafts": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "additionalProperties": false,
                                "properties": {
                                    "request_key": { "type": "string" },
                                    "target_language": { "type": "string" },
                                    "translated_text": { "type": "string" },
                                    "notes": { "type": "string" },
                                    "glossary_terms_used": {
                                        "type": "array",
                                        "items": { "type": "string" }
                                    },
                                    "warnings": {
                                        "type": "array",
                                        "items": { "type": "string" }
                                    },
                                    "confidence": {
                                        "type": "number",
                                        "minimum": 0,
                                        "maximum": 1
                                    },
                                    "preserved_syntax": {
                                        "type": "array",
                                        "items": { "type": "string" }
                                    }
                                },
                                "required": [
                                    "request_key",
                                    "target_language",
                                    "translated_text",
                                    "notes",
                                    "glossary_terms_used",
                                    "warnings",
                                    "confidence",
                                    "preserved_syntax"
                                ]
                            }
                        }
                    },
                    "required": ["drafts"]
                }
            },
            "verbosity": "low"
        }
    })
}

fn glossary_request_body(model: &str, input: &AiKnowledgeInput, translate_only: bool) -> Value {
    let rules = if translate_only {
        "You are a professional game localization terminology assistant. Fill missing glossary translations for the target languages. Preserve existing source terms, meanings, notes, locked flags, and existing non-empty translations unless clearly invalid. Return only JSON."
    } else {
        "You are a professional game localization terminology assistant. Build a concise glossary from source strings. Prefer recurring game nouns, character names, stats, resources, UI/gameplay terms, abilities, status names, and terms that must stay consistent. Return only JSON."
    };
    let prompt = json!({
        "source_language": input.source_language,
        "target_languages": input.target_languages,
        "existing_game_context": input.existing_game_context,
        "existing_glossary": input.existing_glossary,
        "source_samples": input.samples,
        "mode": if translate_only { "translate_existing_glossary" } else { "create_or_expand_glossary" }
    });
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": prompt.to_string() }]
            }
        ],
        "text": {
            "format": {
                "type": "json_schema",
                "name": "lokate_glossary_terms",
                "strict": true,
                "schema": glossary_schema()
            },
            "verbosity": "low"
        }
    })
}

fn game_context_request_body(model: &str, input: &AiKnowledgeInput) -> Value {
    let rules = "You are a professional game localization producer. Infer concise localization guidance from source strings and existing context. Return a markdown game context that helps translators and AI preserve tone, setting, UI voice, mechanics, terminology, and formatting rules. Do not invent proper nouns that are not supported by samples.";
    let prompt = json!({
        "source_language": input.source_language,
        "target_languages": input.target_languages,
        "existing_game_context": input.existing_game_context,
        "existing_glossary": input.existing_glossary,
        "source_samples": input.samples
    });
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": prompt.to_string() }]
            }
        ],
        "text": {
            "format": {
                "type": "json_schema",
                "name": "lokate_game_context",
                "strict": true,
                "schema": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "game_context": { "type": "string" }
                    },
                    "required": ["game_context"]
                }
            },
            "verbosity": "low"
        }
    })
}

fn glossary_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "terms": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "source": { "type": "string" },
                        "meaning": { "type": "string" },
                        "notes": { "type": "string" },
                        "locked": { "type": "boolean" },
                        "translations": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "additionalProperties": false,
                                "properties": {
                                    "language": { "type": "string" },
                                    "value": { "type": "string" }
                                },
                                "required": ["language", "value"]
                            }
                        }
                    },
                    "required": ["source", "meaning", "notes", "locked", "translations"]
                }
            }
        },
        "required": ["terms"]
    })
}

fn request_body(model: &str, context: &AiContextPacket) -> Value {
    let stable_rules = "You are a professional game localization assistant. Preserve gameplay meaning, tone, placeholders, references, style tags, sprite tags, and format expressions. Return only the requested JSON object.";
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": stable_rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": ai_prompt_text(context) }]
            }
        ],
        "text": {
            "format": {
                "type": "json_schema",
                "name": "lokate_translation_draft",
                "strict": true,
                "schema": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "translated_text": { "type": "string" },
                        "notes": { "type": "string" },
                        "glossary_terms_used": {
                            "type": "array",
                            "items": { "type": "string" }
                        },
                        "warnings": {
                            "type": "array",
                            "items": { "type": "string" }
                        },
                        "confidence": {
                            "type": "number",
                            "minimum": 0,
                            "maximum": 1
                        },
                        "preserved_syntax": {
                            "type": "array",
                            "items": { "type": "string" }
                        }
                    },
                    "required": [
                        "translated_text",
                        "notes",
                        "glossary_terms_used",
                        "warnings",
                        "confidence",
                        "preserved_syntax"
                    ]
                }
            },
            "verbosity": "low"
        }
    })
}

fn extract_output_text(value: &Value) -> Option<String> {
    if let Some(text) = value.get("output_text").and_then(Value::as_str) {
        return Some(text.to_string());
    }
    let output = value.get("output")?.as_array()?;
    for item in output {
        for content in item
            .get("content")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(text) = content.get("text").and_then(Value::as_str) {
                return Some(text.to_string());
            }
        }
    }
    None
}

fn default_model() -> String {
    "gpt-5.4-mini".to_string()
}

fn default_base_url() -> String {
    "https://api.openai.com/v1".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lokate_core::AiContextPacket;

    #[test]
    fn extracts_nested_output_text() {
        let value = json!({
            "id": "resp_1",
            "output": [{
                "content": [{
                    "type": "output_text",
                    "text": "{\"translated_text\":\"Bonjour\",\"notes\":\"\",\"glossary_terms_used\":[],\"warnings\":[],\"confidence\":0.8,\"preserved_syntax\":[]}"
                }]
            }]
        });
        assert!(extract_output_text(&value).unwrap().contains("Bonjour"));
    }

    #[test]
    fn request_uses_structured_outputs() {
        let context = AiContextPacket {
            table: "ui".to_string(),
            key: "hello".to_string(),
            id: "1".to_string(),
            entry_uid: "ui#id:1".to_string(),
            source_language: "English(en)".to_string(),
            target_language: "French(fr)".to_string(),
            source_text: "Hello".to_string(),
            current_target: String::new(),
            source_revision: "rev".to_string(),
            syntax_tokens: vec![],
            placeholders: vec![],
            glossary: vec![],
            game_context: String::new(),
            context_files: vec![],
            references: vec![],
        };
        let body = request_body("gpt-5.4-mini", &context);
        assert_eq!(body["text"]["format"]["type"].as_str(), Some("json_schema"));
    }

    #[test]
    fn glossary_schema_uses_strict_translation_entries() {
        let schema = glossary_schema();
        let translations = &schema["properties"]["terms"]["items"]["properties"]["translations"];
        assert_eq!(translations["type"].as_str(), Some("array"));
        assert_eq!(
            translations["items"]["additionalProperties"].as_bool(),
            Some(false)
        );
        assert_eq!(
            translations["items"]["required"].as_array().unwrap(),
            &vec![json!("language"), json!("value")]
        );
    }

    #[test]
    fn glossary_payload_converts_translation_entries_to_map() {
        let glossary = glossary_payload_to_glossary(OpenAiGlossaryPayload {
            terms: vec![OpenAiGlossaryTerm {
                source: "HP".to_string(),
                meaning: "Health points".to_string(),
                notes: "Keep short".to_string(),
                locked: true,
                translations: vec![
                    OpenAiGlossaryTranslation {
                        language: "Vietnamese(vi)".to_string(),
                        value: "Mau".to_string(),
                    },
                    OpenAiGlossaryTranslation {
                        language: String::new(),
                        value: "ignored".to_string(),
                    },
                ],
            }],
        });
        assert_eq!(glossary.terms.len(), 1);
        assert_eq!(
            glossary.terms[0].translations.get("Vietnamese(vi)"),
            Some(&"Mau".to_string())
        );
        assert!(!glossary.terms[0].translations.contains_key(""));
    }

    #[test]
    fn batch_request_uses_compact_items_and_schema() {
        let context = AiContextPacket {
            table: "ui".to_string(),
            key: "hello".to_string(),
            id: "1".to_string(),
            entry_uid: "ui#id:1".to_string(),
            source_language: "English(en)".to_string(),
            target_language: "French(fr)".to_string(),
            source_text: "Hello".to_string(),
            current_target: String::new(),
            source_revision: "rev".to_string(),
            syntax_tokens: vec![],
            placeholders: vec![],
            glossary: vec![],
            game_context: "Puzzle game".to_string(),
            context_files: vec![],
            references: vec![],
        };
        let body = batch_request_body("gpt-5.4-mini", &[("0".to_string(), context)]);
        assert_eq!(
            body["text"]["format"]["name"].as_str(),
            Some("lokate_translation_draft_batch")
        );
        let text = body["input"][1]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("request_key"));
        assert!(text.contains("out_date_loc"));
        assert!(!text.contains("\"table\""));
        assert!(!text.contains("\"key\""));
        assert!(!text.contains("\"id\""));
    }
}
