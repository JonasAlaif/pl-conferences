//! Minimal model client: one chat call, schema-constrained JSON out, against
//! llama.cpp's `llama-server` (its OpenAI-compatible API with
//! `response_format` JSON schemas). The server's command line fixes the
//! model, the context size and the memory settings; see the workflow.

use anyhow::{Context, Result, anyhow};

/// Errors from the model server, split so callers can tell "the server is
/// gone" (fatal for the run) from "this answer was unusable" (skip the page).
#[derive(Debug)]
pub enum LlmError {
    Transport(anyhow::Error),
    BadOutput(String),
}

impl std::fmt::Display for LlmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LlmError::Transport(e) => write!(f, "{e:#}"),
            LlmError::BadOutput(s) => write!(f, "unusable model output: {s}"),
        }
    }
}

impl std::error::Error for LlmError {}
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::Duration;

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}… [{} chars total]", s.chars().take(n).collect::<String>(), s.chars().count())
    }
}

/// The prompt as shown in logs: everything before the page in full, the
/// page itself reduced to a short preview and its size.
fn prompt_preview(user: &str) -> String {
    match user.split_once("PAGE:\n") {
        Some((head, page)) => format!("{head}PAGE: [{} chars] {}", page.chars().count(), truncate(page, 300).replace('\n', " ")),
        None => truncate(user, 2500),
    }
}

#[derive(Debug, Clone)]
pub struct Llm {
    pub base: String,
    /// The model's name, recorded with every extraction (the server serves
    /// whatever model it was started with).
    pub model: String,
    pub think: bool,
    pub temperature: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Usage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub prompt_ms: u64,
    pub completion_ms: u64,
    pub total_ms: u64,
}

impl Llm {
    /// Configuration from the environment: `PLC_LLM_URL` (default
    /// `http://localhost:8080`), `PLC_MODEL`, `PLC_THINK`.
    pub fn from_env() -> Self {
        let base = std::env::var("PLC_LLM_URL").unwrap_or_else(|_| "http://localhost:8080".into());
        let base = if base.starts_with("http") { base } else { format!("http://{base}") };
        Self {
            base: base.trim_end_matches('/').to_string(),
            model: std::env::var("PLC_MODEL").unwrap_or_else(|_| "Qwen4-35B-A3B-UD-IQ2_XS".into()),
            think: matches!(std::env::var("PLC_THINK").as_deref(), Ok("1") | Ok("true")),
            temperature: 0.0,
        }
    }

    /// Ask for a JSON value matching `T`'s schema. Returns the parsed value,
    /// the raw text and usage statistics.
    pub fn extract<T: DeserializeOwned + JsonSchema>(&self, system: &str, user: &str) -> Result<(T, String, Usage), LlmError> {
        let schema = serde_json::to_value(schemars::schema_for!(T)).map_err(|e| LlmError::Transport(e.into()))?;
        let schema_text = serde_json::to_string_pretty(&schema).map_err(|e| LlmError::Transport(e.into()))?;
        let schema_name = std::any::type_name::<T>().rsplit("::").next().unwrap_or("?").to_string();
        log::info!("llm >>> system: {system}\nllm >>> user: {}\nllm >>> format: JSON schema for {schema_name}", prompt_preview(user));
        let user = format!("{user}\n\nRespond with JSON matching this schema:\n{schema_text}");
        let (raw, usage) = self.chat(system, &user, Some(schema)).map_err(LlmError::Transport)?;
        let compact = serde_json::from_str::<Value>(&raw).map(|v| v.to_string()).unwrap_or_else(|_| raw.clone());
        log::info!("llm <<< {}", truncate(&compact, 3000));
        let value: T = serde_json::from_str(&raw).map_err(|e| LlmError::BadOutput(format!("{e}: {}", raw.chars().take(300).collect::<String>())))?;
        Ok((value, raw, usage))
    }

    /// One chat completion. `format` constrains decoding to a JSON schema.
    pub fn chat(&self, system: &str, user: &str, format: Option<Value>) -> Result<(String, Usage)> {
        let mut body = json!({
            "model": self.model,
            "stream": false,
            "temperature": self.temperature,
            "max_tokens": 2048,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user},
            ],
            "chat_template_kwargs": { "enable_thinking": self.think },
        });
        if let Some(f) = format {
            body["response_format"] = json!({ "type": "json_schema", "json_schema": { "name": "answer", "schema": f, "strict": true } });
        }
        let client = reqwest::blocking::Client::builder().timeout(Duration::from_secs(60 * 60)).build()?;
        let url = format!("{}/v1/chat/completions", self.base);
        let resp = client.post(&url).json(&body).send().with_context(|| format!("POST {url}"))?;
        let status = resp.status();
        let text = resp.text()?;
        if !status.is_success() {
            return Err(anyhow!("llama-server HTTP {status}: {}", truncate(&text, 500)));
        }
        let v: Value = serde_json::from_str(&text).context("llama-server response is not JSON")?;
        let content = v["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string();
        let ms = |k: &str| v["timings"][k].as_f64().unwrap_or(0.0) as u64;
        let usage = Usage {
            prompt_tokens: v["usage"]["prompt_tokens"].as_u64().unwrap_or(0),
            completion_tokens: v["usage"]["completion_tokens"].as_u64().unwrap_or(0),
            prompt_ms: ms("prompt_ms"),
            completion_ms: ms("predicted_ms"),
            total_ms: ms("prompt_ms") + ms("predicted_ms"),
        };
        log::info!(
            "llm {}: prompt {} tok in {:.1}s, output {} tok in {:.1}s",
            self.model, usage.prompt_tokens, usage.prompt_ms as f64 / 1000.0,
            usage.completion_tokens, usage.completion_ms as f64 / 1000.0
        );
        Ok((content, usage))
    }

    /// True when the server answers and has its model loaded.
    pub fn check(&self) -> Result<()> {
        let url = format!("{}/health", self.base);
        let r = reqwest::blocking::get(&url).with_context(|| format!("GET {url}"))?;
        if r.status().is_success() { Ok(()) } else { Err(anyhow!("llama-server not ready: HTTP {}", r.status())) }
    }
}
