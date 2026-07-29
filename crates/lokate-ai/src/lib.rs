use lokate_core::{AiContextPacket, AiSuggestion, AiTokenUsage, Glossary, GlossaryTerm};
use reqwest::blocking::Client;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::Duration;
use thiserror::Error;

const MAX_CONTEXT_CHARS: usize = 3500;
const MAX_REFERENCE_COUNT: usize = 12;
const MAX_REFERENCE_TEXT_CHARS: usize = 240;
const MAX_GLOSSARY_NOTES_CHARS: usize = 180;
const MAX_KNOWLEDGE_SAMPLE_COUNT: usize = 220;
const MAX_KNOWLEDGE_SAMPLE_CHARS: usize = 180;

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
    pub token_usage: Option<AiTokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiBatchDraftResponse {
    pub model: String,
    pub suggestions: Vec<OpenAiBatchSuggestion>,
    pub raw_response_id: String,
    pub token_usage: Option<AiTokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiGlossaryResponse {
    pub glossary: Glossary,
    pub token_usage: Option<AiTokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAiTextResponse {
    pub text: String,
    pub token_usage: Option<AiTokenUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiStructuredRequest {
    pub instructions: String,
    pub input: String,
    pub output_schema: Value,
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
    d: Vec<OpenAiBatchSuggestionPayload>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAiSuggestionPayload {
    t: String,
    #[serde(default)]
    n: String,
    #[serde(default)]
    g: Vec<String>,
    #[serde(default)]
    w: Vec<String>,
    #[serde(default)]
    c: f64,
    #[serde(default)]
    p: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct OpenAiBatchSuggestionPayload {
    k: String,
    l: String,
    #[serde(flatten)]
    suggestion: OpenAiSuggestionPayload,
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

impl From<OpenAiSuggestionPayload> for AiSuggestion {
    fn from(payload: OpenAiSuggestionPayload) -> Self {
        Self {
            translated_text: payload.t,
            notes: payload.n,
            glossary_terms_used: payload.g,
            warnings: payload.w,
            confidence: payload.c,
            preserved_syntax: payload.p,
        }
    }
}

impl From<OpenAiBatchSuggestionPayload> for OpenAiBatchSuggestion {
    fn from(payload: OpenAiBatchSuggestionPayload) -> Self {
        Self {
            request_key: payload.k,
            target_language: payload.l,
            suggestion: payload.suggestion.into(),
        }
    }
}

pub fn suggestion_request(context: &AiContextPacket) -> Result<AiStructuredRequest> {
    structured_request_from_body(request_body(default_model().as_str(), context))
}

pub fn batch_suggestion_request(
    contexts: &[(String, AiContextPacket)],
) -> Result<AiStructuredRequest> {
    structured_request_from_body(batch_request_body(default_model().as_str(), contexts))
}

pub fn glossary_request(
    input: &AiKnowledgeInput,
    translate_only: bool,
) -> Result<AiStructuredRequest> {
    structured_request_from_body(glossary_request_body(
        default_model().as_str(),
        input,
        translate_only,
    ))
}

pub fn game_context_request(input: &AiKnowledgeInput) -> Result<AiStructuredRequest> {
    structured_request_from_body(game_context_request_body(default_model().as_str(), input))
}

pub fn parse_suggestion_output(output: &str) -> Result<AiSuggestion> {
    let payload: OpenAiSuggestionPayload = serde_json::from_str(output)?;
    Ok(payload.into())
}

pub fn parse_batch_suggestion_output(output: &str) -> Result<Vec<OpenAiBatchSuggestion>> {
    let payload: OpenAiBatchPayload = serde_json::from_str(output)?;
    Ok(payload.d.into_iter().map(Into::into).collect())
}

pub fn parse_glossary_output(output: &str) -> Result<Glossary> {
    let payload: OpenAiGlossaryPayload = serde_json::from_str(output)?;
    Ok(glossary_payload_to_glossary(payload))
}

pub fn parse_game_context_output(output: &str) -> Result<String> {
    let payload: OpenAiGameContextPayload = serde_json::from_str(output)?;
    Ok(payload.game_context)
}

fn structured_request_from_body(body: Value) -> Result<AiStructuredRequest> {
    let instructions = body
        .pointer("/input/0/content/0/text")
        .and_then(Value::as_str)
        .ok_or_else(|| AiError::Message("AI request is missing instructions".to_string()))?
        .to_string();
    let input = body
        .pointer("/input/1/content/0/text")
        .and_then(Value::as_str)
        .ok_or_else(|| AiError::Message("AI request is missing input".to_string()))?
        .to_string();
    let output_schema = body
        .pointer("/text/format/schema")
        .cloned()
        .ok_or_else(|| AiError::Message("AI request is missing an output schema".to_string()))?;
    Ok(AiStructuredRequest {
        instructions,
        input,
        output_schema,
    })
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
    let suggestion: OpenAiSuggestionPayload = serde_json::from_str(&output_text)?;
    Ok(OpenAiDraftResponse {
        model: config.model,
        suggestion: suggestion.into(),
        raw_response_id,
        token_usage: extract_token_usage(&value, 1),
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
        suggestions: payload.d.into_iter().map(Into::into).collect(),
        raw_response_id,
        token_usage: extract_token_usage(&value, contexts.len()),
    })
}

pub fn generate_glossary_with_openai(
    config: OpenAiConfig,
    input: &AiKnowledgeInput,
) -> Result<OpenAiGlossaryResponse> {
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
    Ok(OpenAiGlossaryResponse {
        glossary: glossary_payload_to_glossary(payload),
        token_usage: extract_token_usage(&value, 1),
    })
}

pub fn translate_glossary_with_openai(
    config: OpenAiConfig,
    input: &AiKnowledgeInput,
) -> Result<OpenAiGlossaryResponse> {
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
    Ok(OpenAiGlossaryResponse {
        glossary: glossary_payload_to_glossary(payload),
        token_usage: extract_token_usage(&value, 1),
    })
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
) -> Result<OpenAiTextResponse> {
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
    Ok(OpenAiTextResponse {
        text: payload.game_context,
        token_usage: extract_token_usage(&value, 1),
    })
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

fn extract_token_usage(value: &Value, request_items: usize) -> Option<AiTokenUsage> {
    let usage = value.get("usage")?;
    let input_tokens = usage
        .get("input_tokens")
        .or_else(|| usage.get("prompt_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let output_tokens = usage
        .get("output_tokens")
        .or_else(|| usage.get("completion_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let total_tokens = usage
        .get("total_tokens")
        .and_then(Value::as_u64)
        .unwrap_or(input_tokens + output_tokens);
    let cached_tokens = usage
        .get("input_tokens_details")
        .and_then(|details| details.get("cached_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or_default();
    let reasoning_tokens = usage
        .get("output_tokens_details")
        .and_then(|details| details.get("reasoning_tokens"))
        .and_then(Value::as_u64)
        .unwrap_or_default();
    Some(AiTokenUsage {
        input_tokens,
        output_tokens,
        total_tokens,
        cached_tokens,
        reasoning_tokens,
        request_items: request_items.max(1),
    })
}

pub fn config_from_env(model: Option<String>) -> Result<OpenAiConfig> {
    let api_key = std::env::var("OPENAI_API_KEY").map_err(|_| AiError::MissingApiKey)?;
    Ok(OpenAiConfig {
        api_key,
        model: model.unwrap_or_else(default_model),
        base_url: std::env::var("OPENAI_BASE_URL").unwrap_or_else(|_| default_base_url()),
    })
}

fn truncate_chars(value: &str, max_chars: usize) -> String {
    let mut iter = value.chars();
    let truncated = iter.by_ref().take(max_chars).collect::<String>();
    if iter.next().is_some() {
        truncated + "..."
    } else {
        truncated
    }
}

fn insert_string_if_present(
    map: &mut Map<String, Value>,
    key: &str,
    value: &str,
    max_chars: usize,
) {
    let value = value.trim();
    if !value.is_empty() {
        map.insert(key.to_string(), json!(truncate_chars(value, max_chars)));
    }
}

fn compact_glossary_rows<'a>(
    terms: impl IntoIterator<Item = &'a lokate_core::AiGlossaryContext>,
) -> Vec<Value> {
    terms
        .into_iter()
        .map(|term| {
            let mut row = vec![
                json!(term.source),
                json!(term.target),
                json!(if term.locked { 1 } else { 0 }),
            ];
            let notes = term.notes.trim();
            if !notes.is_empty() {
                row.push(json!(truncate_chars(notes, MAX_GLOSSARY_NOTES_CHARS)));
            }
            row.into()
        })
        .collect()
}

fn compact_translation_prompt(context: &AiContextPacket) -> Value {
    let mut prompt = Map::new();
    prompt.insert("sl".to_string(), json!(context.source_language));
    prompt.insert("tl".to_string(), json!(context.target_language));
    prompt.insert("src".to_string(), json!(context.source_text));
    insert_string_if_present(
        &mut prompt,
        "cur",
        &context.current_target,
        MAX_REFERENCE_TEXT_CHARS,
    );
    if !context.placeholders.is_empty() {
        prompt.insert("ph".to_string(), json!(context.placeholders));
    }
    if !context.glossary.is_empty() {
        prompt.insert(
            "g".to_string(),
            json!(compact_glossary_rows(context.glossary.iter())),
        );
    }
    let refs = context
        .references
        .iter()
        .take(MAX_REFERENCE_COUNT)
        .map(|reference| {
            json!([
                format!("{}#{}", reference.table, reference.key),
                truncate_chars(&reference.source_text, MAX_REFERENCE_TEXT_CHARS),
                truncate_chars(&reference.target_text, MAX_REFERENCE_TEXT_CHARS)
            ])
        })
        .collect::<Vec<_>>();
    if !refs.is_empty() {
        prompt.insert("r".to_string(), json!(refs));
    }
    insert_string_if_present(&mut prompt, "ctx", &context.game_context, MAX_CONTEXT_CHARS);
    Value::Object(prompt)
}

fn compact_batch_glossary(contexts: &[(String, AiContextPacket)]) -> Vec<Value> {
    let mut rows = BTreeMap::new();
    for (_, context) in contexts {
        for row in compact_glossary_rows(context.glossary.iter()) {
            let key = row.to_string();
            rows.entry(key).or_insert(row);
        }
    }
    rows.into_values().collect()
}

fn compact_knowledge_glossary(glossary: &Glossary) -> Vec<Value> {
    glossary
        .terms
        .iter()
        .filter(|term| !term.source.trim().is_empty())
        .map(|term| {
            let mut row = vec![json!(term.source)];
            let translations = term
                .translations
                .iter()
                .filter(|(_, value)| !value.trim().is_empty())
                .map(|(language, value)| json!([language_short_code(language), value]))
                .collect::<Vec<_>>();
            row.push(json!(translations));
            let meaning = term.meaning.trim();
            if !meaning.is_empty() {
                row.push(json!(truncate_chars(meaning, MAX_GLOSSARY_NOTES_CHARS)));
            } else {
                row.push(Value::Null);
            }
            let notes = term.notes.trim();
            if !notes.is_empty() {
                row.push(json!(truncate_chars(notes, MAX_GLOSSARY_NOTES_CHARS)));
            } else {
                row.push(Value::Null);
            }
            if term.locked {
                row.push(json!(1));
            } else {
                while matches!(row.last(), Some(Value::Null)) {
                    row.pop();
                }
            }
            row.into()
        })
        .collect()
}

fn language_short_code(language: &str) -> String {
    let Some(close) = language.rfind(')') else {
        return language.to_string();
    };
    let Some(open) = language[..close].rfind('(') else {
        return language.to_string();
    };
    language[open + 1..close].trim().to_string()
}

fn compact_source_samples(samples: &[AiSourceSample], include_samples: bool) -> Vec<Value> {
    if !include_samples {
        return Vec::new();
    }
    samples
        .iter()
        .take(MAX_KNOWLEDGE_SAMPLE_COUNT)
        .filter(|sample| !sample.source_text.trim().is_empty())
        .map(|sample| {
            json!([
                sample.table,
                sample.key,
                truncate_chars(&sample.source_text, MAX_KNOWLEDGE_SAMPLE_CHARS)
            ])
        })
        .collect()
}

fn compact_suggestion_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "t": { "type": "string" },
            "n": { "type": "string" },
            "g": { "type": "array", "items": { "type": "string" } },
            "w": { "type": "array", "items": { "type": "string" } },
            "c": { "type": "number", "minimum": 0, "maximum": 1 },
            "p": { "type": "array", "items": { "type": "string" } }
        },
        "required": ["t", "n", "g", "w", "c", "p"]
    })
}

fn batch_request_body(model: &str, contexts: &[(String, AiContextPacket)]) -> Value {
    let stable_rules = "You are a senior game translator, not a literal MT engine. Localize each req naturally for l while preserving exact mechanics, numbers, placeholders, bracket refs, JSON refs, style/sprite tags, and format expressions. Use c only as previous/current translation context; rewrite it if s changed. Input: sl source language, ctx project guidance, g glossary rows [source,target,locked,notes?], req rows {k request id,l target language,s source,c current target?}. Return exactly one d item per req item; keep k/l unchanged. Output compact schema: t translation, n brief note, g terms used, w warnings, p preserved syntax, c confidence. Confidence c must be 0.60-0.99 for usable drafts, lower only when source/context is ambiguous or impossible.";
    let shared_context = contexts
        .first()
        .map(|(_, context)| truncate_chars(&context.game_context, MAX_CONTEXT_CHARS))
        .unwrap_or_default();
    let source_language = contexts
        .first()
        .map(|(_, context)| context.source_language.clone())
        .unwrap_or_default();
    let req = contexts
        .iter()
        .map(|(request_key, context)| {
            let mut row = Map::new();
            row.insert("k".to_string(), json!(request_key));
            row.insert("l".to_string(), json!(context.target_language));
            row.insert("s".to_string(), json!(context.source_text));
            insert_string_if_present(
                &mut row,
                "c",
                &context.current_target,
                MAX_REFERENCE_TEXT_CHARS,
            );
            Value::Object(row)
        })
        .collect::<Vec<_>>();
    let mut prompt = Map::new();
    prompt.insert("sl".to_string(), json!(source_language));
    insert_string_if_present(&mut prompt, "ctx", &shared_context, MAX_CONTEXT_CHARS);
    let glossary = compact_batch_glossary(contexts);
    if !glossary.is_empty() {
        prompt.insert("g".to_string(), json!(glossary));
    }
    prompt.insert("req".to_string(), json!(req));
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": stable_rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": Value::Object(prompt).to_string() }]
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
                        "d": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "additionalProperties": false,
                                "properties": {
                                    "k": { "type": "string" },
                                    "l": { "type": "string" },
                                    "t": { "type": "string" },
                                    "n": { "type": "string" },
                                    "g": { "type": "array", "items": { "type": "string" } },
                                    "w": { "type": "array", "items": { "type": "string" } },
                                    "c": { "type": "number", "minimum": 0, "maximum": 1 },
                                    "p": { "type": "array", "items": { "type": "string" } }
                                },
                                "required": ["k", "l", "t", "n", "g", "w", "c", "p"]
                            }
                        }
                    },
                    "required": ["d"]
                }
            },
            "verbosity": "low"
        }
    })
}

fn glossary_request_body(model: &str, input: &AiKnowledgeInput, translate_only: bool) -> Value {
    let rules = if translate_only {
        "Fill missing glossary translations. Input keys: sl source language, tls target languages, ctx context, gl rows [source,translations,meaning?,notes?,locked?]. Translation pairs use short language codes. Preserve source/meaning/notes/locked and non-empty translations unless invalid. Return schema JSON only with full target language names."
    } else {
        "Build a concise game localization glossary. Input keys: sl source language, tls target languages, ctx context, gl existing rows [source,translations,meaning?,notes?,locked?], s samples [table,key,text]. Prefer recurring nouns, names, stats, resources, UI/gameplay terms, abilities, statuses. Return schema JSON only with full target language names."
    };
    let mut prompt = Map::new();
    prompt.insert("sl".to_string(), json!(input.source_language));
    prompt.insert("tls".to_string(), json!(input.target_languages));
    insert_string_if_present(
        &mut prompt,
        "ctx",
        &input.existing_game_context,
        MAX_CONTEXT_CHARS,
    );
    let glossary = compact_knowledge_glossary(&input.existing_glossary);
    if !glossary.is_empty() {
        prompt.insert("gl".to_string(), json!(glossary));
    }
    let samples = compact_source_samples(&input.samples, !translate_only);
    if !samples.is_empty() {
        prompt.insert("s".to_string(), json!(samples));
    }
    prompt.insert(
        "m".to_string(),
        json!(if translate_only {
            "translate"
        } else {
            "create"
        }),
    );
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": Value::Object(prompt).to_string() }]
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
    let rules = "Infer concise game localization guidance from compact data. Input keys: sl source language, tls target languages, ctx existing context, gl glossary rows [source,translations,meaning?,notes?,locked?], s source samples [table,key,text]. Extract genre hints, combat/stat terms, UI voice, syntax preservation rules, tone, and naming conventions. Return markdown only in game_context. Do not invent unsupported proper nouns.";
    let mut prompt = Map::new();
    prompt.insert("sl".to_string(), json!(input.source_language));
    prompt.insert("tls".to_string(), json!(input.target_languages));
    insert_string_if_present(
        &mut prompt,
        "ctx",
        &input.existing_game_context,
        MAX_CONTEXT_CHARS,
    );
    let glossary = compact_knowledge_glossary(&input.existing_glossary);
    if !glossary.is_empty() {
        prompt.insert("gl".to_string(), json!(glossary));
    }
    let samples = compact_source_samples(&input.samples, true);
    if !samples.is_empty() {
        prompt.insert("s".to_string(), json!(samples));
    }
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": Value::Object(prompt).to_string() }]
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
    let stable_rules = "You are a senior game translator, not a literal MT engine. Localize src naturally for tl while preserving exact mechanics, numbers, placeholders, bracket refs, JSON refs, style/sprite tags, and format expressions. Use cur as previous/current translation context; rewrite it if src changed. Input keys: sl source language, tl target language, src source, cur current target, ph placeholders, g glossary rows [source,target,locked,notes?], r refs [id,source,target], ctx context. Output compact schema: t translation, n brief note, g terms used, w warnings, p preserved syntax, c confidence. Confidence c must be 0.60-0.99 for usable drafts, lower only when source/context is ambiguous or impossible.";
    json!({
        "model": model,
        "input": [
            {
                "role": "system",
                "content": [{ "type": "input_text", "text": stable_rules }]
            },
            {
                "role": "user",
                "content": [{ "type": "input_text", "text": compact_translation_prompt(context).to_string() }]
            }
        ],
        "text": {
            "format": {
                "type": "json_schema",
                "name": "lokate_translation_draft",
                "strict": true,
                "schema": compact_suggestion_schema()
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
        assert_eq!(
            body["text"]["format"]["schema"]["required"][0].as_str(),
            Some("t")
        );
        let text = body["input"][1]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("\"src\""));
        assert!(!text.contains("Source language"));
        assert!(!text.contains("translated_text"));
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
        assert_eq!(
            body["text"]["format"]["schema"]["required"][0].as_str(),
            Some("d")
        );
        let text = body["input"][1]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("\"req\""));
        assert!(text.contains("\"k\""));
        assert!(text.contains("\"l\""));
        assert!(text.contains("\"s\""));
        assert!(!text.contains("\"o\""));
        assert!(!text.contains("request_key"));
        assert!(!text.contains("out_date_loc"));
        assert!(!text.contains("\"table\""));
        assert!(!text.contains("\"key\""));
        assert!(!text.contains("\"id\""));
    }

    #[test]
    fn subscription_request_reuses_api_prompt_and_schema() {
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
        let request = suggestion_request(&context).unwrap();
        assert!(request.instructions.contains("senior game translator"));
        assert!(request.input.contains("\"src\""));
        assert_eq!(request.output_schema["required"][0].as_str(), Some("t"));
    }

    #[test]
    fn subscription_output_parser_maps_compact_suggestion() {
        let suggestion = parse_suggestion_output(
            r#"{"t":"Bonjour","n":"Greeting","g":[],"w":[],"c":0.9,"p":[]}"#,
        )
        .unwrap();
        assert_eq!(suggestion.translated_text, "Bonjour");
        assert_eq!(suggestion.notes, "Greeting");
        assert_eq!(suggestion.confidence, 0.9);
    }
}
