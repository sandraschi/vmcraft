//! LLM chat for the dashboard: Ollama, LM Studio, and clouds over one API.
//!
//! One code path serves Ollama (`:11434`), LM Studio (`:1234`), and every
//! OpenAI-compatible cloud (`POST {base}/chat/completions`) - they all speak
//! the same shape. Anthropic rides a second, native path (`/v1/messages`,
//! `x-api-key`). Non-streaming responses only (robust first; SSE later).
//! Provider/base/model persist in the UI; API keys never persist - explicit
//! arg → `LLM_API_KEY` → `OPENAI_API_KEY`/`ANTHROPIC_API_KEY` per kind.
use crate::creds::{classify_vendor_error, with_timeout_secs};
use crate::error::DeviceError;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Ollama,
    LmStudio,
    Gemini,
    OpenAi,
    OpenRouter,
    Groq,
    Anthropic,
    Custom,
}

impl Provider {
    pub const ALL: [Self; 8] = [
        Self::Ollama,
        Self::LmStudio,
        Self::Gemini,
        Self::OpenAi,
        Self::OpenRouter,
        Self::Groq,
        Self::Anthropic,
        Self::Custom,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Ollama => "ollama",
            Self::LmStudio => "lmstudio",
            Self::Gemini => "gemini",
            Self::OpenAi => "openai",
            Self::OpenRouter => "openrouter",
            Self::Groq => "groq",
            Self::Anthropic => "anthropic",
            Self::Custom => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ollama => "Ollama (local)",
            Self::LmStudio => "LM Studio (local)",
            Self::Gemini => "Google Gemini (cloud)",
            Self::OpenAi => "OpenAI (cloud)",
            Self::OpenRouter => "OpenRouter (cloud)",
            Self::Groq => "Groq (cloud)",
            Self::Anthropic => "Anthropic (cloud)",
            Self::Custom => "Custom OpenAI-Compat",
        }
    }

    pub fn is_cloud(self) -> bool {
        matches!(
            self,
            Self::Gemini | Self::OpenAi | Self::OpenRouter | Self::Groq | Self::Anthropic
        )
    }

    pub fn parse(raw: &str) -> Result<Self, DeviceError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "ollama" | "local" => Ok(Self::Ollama),
            "lmstudio" | "lm-studio" | "lm_studio" | "lms" => Ok(Self::LmStudio),
            "gemini" | "google" => Ok(Self::Gemini),
            "openai" | "gpt" | "cloud" => Ok(Self::OpenAi),
            "openrouter" => Ok(Self::OpenRouter),
            "groq" => Ok(Self::Groq),
            "anthropic" | "claude" => Ok(Self::Anthropic),
            "custom" | "compatible" | "openai-compatible" | "vllm" | "compat" => Ok(Self::Custom),
            _ => Err(DeviceError::InvalidInput(format!(
                "unknown LLM provider '{raw}': expected ollama|lmstudio|gemini|openai|openrouter|groq|anthropic|custom"
            ))),
        }
    }

    pub fn default_base(&self) -> &'static str {
        match self {
            Self::Ollama => "http://127.0.0.1:11434",
            Self::LmStudio => "http://127.0.0.1:1234/v1",
            Self::Gemini => "https://generativelanguage.googleapis.com",
            Self::OpenAi => "https://api.openai.com/v1",
            Self::OpenRouter => "https://openrouter.ai/api/v1",
            Self::Groq => "https://api.groq.com/openai/v1",
            Self::Anthropic => "https://api.anthropic.com",
            Self::Custom => "",
        }
    }

    pub fn default_model(&self) -> &'static str {
        match self {
            Self::Ollama => "gemma4:12b",
            Self::LmStudio => "local-model",
            Self::Gemini => "gemini-2.5-flash",
            Self::OpenAi => "gpt-4o-mini",
            Self::OpenRouter => "google/gemini-2.5-flash",
            Self::Groq => "llama-3.3-70b-versatile",
            Self::Anthropic => "claude-sonnet-4-20250514",
            Self::Custom => "",
        }
    }

    pub fn env_key_name(self) -> Option<&'static str> {
        match self {
            Self::Gemini => Some("GEMINI_API_KEY"),
            Self::OpenAi => Some("OPENAI_API_KEY"),
            Self::OpenRouter => Some("OPENROUTER_API_KEY"),
            Self::Groq => Some("GROQ_API_KEY"),
            Self::Anthropic => Some("ANTHROPIC_API_KEY"),
            Self::Custom => Some("CUSTOM_API_KEY"),
            Self::Ollama | Self::LmStudio => None,
        }
    }
}

/// Persisted LLM & Chat preferences (`%LOCALAPPDATA%\<app>\llm_settings.json`).
/// Per CRAFT_SKILLS_AND_CHAT_STANDARD 3.9: `model` starts empty (`""`), never a blind default,
/// and raw API keys are never persisted to this file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmSettings {
    #[serde(default)]
    pub provider: Provider,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub model: String,
    #[serde(default = "default_true")]
    pub tools_enabled: bool,
    #[serde(default = "default_true")]
    pub save_transcripts: bool,
    #[serde(default)]
    pub user_extra_prompt: String,
}

fn default_true() -> bool {
    true
}

impl Default for LlmSettings {
    fn default() -> Self {
        Self {
            provider: Provider::Ollama,
            base_url: String::new(),
            model: String::new(),
            tools_enabled: true,
            save_transcripts: true,
            user_extra_prompt: String::new(),
        }
    }
}

impl LlmSettings {
    fn config_path(app: &str) -> std::path::PathBuf {
        let base = std::env::var("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::path::PathBuf::from("."));
        base.join(app).join("llm_settings.json")
    }

    pub fn load(app: &str) -> Self {
        let path = Self::config_path(app);
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, app: &str) -> Result<(), String> {
        if app.is_empty() {
            return Ok(());
        }
        let path = Self::config_path(app);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| format!("serialize: {e}"))?;
        std::fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))
    }

    pub fn effective_base(&self) -> String {
        let trimmed = self.base_url.trim();
        if !trimmed.is_empty() {
            return trimmed.trim_end_matches('/').to_string();
        }
        if self.provider == Provider::Ollama {
            if let Some(host) = env_non_empty("OLLAMA_HOST") {
                return host.trim_end_matches('/').to_string();
            }
        }
        if self.provider == Provider::LmStudio {
            if let Some(host) = env_non_empty("LM_STUDIO_URL") {
                return host.trim_end_matches('/').to_string();
            }
        }
        self.provider.default_base().to_string()
    }
}

#[derive(Debug, Clone)]
pub struct DiscoveredModel {
    pub provider: Provider,
    pub name: String,
    pub size_gb: Option<f64>,
    pub loaded_in_vram: bool,
    pub is_embedding: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DiscoveryReport {
    pub ollama_reachable: bool,
    pub lmstudio_reachable: bool,
    pub models: Vec<DiscoveredModel>,
    pub note: String,
}

pub fn is_embedding_model(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("embed")
        || lower.contains("bge-")
        || lower.contains("e5-")
        || lower.contains("minilm")
        || lower.contains("rerank")
}

/// Check presence of standard API key env vars (boolean only, never returns raw key values).
pub fn env_key_presence() -> Vec<(&'static str, bool)> {
    [
        "GEMINI_API_KEY",
        "GOOGLE_API_KEY",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "OPENROUTER_API_KEY",
        "GROQ_API_KEY",
    ]
    .into_iter()
    .map(|k| (k, env_non_empty(k).is_some()))
    .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system".to_string(),
            content: content.into(),
        }
    }
}

fn clean(value: Option<String>) -> Option<String> {
    value
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn env_non_empty(name: &str) -> Option<String> {
    clean(std::env::var(name).ok()).or_else(|| crate::import::fleet_secret(name))
}

fn http_client() -> Result<reqwest::Client, DeviceError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| DeviceError::Protocol(format!("llm http client: {e}")))
}

pub struct ResolvedProvider {
    pub kind: Provider,
    pub base: String,
    pub model: String,
    pub api_key: Option<String>,
}

/// Explicit args > `LLM_*` env > provider defaults. Keys stay in memory.
pub fn resolve(
    provider: Option<String>,
    base_url: Option<String>,
    model: Option<String>,
    api_key: Option<String>,
) -> Result<ResolvedProvider, DeviceError> {
    let kind = match clean(provider).or_else(|| env_non_empty("LLM_PROVIDER")) {
        Some(raw) => Provider::parse(&raw)?,
        None => Provider::Ollama,
    };
    let base = clean(base_url)
        .or_else(|| env_non_empty("LLM_BASE_URL"))
        .unwrap_or_else(|| kind.default_base().to_string());
    if base.trim().is_empty() {
        return Err(DeviceError::InvalidInput(
            "LLM base URL required for provider=custom: --base-url or LLM_BASE_URL".to_string(),
        ));
    }
    let model = clean(model)
        .or_else(|| env_non_empty("LLM_MODEL"))
        .unwrap_or_else(|| kind.default_model().to_string());
    if model.trim().is_empty() {
        return Err(DeviceError::InvalidInput(
            "LLM model required: --model or LLM_MODEL".to_string(),
        ));
    }
    let api_key = clean(api_key)
        .or_else(|| env_non_empty("LLM_API_KEY"))
        .or_else(|| match kind {
            Provider::Gemini => {
                env_non_empty("GEMINI_API_KEY").or_else(|| env_non_empty("GOOGLE_API_KEY"))
            }
            Provider::Anthropic => env_non_empty("ANTHROPIC_API_KEY"),
            Provider::OpenRouter => env_non_empty("OPENROUTER_API_KEY"),
            Provider::Groq => env_non_empty("GROQ_API_KEY"),
            Provider::Custom => {
                env_non_empty("CUSTOM_API_KEY").or_else(|| env_non_empty("OPENAI_API_KEY"))
            }
            _ => env_non_empty("OPENAI_API_KEY"),
        });
    if matches!(
        kind,
        Provider::Gemini
            | Provider::OpenAi
            | Provider::OpenRouter
            | Provider::Groq
            | Provider::Anthropic
            | Provider::Custom
    ) && api_key.is_none()
    {
        return Err(DeviceError::Auth(
            "LLM API key required for cloud providers: enter key in Settings or set env var"
                .to_string(),
        ));
    }
    Ok(ResolvedProvider {
        kind,
        base: base.trim_end_matches('/').to_string(),
        model,
        api_key,
    })
}

fn openai_body(model: &str, messages: &[ChatMessage]) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "messages": messages,
        "stream": false,
    })
}

fn openai_reply(body: &serde_json::Value) -> Result<String, DeviceError> {
    body.get("choices")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|msg| msg.get("content"))
        .and_then(|c| c.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| DeviceError::Protocol("llm: chat response carried no message".to_string()))
}

fn anthropic_body(model: &str, messages: &[ChatMessage]) -> serde_json::Value {
    let (system, rest): (Vec<_>, Vec<_>) = messages.iter().partition(|msg| msg.role == "system");
    let system_text = system
        .iter()
        .map(|msg| msg.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let mut body = serde_json::json!({
        "model": model,
        "max_tokens": 1024,
        "messages": rest.into_iter().map(|msg| {
            serde_json::json!({"role": if msg.role == "assistant" { "assistant" } else { "user" }, "content": msg.content})
        }).collect::<Vec<_>>(),
    });
    if !system_text.is_empty() {
        body["system"] = system_text.into();
    }
    body
}

fn anthropic_reply(body: &serde_json::Value) -> Result<String, DeviceError> {
    body.get("content")
        .and_then(|c| c.as_array())
        .and_then(|a| {
            a.iter().find_map(|block| {
                if block.get("type").and_then(|t| t.as_str()) == Some("text") {
                    block.get("text").and_then(|t| t.as_str())
                } else {
                    None
                }
            })
        })
        .map(|s| s.to_string())
        .ok_or_else(|| DeviceError::Protocol("llm: anthropic response carried no text".to_string()))
}

fn gemini_body(messages: &[ChatMessage]) -> serde_json::Value {
    let (system, rest): (Vec<_>, Vec<_>) = messages.iter().partition(|msg| msg.role == "system");
    let system_text = system
        .iter()
        .map(|msg| msg.content.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let contents: Vec<serde_json::Value> = rest
        .into_iter()
        .map(|msg| {
            let role = if msg.role == "assistant" {
                "model"
            } else {
                "user"
            };
            serde_json::json!({
                "role": role,
                "parts": [{"text": msg.content}],
            })
        })
        .collect();
    let mut body = serde_json::json!({ "contents": contents });
    if !system_text.is_empty() {
        body["systemInstruction"] = serde_json::json!({
            "parts": [{"text": system_text}]
        });
    }
    body
}

fn gemini_reply(body: &serde_json::Value) -> Result<String, DeviceError> {
    body.get("candidates")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|cand| cand.get("content"))
        .and_then(|content| content.get("parts"))
        .and_then(|parts| parts.as_array())
        .and_then(|arr| {
            arr.iter()
                .find_map(|p| p.get("text").and_then(|t| t.as_str()))
        })
        .map(|s| s.to_string())
        .ok_or_else(|| DeviceError::Protocol("llm: gemini response carried no text".to_string()))
}

fn ollama_chat_body(model: &str, messages: &[ChatMessage]) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "messages": messages,
        "stream": false,
        "think": false,
        "options": {
            "num_ctx": 16384
        }
    })
}

fn ollama_chat_reply(body: &serde_json::Value) -> Result<String, DeviceError> {
    body.get("message")
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .ok_or_else(|| DeviceError::Protocol("llm: ollama response carried no content".to_string()))
}

/// Strict chat entry point for the in-app Chat dock and Settings Test Connection.
/// Refuses empty model (no blind fallback) and uses native endpoints per provider.
pub async fn chat_with_settings(
    settings: &LlmSettings,
    api_key_override: Option<String>,
    messages: Vec<ChatMessage>,
) -> Result<String, DeviceError> {
    if settings.model.trim().is_empty() {
        return Err(DeviceError::InvalidInput(
            "No model selected - pick a model in Settings first".to_string(),
        ));
    }
    chat(
        Some(settings.provider.id().to_string()),
        Some(settings.effective_base()),
        Some(settings.model.trim().to_string()),
        api_key_override,
        messages,
    )
    .await
}

/// Probe local Ollama (`/api/tags` + `/api/ps`) and LM Studio (`/v1/models`) with short timeouts.
pub async fn discover_local_models(
    ollama_base: Option<&str>,
    lmstudio_base: Option<&str>,
) -> DiscoveryReport {
    let mut report = DiscoveryReport::default();
    let short_client = match reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(4))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            report.note = format!("http client error: {e}");
            return report;
        }
    };

    let ollama_root = ollama_base
        .map(|s| {
            s.trim()
                .trim_end_matches('/')
                .trim_end_matches("/v1")
                .to_string()
        })
        .filter(|s| !s.is_empty())
        .or_else(|| env_non_empty("OLLAMA_HOST"))
        .unwrap_or_else(|| "http://127.0.0.1:11434".to_string());

    let mut loaded: std::collections::HashSet<String> = std::collections::HashSet::new();
    if let Ok(resp) = short_client
        .get(format!("{ollama_root}/api/ps"))
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(v) = resp.json::<serde_json::Value>().await {
                if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
                    for m in arr {
                        if let Some(n) = m.get("name").and_then(|x| x.as_str()) {
                            loaded.insert(n.to_string());
                        }
                    }
                }
            }
        }
    }

    if let Ok(resp) = short_client
        .get(format!("{ollama_root}/api/tags"))
        .send()
        .await
    {
        if resp.status().is_success() {
            report.ollama_reachable = true;
            if let Ok(v) = resp.json::<serde_json::Value>().await {
                if let Some(arr) = v.get("models").and_then(|m| m.as_array()) {
                    for m in arr {
                        if let Some(name) = m.get("name").and_then(|x| x.as_str()) {
                            let size_gb = m
                                .get("size")
                                .and_then(serde_json::Value::as_u64)
                                .map(|b| (b as f64) / (1024.0 * 1024.0 * 1024.0));
                            report.models.push(DiscoveredModel {
                                provider: Provider::Ollama,
                                name: name.to_string(),
                                size_gb,
                                loaded_in_vram: loaded.contains(name),
                                is_embedding: is_embedding_model(name),
                            });
                        }
                    }
                }
            }
        }
    }

    let lms_root = lmstudio_base
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| env_non_empty("LM_STUDIO_URL"))
        .unwrap_or_else(|| "http://127.0.0.1:1234/v1".to_string());

    if let Ok(resp) = short_client.get(format!("{lms_root}/models")).send().await {
        if resp.status().is_success() {
            report.lmstudio_reachable = true;
            if let Ok(v) = resp.json::<serde_json::Value>().await {
                if let Some(arr) = v.get("data").and_then(|m| m.as_array()) {
                    for m in arr {
                        if let Some(id) = m.get("id").and_then(|x| x.as_str()) {
                            report.models.push(DiscoveredModel {
                                provider: Provider::LmStudio,
                                name: id.to_string(),
                                size_gb: None,
                                loaded_in_vram: false,
                                is_embedding: is_embedding_model(id),
                            });
                        }
                    }
                }
            }
        }
    }

    report.note = format!(
        "Ollama: {} | LM Studio: {} | {} model(s) found",
        if report.ollama_reachable {
            "online"
        } else {
            "offline"
        },
        if report.lmstudio_reachable {
            "online"
        } else {
            "offline"
        },
        report.models.len()
    );
    report
}

/// One chat turn. Timeouts are generous (local 27B models think slowly).
pub async fn chat(
    provider: Option<String>,
    base_url: Option<String>,
    model: Option<String>,
    api_key: Option<String>,
    messages: Vec<ChatMessage>,
) -> Result<String, DeviceError> {
    if messages.is_empty() {
        return Err(DeviceError::InvalidInput(
            "chat needs at least one message".to_string(),
        ));
    }
    let resolved = resolve(provider, base_url, model, api_key)?;
    let http = http_client()?;
    if resolved.kind == Provider::Ollama {
        let root = resolved.base.trim_end_matches("/v1");
        let resp = with_timeout_secs(
            "llm.chat",
            150,
            http.post(format!("{root}/api/chat"))
                .header("Content-Type", "application/json")
                .json(&ollama_chat_body(&resolved.model, &messages))
                .send(),
        )
        .await?
        .map_err(|e| classify_vendor_error(format!("llm.chat: {e}")))?;
        return decode("llm.chat", resp, ollama_chat_reply).await;
    }
    if resolved.kind == Provider::Gemini {
        let key = resolved.api_key.clone().unwrap_or_default();
        let url = format!(
            "{}/v1beta/models/{}:generateContent",
            resolved.base, resolved.model
        );
        let resp = with_timeout_secs(
            "llm.chat",
            150,
            http.post(url)
                .header("x-goog-api-key", key)
                .header("Content-Type", "application/json")
                .json(&gemini_body(&messages))
                .send(),
        )
        .await?
        .map_err(|e| classify_vendor_error(format!("llm.chat: {e}")))?;
        return decode("llm.chat", resp, gemini_reply).await;
    }
    if resolved.kind == Provider::Anthropic {
        let key = resolved.api_key.clone().unwrap_or_default();
        let resp = with_timeout_secs(
            "llm.chat",
            150,
            http.post(format!("{}/v1/messages", resolved.base))
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .header("Content-Type", "application/json")
                .json(&anthropic_body(&resolved.model, &messages))
                .send(),
        )
        .await?
        .map_err(|e| classify_vendor_error(format!("llm.chat: {e}")))?;
        return decode("llm.chat", resp, anthropic_reply).await;
    }
    let mut req = http
        .post(format!("{}/chat/completions", resolved.base))
        .header("Content-Type", "application/json")
        .json(&openai_body(&resolved.model, &messages));
    if let Some(key) = resolved.api_key.clone() {
        req = req.bearer_auth(key);
    }
    let resp = with_timeout_secs("llm.chat", 150, req.send())
        .await?
        .map_err(|e| classify_vendor_error(format!("llm.chat: {e}")))?;
    decode("llm.chat", resp, openai_reply).await
}

async fn decode(
    op: &str,
    resp: reqwest::Response,
    extract: fn(&serde_json::Value) -> Result<String, DeviceError>,
) -> Result<String, DeviceError> {
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| DeviceError::Protocol(format!("{op} body: {e}")))?;
    if !status.is_success() {
        return Err(DeviceError::Protocol(format!("{op} HTTP {status}: {text}")));
    }
    let body: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| DeviceError::Protocol(format!("{op} decode: {e}")))?;
    extract(&body)
}

/// Model list for pickers (OpenAI-compatible `GET /v1/models`).
pub async fn models(
    provider: Option<String>,
    base_url: Option<String>,
    api_key: Option<String>,
) -> Result<Vec<String>, DeviceError> {
    let resolved = resolve(provider, base_url, Some("list".to_string()), api_key)?;
    if resolved.kind == Provider::Anthropic {
        return Err(DeviceError::Unsupported(
            "llm: Anthropic has no list-models endpoint - type the model id".to_string(),
        ));
    }
    let http = http_client()?;
    let mut req = http.get(format!("{}/models", resolved.base));
    if let Some(key) = resolved.api_key.clone() {
        req = req.bearer_auth(key);
    }
    let resp = with_timeout_secs("llm.models", 30, req.send())
        .await?
        .map_err(|e| classify_vendor_error(format!("llm.models: {e}")))?;
    if !resp.status().is_success() {
        return Err(DeviceError::Protocol(format!(
            "llm.models HTTP {}",
            resp.status()
        )));
    }
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| DeviceError::Protocol(format!("llm.models decode: {e}")))?;
    // Ollama /api/tags shape AND OpenAI /v1/models shape, both tolerated.
    let mut names = Vec::new();
    if let Some(data) = body.get("data").and_then(|v| v.as_array()) {
        for entry in data {
            if let Some(id) = entry.get("id").and_then(|v| v.as_str()) {
                names.push(id.to_string());
            }
        }
    }
    if let Some(models) = body.get("models").and_then(|v| v.as_array()) {
        for entry in models {
            if let Some(name) = entry.get("name").and_then(|v| v.as_str()) {
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    names.dedup();
    Ok(names)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub parameters: serde_json::Value,
    pub read_only: bool,
}

#[derive(Debug, Clone)]
pub enum ChatTurnReply {
    Text(String),
    ToolCalls(Vec<ToolCall>),
}

fn openai_tools_json(tools: &[ToolSpec]) -> serde_json::Value {
    serde_json::Value::Array(
        tools
            .iter()
            .map(|t| {
                serde_json::json!({
                    "type": "function",
                    "function": {
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters,
                    }
                })
            })
            .collect(),
    )
}

fn parse_openai_tool_calls(body: &serde_json::Value) -> Option<Vec<ToolCall>> {
    let arr = body
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("tool_calls"))
        .and_then(|tc| tc.as_array())?;
    let mut out = Vec::new();
    for (idx, item) in arr.iter().enumerate() {
        let id = item
            .get("id")
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_else(|| format!("call_{idx}"));
        let Some(func) = item.get("function") else {
            continue;
        };
        let Some(name) = func.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let args = match func.get("arguments") {
            Some(serde_json::Value::String(raw)) => {
                serde_json::from_str(raw).unwrap_or_else(|_| serde_json::json!({}))
            }
            Some(v) => v.clone(),
            None => serde_json::json!({}),
        };
        out.push(ToolCall {
            id,
            name: name.to_string(),
            arguments: args,
        });
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn parse_ollama_tool_calls(body: &serde_json::Value) -> Option<Vec<ToolCall>> {
    let arr = body
        .get("message")
        .and_then(|m| m.get("tool_calls"))
        .and_then(|tc| tc.as_array())?;
    let mut out = Vec::new();
    for (idx, item) in arr.iter().enumerate() {
        let Some(func) = item.get("function") else {
            continue;
        };
        let Some(name) = func.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let args = func
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        out.push(ToolCall {
            id: format!("ollama_{idx}"),
            name: name.to_string(),
            arguments: args,
        });
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn parse_gemini_tool_calls(body: &serde_json::Value) -> Option<Vec<ToolCall>> {
    let parts = body
        .get("candidates")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|c| c.get("content"))
        .and_then(|c| c.get("parts"))
        .and_then(|p| p.as_array())?;
    let mut out = Vec::new();
    for (idx, p) in parts.iter().enumerate() {
        if let Some(fc) = p.get("functionCall") {
            if let Some(name) = fc.get("name").and_then(|v| v.as_str()) {
                let args = fc
                    .get("args")
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({}));
                out.push(ToolCall {
                    id: format!("gemini_{idx}"),
                    name: name.to_string(),
                    arguments: args,
                });
            }
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

fn parse_anthropic_tool_calls(body: &serde_json::Value) -> Option<Vec<ToolCall>> {
    let arr = body.get("content").and_then(|c| c.as_array())?;
    let mut out = Vec::new();
    for (idx, block) in arr.iter().enumerate() {
        if block.get("type").and_then(|t| t.as_str()) == Some("tool_use") {
            if let Some(name) = block.get("name").and_then(|v| v.as_str()) {
                let id = block
                    .get("id")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .unwrap_or_else(|| format!("anth_{idx}"));
                let args = block
                    .get("input")
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({}));
                out.push(ToolCall {
                    id,
                    name: name.to_string(),
                    arguments: args,
                });
            }
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// One chat turn with optional native tool calling across Ollama, OpenAI-compat,
/// Google Gemini, and Anthropic. Returns `ChatTurnReply::ToolCalls` when the model
/// requests tool invocations, or `ChatTurnReply::Text` for a final answer.
pub async fn chat_turn_with_tools(
    settings: &LlmSettings,
    api_key_override: Option<String>,
    messages: Vec<ChatMessage>,
    tools: &[ToolSpec],
) -> Result<ChatTurnReply, DeviceError> {
    if settings.model.trim().is_empty() {
        return Err(DeviceError::InvalidInput(
            "No model selected - pick a model in Settings first".to_string(),
        ));
    }
    if !settings.tools_enabled || tools.is_empty() {
        let text = chat_with_settings(settings, api_key_override, messages).await?;
        return Ok(ChatTurnReply::Text(text));
    }
    let resolved = resolve(
        Some(settings.provider.id().to_string()),
        Some(settings.effective_base()),
        Some(settings.model.trim().to_string()),
        api_key_override,
    )?;
    let http = http_client()?;

    let resp = match resolved.kind {
        Provider::Ollama => {
            let root = resolved.base.trim_end_matches("/v1");
            let mut body = ollama_chat_body(&resolved.model, &messages);
            body["tools"] = openai_tools_json(tools);
            with_timeout_secs(
                "llm.chat_tools",
                150,
                http.post(format!("{root}/api/chat"))
                    .header("Content-Type", "application/json")
                    .json(&body)
                    .send(),
            )
            .await?
            .map_err(|e| classify_vendor_error(format!("llm.chat_tools: {e}")))?
        }
        Provider::Gemini => {
            let key = resolved.api_key.clone().unwrap_or_default();
            let mut body = gemini_body(&messages);
            let decls: Vec<serde_json::Value> = tools
                .iter()
                .map(|t| {
                    serde_json::json!({
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters,
                    })
                })
                .collect();
            body["tools"] = serde_json::json!([{ "functionDeclarations": decls }]);
            let url = format!(
                "{}/v1beta/models/{}:generateContent",
                resolved.base, resolved.model
            );
            with_timeout_secs(
                "llm.chat_tools",
                150,
                http.post(url)
                    .header("x-goog-api-key", key)
                    .header("Content-Type", "application/json")
                    .json(&body)
                    .send(),
            )
            .await?
            .map_err(|e| classify_vendor_error(format!("llm.chat_tools: {e}")))?
        }
        Provider::Anthropic => {
            let key = resolved.api_key.clone().unwrap_or_default();
            let mut body = anthropic_body(&resolved.model, &messages);
            body["tools"] = serde_json::Value::Array(
                tools
                    .iter()
                    .map(|t| {
                        serde_json::json!({
                            "name": t.name,
                            "description": t.description,
                            "input_schema": t.parameters,
                        })
                    })
                    .collect(),
            );
            with_timeout_secs(
                "llm.chat_tools",
                150,
                http.post(format!("{}/v1/messages", resolved.base))
                    .header("x-api-key", key)
                    .header("anthropic-version", "2023-06-01")
                    .header("Content-Type", "application/json")
                    .json(&body)
                    .send(),
            )
            .await?
            .map_err(|e| classify_vendor_error(format!("llm.chat_tools: {e}")))?
        }
        _ => {
            let mut body = openai_body(&resolved.model, &messages);
            body["tools"] = openai_tools_json(tools);
            let mut req = http
                .post(format!("{}/chat/completions", resolved.base))
                .header("Content-Type", "application/json")
                .json(&body);
            if let Some(key) = resolved.api_key.clone() {
                req = req.bearer_auth(key);
            }
            with_timeout_secs("llm.chat_tools", 150, req.send())
                .await?
                .map_err(|e| classify_vendor_error(format!("llm.chat_tools: {e}")))?
        }
    };

    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| DeviceError::Protocol(format!("llm.chat_tools body: {e}")))?;
    if !status.is_success() {
        return Err(DeviceError::Protocol(format!(
            "llm.chat_tools HTTP {status}: {text}"
        )));
    }
    let val: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| DeviceError::Protocol(format!("llm.chat_tools decode: {e}")))?;

    match resolved.kind {
        Provider::Ollama => {
            if let Some(calls) = parse_ollama_tool_calls(&val) {
                return Ok(ChatTurnReply::ToolCalls(calls));
            }
            ollama_chat_reply(&val).map(ChatTurnReply::Text)
        }
        Provider::Gemini => {
            if let Some(calls) = parse_gemini_tool_calls(&val) {
                return Ok(ChatTurnReply::ToolCalls(calls));
            }
            gemini_reply(&val).map(ChatTurnReply::Text)
        }
        Provider::Anthropic => {
            if let Some(calls) = parse_anthropic_tool_calls(&val) {
                return Ok(ChatTurnReply::ToolCalls(calls));
            }
            anthropic_reply(&val).map(ChatTurnReply::Text)
        }
        _ => {
            if let Some(calls) = parse_openai_tool_calls(&val) {
                return Ok(ChatTurnReply::ToolCalls(calls));
            }
            openai_reply(&val).map(ChatTurnReply::Text)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_parse_aliases() {
        assert_eq!(Provider::parse("LM-Studio"), Ok(Provider::LmStudio));
        assert_eq!(Provider::parse("claude"), Ok(Provider::Anthropic));
        assert!(Provider::parse("llama-home-server").is_err());
    }

    #[test]
    fn openai_body_shape() {
        let body = openai_body("m", &[ChatMessage::user("hi")]);
        assert_eq!(body["model"], "m");
        assert_eq!(body["messages"][0]["role"], "user");
        assert_eq!(body["stream"], false);
    }

    #[test]
    fn anthropic_body_folds_system() {
        let body = anthropic_body(
            "m",
            &[ChatMessage::system("be brief"), ChatMessage::user("hi")],
        );
        assert_eq!(body["system"], "be brief");
        assert_eq!(body["messages"].as_array().map(|a| a.len()), Some(1));
        assert_eq!(body["max_tokens"], 1024);
    }

    #[test]
    fn reply_extractors_reject_garbage() {
        assert!(openai_reply(&serde_json::json!({})).is_err());
        assert!(anthropic_reply(&serde_json::json!({"content": []})).is_err());
    }

    #[test]
    fn cloud_without_key_is_typed_auth() {
        let result = resolve(
            Some("openai".to_string()),
            None,
            Some("gpt-4o-mini".to_string()),
            None,
        );
        // Passes only when a real key sits in env (fleet machine with one) -
        // either outcome is a valid typed answer, never a panic.
        if std::env::var("OPENAI_API_KEY").is_err() && std::env::var("LLM_API_KEY").is_err() {
            assert!(matches!(result, Err(DeviceError::Auth(_))));
        }
    }

    #[test]
    fn settings_default_has_empty_model() {
        let s = LlmSettings::default();
        assert!(s.model.is_empty());
        assert_eq!(s.provider, Provider::Ollama);
        assert!(s.tools_enabled);
        assert!(s.save_transcripts);
    }

    #[test]
    fn embedding_model_detection_filters_embedders() {
        assert!(is_embedding_model("nomic-embed-text:latest"));
        assert!(is_embedding_model("bge-m3"));
        assert!(!is_embedding_model("gemma4:12b"));
        assert!(!is_embedding_model("qwen3:8b"));
    }

    #[test]
    fn gemini_and_ollama_shapes_and_extractors() {
        let g = gemini_body(&[ChatMessage::system("sys"), ChatMessage::user("hi")]);
        assert_eq!(g["systemInstruction"]["parts"][0]["text"], "sys");
        assert_eq!(g["contents"][0]["role"], "user");
        let greply = serde_json::json!({
            "candidates": [{"content": {"parts": [{"text": "hello"}]}}]
        });
        assert_eq!(gemini_reply(&greply).ok(), Some("hello".to_string()));
        assert!(gemini_reply(&serde_json::json!({})).is_err());

        let o = ollama_chat_body("gemma4:12b", &[ChatMessage::user("hi")]);
        assert_eq!(o["stream"], false);
        assert_eq!(o["think"], false);
        assert_eq!(o["options"]["num_ctx"], 16384);
        assert_eq!(
            ollama_chat_reply(&serde_json::json!({"message": {"content": "ok"}})).ok(),
            Some("ok".to_string())
        );
        assert!(ollama_chat_reply(&serde_json::json!({"message": {"content": "  "}})).is_err());
    }

    #[tokio::test]
    async fn chat_with_settings_refuses_empty_model() {
        let s = LlmSettings::default();
        let res = chat_with_settings(&s, None, vec![ChatMessage::user("hi")]).await;
        assert!(matches!(res, Err(DeviceError::InvalidInput(_))));
    }

    #[test]
    fn tool_call_parsers_decode_all_four_provider_families() {
        let ollama = serde_json::json!({
            "message": {"tool_calls": [{"function": {"name": "vm_list", "arguments": {"limit": 5}}}]}
        });
        let oc = parse_ollama_tool_calls(&ollama).unwrap_or_default();
        assert_eq!(oc.len(), 1);
        assert_eq!(oc[0].name, "vm_list");
        assert_eq!(oc[0].arguments["limit"], 5);

        let openai = serde_json::json!({
            "choices": [{"message": {"tool_calls": [
                {"id": "c1", "type": "function", "function": {"name": "vm_ip", "arguments": "{\"vm\":\"u\"}"}}
            ]}}]
        });
        let oai = parse_openai_tool_calls(&openai).unwrap_or_default();
        assert_eq!(oai.len(), 1);
        assert_eq!(oai[0].id, "c1");
        assert_eq!(oai[0].arguments["vm"], "u");

        let gemini = serde_json::json!({
            "candidates": [{"content": {"parts": [{"functionCall": {"name": "status", "args": {}}}]}}]
        });
        let gc = parse_gemini_tool_calls(&gemini).unwrap_or_default();
        assert_eq!(gc.len(), 1);
        assert_eq!(gc[0].name, "status");

        let anth = serde_json::json!({
            "content": [{"type": "tool_use", "id": "tu_1", "name": "vm_start", "input": {"vm": "u"}}]
        });
        let ac = parse_anthropic_tool_calls(&anth).unwrap_or_default();
        assert_eq!(ac.len(), 1);
        assert_eq!(ac[0].name, "vm_start");
        assert_eq!(ac[0].arguments["vm"], "u");
    }
}
