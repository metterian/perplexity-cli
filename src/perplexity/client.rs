use anyhow::{Context, Result};
use futures::StreamExt;
use reqwest::Client;
use std::io::{self, Write};

use super::types::*;
use crate::config::Config;

const API_BASE_URL: &str = "https://api.perplexity.ai";

pub struct PerplexityClient {
    client: Client,
    api_key: String,
}

impl PerplexityClient {
    pub fn new(config: &Config) -> Result<Self> {
        let api_key = config.get_api_key()?.to_string();

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self { client, api_key })
    }

    pub async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let url = format!("{}/chat/completions", API_BASE_URL);

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            if let Ok(error) = serde_json::from_str::<ErrorResponse>(&error_text) {
                anyhow::bail!("API error ({}): {}", status, error.error.message);
            }
            anyhow::bail!("API error ({}): {}", status, error_text);
        }

        let chat_response: ChatResponse = response
            .json()
            .await
            .context("Failed to parse response")?;

        Ok(chat_response)
    }

    pub async fn chat_stream<F>(&self, request: ChatRequest, on_chunk: F) -> Result<ChatResponse>
    where
        F: Fn(&str),
    {
        let mut request = request;
        request.stream = Some(true);

        let url = format!("{}/chat/completions", API_BASE_URL);

        let response = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .context("Failed to send request")?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            if let Ok(error) = serde_json::from_str::<ErrorResponse>(&error_text) {
                anyhow::bail!("API error ({}): {}", status, error.error.message);
            }
            anyhow::bail!("API error ({}): {}", status, error_text);
        }

        let mut stream = response.bytes_stream();
        let mut full_content = String::new();
        let mut last_chunk: Option<StreamChunk> = None;
        let mut buffer = String::new();

        while let Some(chunk_result) = stream.next().await {
            let chunk = chunk_result.context("Stream error")?;
            let text = String::from_utf8_lossy(&chunk);
            buffer.push_str(&text);

            while let Some(line_end) = buffer.find('\n') {
                let line = buffer[..line_end].to_string();
                buffer = buffer[line_end + 1..].to_string();

                let line = line.trim();
                if line.is_empty() {
                    continue;
                }

                if let Some(data) = line.strip_prefix("data: ") {
                    if data == "[DONE]" {
                        continue;
                    }

                    if let Ok(chunk) = serde_json::from_str::<StreamChunk>(data) {
                        if let Some(choice) = chunk.choices.first() {
                            if let Some(delta) = &choice.delta {
                                if let Some(content) = &delta.content {
                                    full_content.push_str(content);
                                    on_chunk(content);
                                    io::stdout().flush().ok();
                                }
                            }
                        }
                        last_chunk = Some(chunk);
                    }
                }
            }
        }

        let response = if let Some(chunk) = last_chunk {
            ChatResponse {
                id: chunk.id,
                object: "chat.completion".to_string(),
                created: chunk.created,
                model: chunk.model,
                choices: vec![Choice {
                    index: 0,
                    message: Some(Message::assistant(&full_content)),
                    delta: None,
                    finish_reason: Some("stop".to_string()),
                }],
                usage: chunk.usage,
                citations: chunk.citations,
                search_results: chunk.search_results,
                related_questions: chunk.related_questions,
                images: None,
            }
        } else {
            anyhow::bail!("No response received");
        };

        Ok(response)
    }

    pub fn build_ask_request(
        query: &str,
        model: &str,
        system: Option<&str>,
        search_mode: &str,
        max_tokens: Option<u32>,
        temperature: Option<f32>,
    ) -> ChatRequest {
        let mut messages = Vec::new();

        if let Some(sys) = system {
            messages.push(Message::system(sys));
        }
        messages.push(Message::user(query));

        ChatRequest {
            model: model.to_string(),
            messages,
            stream: None,
            max_tokens,
            temperature,
            search_mode: Some(search_mode.to_string()),
            reasoning_effort: None,
            return_images: None,
            return_related_questions: None,
            search_domain_filter: None,
            search_recency_filter: None,
        }
    }

    pub fn build_search_request(
        query: &str,
        model: &str,
        return_images: bool,
        return_related: bool,
        domains: Option<Vec<String>>,
        recency: Option<&str>,
    ) -> ChatRequest {
        ChatRequest {
            model: model.to_string(),
            messages: vec![Message::user(query)],
            stream: None,
            max_tokens: None,
            temperature: None,
            search_mode: Some("web".to_string()),
            reasoning_effort: None,
            return_images: if return_images { Some(true) } else { None },
            return_related_questions: if return_related { Some(true) } else { None },
            search_domain_filter: domains,
            search_recency_filter: recency.map(String::from),
        }
    }

    pub fn build_research_request(
        query: &str,
        effort: &str,
        system: Option<&str>,
    ) -> ChatRequest {
        let mut messages = Vec::new();

        if let Some(sys) = system {
            messages.push(Message::system(sys));
        }
        messages.push(Message::user(query));

        ChatRequest {
            model: "sonar-deep-research".to_string(),
            messages,
            stream: None,
            max_tokens: None,
            temperature: None,
            search_mode: None,
            reasoning_effort: Some(effort.to_string()),
            return_images: None,
            return_related_questions: Some(true),
            search_domain_filter: None,
            search_recency_filter: None,
        }
    }

    pub fn build_reason_request(
        query: &str,
        system: Option<&str>,
        max_tokens: Option<u32>,
    ) -> ChatRequest {
        let mut messages = Vec::new();

        if let Some(sys) = system {
            messages.push(Message::system(sys));
        }
        messages.push(Message::user(query));

        ChatRequest {
            model: "sonar-reasoning-pro".to_string(),
            messages,
            stream: None,
            max_tokens,
            temperature: None,
            search_mode: None,
            reasoning_effort: None,
            return_images: None,
            return_related_questions: None,
            search_domain_filter: None,
            search_recency_filter: None,
        }
    }
}
