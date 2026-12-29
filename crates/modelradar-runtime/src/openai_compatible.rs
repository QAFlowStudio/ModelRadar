use std::io::{BufRead, BufReader, Read};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use modelradar_domain::{validate_provider_base_url, ApiProtocol, ProviderConfig};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};

use crate::{
    CapabilityValue, ChatRequest, ChatResponse, ChatRole, ConnectionStatus, ProviderAdapter,
    ProviderCapabilities, ProviderError, ProviderErrorCategory, StreamEvent, Usage,
};

const MAX_RESPONSE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_SSE_LINES: usize = 20_000;

#[derive(Serialize)]
struct WireMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct WireRequest<'a> {
    model: &'a str,
    messages: Vec<WireMessage<'a>>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
}

#[derive(Deserialize)]
struct WireUsage {
    prompt_tokens: Option<u64>,
    completion_tokens: Option<u64>,
    total_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct WireChoice {
    message: Option<WireMessageOut>,
    delta: Option<WireDelta>,
}

#[derive(Deserialize)]
struct WireMessageOut {
    content: Option<String>,
}

#[derive(Deserialize)]
struct WireDelta {
    content: Option<String>,
}

#[derive(Deserialize)]
struct WireResponse {
    choices: Vec<WireChoice>,
    usage: Option<WireUsage>,
}

impl From<WireUsage> for Usage {
    fn from(value: WireUsage) -> Self {
        Self {
            prompt_tokens: value.prompt_tokens,
            completion_tokens: value.completion_tokens,
            total_tokens: value.total_tokens,
        }
    }
}

pub fn map_http_status(status: u16) -> ProviderError {
    match status {
        400 => ProviderError::new(
            ProviderErrorCategory::InvalidConfig,
            false,
            "Provider rejected the request format or parameters.",
            "http_400_invalid_request",
        ),
        401 => ProviderError::new(
            ProviderErrorCategory::Authentication,
            false,
            "Provider rejected the API key or authentication header.",
            "http_401_authentication_failed",
        ),
        403 => ProviderError::new(
            ProviderErrorCategory::Forbidden,
            false,
            "Provider denied access to this model or account.",
            "http_403_forbidden",
        ),
        404 => ProviderError::new(
            ProviderErrorCategory::NotFound,
            false,
            "Provider did not find the requested model or endpoint.",
            "http_404_not_found",
        ),
        429 => ProviderError::new(
            ProviderErrorCategory::RateLimited,
            true,
            "Provider rate limit reached; no automatic retry was performed.",
            "http_429_rate_limited",
        ),
        500..=599 => ProviderError::new(
            ProviderErrorCategory::Server,
            true,
            "Provider server returned an error; no automatic model switch was performed.",
            "http_5xx_server_error",
        ),
        300..=399 => ProviderError::new(
            ProviderErrorCategory::InvalidConfig,
            false,
            "Redirects are blocked for authenticated provider requests.",
            "http_3xx_redirect_blocked",
        ),
        _ => ProviderError::new(
            ProviderErrorCategory::InvalidResponse,
            false,
            "Provider returned an unexpected HTTP status.",
            "http_unexpected_status",
        ),
    }
}

fn map_transport_error(err: reqwest::Error) -> ProviderError {
    if err.is_timeout() {
        ProviderError::new(
            ProviderErrorCategory::Timeout,
            true,
            "Provider request timed out.",
            "request_timeout",
        )
    } else {
        ProviderError::new(
            ProviderErrorCategory::Network,
            true,
            "Unable to reach the provider endpoint.",
            "network_error",
        )
    }
}

fn client() -> Result<Client, ProviderError> {
    Client::builder()
        .timeout(Duration::from_secs(60))
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(map_transport_error)
}

fn endpoint(config: &ProviderConfig, suffix: &str) -> Result<String, ProviderError> {
    let base = validate_provider_base_url(&config.base_url, true).map_err(|errors| {
        ProviderError::new(
            ProviderErrorCategory::InvalidConfig,
            false,
            "Provider Base URL failed security validation.",
            format!("invalid_base_url:{}", errors.len()),
        )
    })?;
    Ok(format!("{base}{suffix}"))
}

fn wire_role(role: &ChatRole) -> &'static str {
    match role {
        ChatRole::System => "system",
        ChatRole::User => "user",
        ChatRole::Assistant => "assistant",
    }
}

#[derive(Default)]
pub struct OpenAiChatAdapter;

impl ProviderAdapter for OpenAiChatAdapter {
    fn provider_id(&self) -> &'static str {
        "openai_chat_compatible"
    }

    fn supported_protocols(&self) -> Vec<ApiProtocol> {
        vec![ApiProtocol::OpenaiChat]
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            streaming: CapabilityValue::Supported,
            tool_calling: CapabilityValue::Unknown,
            json_mode: CapabilityValue::Unknown,
            image_input: CapabilityValue::Unknown,
            audio_input: CapabilityValue::Unknown,
            audio_output: CapabilityValue::Unknown,
            usage_reporting: CapabilityValue::Unknown,
        }
    }

    fn validate_config(
        &self,
        config: &ProviderConfig,
        api_key: &str,
    ) -> Result<ConnectionStatus, ProviderError> {
        let url = endpoint(config, "models")?;
        let response = client()?
            .get(url)
            .header("Authorization", format!("Bearer {api_key}"))
            .send()
            .map_err(map_transport_error)?;
        let status = response.status().as_u16();
        match status {
            200..=299 => Ok(ConnectionStatus::Connected),
            401 => Ok(ConnectionStatus::AuthenticationFailed),
            403 => Ok(ConnectionStatus::Forbidden),
            404 => Ok(ConnectionStatus::NotFound),
            429 => Ok(ConnectionStatus::RateLimited),
            500..=599 => Ok(ConnectionStatus::ServerError),
            _ => Err(map_http_status(status)),
        }
    }

    fn chat(
        &self,
        config: &ProviderConfig,
        api_key: &str,
        request: &ChatRequest,
    ) -> Result<ChatResponse, ProviderError> {
        let body = WireRequest {
            model: &request.model_id,
            messages: request
                .messages
                .iter()
                .map(|message| WireMessage {
                    role: wire_role(&message.role),
                    content: &message.content,
                })
                .collect(),
            stream: false,
            temperature: request.temperature,
            max_tokens: request.max_output_tokens,
        };
        let response = client()?
            .post(endpoint(config, "chat/completions")?)
            .header("Authorization", format!("Bearer {api_key}"))
            .json(&body)
            .send()
            .map_err(map_transport_error)?;
        if !response.status().is_success() {
            return Err(map_http_status(response.status().as_u16()));
        }
        let limited = response.take(MAX_RESPONSE_BYTES);
        let parsed: WireResponse = serde_json::from_reader(limited).map_err(|_| {
            ProviderError::new(
                ProviderErrorCategory::InvalidResponse,
                false,
                "Provider returned a response that does not match the OpenAI Chat Completions format.",
                "invalid_chat_response_json",
            )
        })?;
        let content = parsed
            .choices
            .into_iter()
            .find_map(|choice| choice.message.and_then(|message| message.content))
            .unwrap_or_default();
        Ok(ChatResponse {
            request_id: request.request_id.clone(),
            model_id: request.model_id.clone(),
            content,
            usage: parsed.usage.map(Usage::from),
        })
    }

    fn stream_chat(
        &self,
        config: &ProviderConfig,
        api_key: &str,
        request: &ChatRequest,
        cancel: &Arc<AtomicBool>,
        on_event: &mut dyn FnMut(StreamEvent),
    ) -> Result<(), ProviderError> {
        on_event(StreamEvent::Started {
            request_id: request.request_id.clone(),
        });
        let body = WireRequest {
            model: &request.model_id,
            messages: request
                .messages
                .iter()
                .map(|message| WireMessage {
                    role: wire_role(&message.role),
                    content: &message.content,
                })
                .collect(),
            stream: true,
            temperature: request.temperature,
            max_tokens: request.max_output_tokens,
        };
        let response = client()?
            .post(endpoint(config, "chat/completions")?)
            .header("Authorization", format!("Bearer {api_key}"))
            .json(&body)
            .send()
            .map_err(|err| {
                let error = map_transport_error(err);
                on_event(StreamEvent::Failed {
                    request_id: request.request_id.clone(),
                    error: error.clone(),
                });
                error
            })?;
        if !response.status().is_success() {
            let error = map_http_status(response.status().as_u16());
            on_event(StreamEvent::Failed {
                request_id: request.request_id.clone(),
                error: error.clone(),
            });
            return Err(error);
        }

        let mut reader = BufReader::new(response.take(MAX_RESPONSE_BYTES));
        let mut line = String::new();
        let mut lines = 0usize;
        loop {
            if cancel.load(Ordering::SeqCst) {
                on_event(StreamEvent::Cancelled {
                    request_id: request.request_id.clone(),
                });
                return Err(ProviderError::new(
                    ProviderErrorCategory::Cancelled,
                    false,
                    "Request cancelled by user.",
                    "cancelled_by_user",
                ));
            }
            line.clear();
            let read = reader.read_line(&mut line).map_err(|err| {
                let error = ProviderError::new(
                    ProviderErrorCategory::Network,
                    true,
                    "Provider stream was interrupted.",
                    format!("stream_read_error:{}", err.kind() as u8),
                );
                on_event(StreamEvent::Failed {
                    request_id: request.request_id.clone(),
                    error: error.clone(),
                });
                error
            })?;
            if read == 0 {
                break;
            }
            lines += 1;
            if lines > MAX_SSE_LINES {
                let error = ProviderError::new(
                    ProviderErrorCategory::InvalidResponse,
                    false,
                    "Provider stream exceeded the allowed event limit.",
                    "stream_line_limit_exceeded",
                );
                on_event(StreamEvent::Failed {
                    request_id: request.request_id.clone(),
                    error: error.clone(),
                });
                return Err(error);
            }
            let payload = line.trim();
            let Some(data) = payload.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data == "[DONE]" {
                break;
            }
            let parsed: WireResponse = match serde_json::from_str(data) {
                Ok(value) => value,
                Err(_) => continue,
            };
            if let Some(usage) = parsed.usage {
                on_event(StreamEvent::Usage {
                    request_id: request.request_id.clone(),
                    usage: Usage::from(usage),
                });
            }
            for choice in parsed.choices {
                if let Some(text) = choice.delta.and_then(|delta| delta.content) {
                    if !text.is_empty() {
                        on_event(StreamEvent::Delta {
                            request_id: request.request_id.clone(),
                            text,
                        });
                    }
                }
            }
            if cancel.load(Ordering::SeqCst) {
                on_event(StreamEvent::Cancelled {
                    request_id: request.request_id.clone(),
                });
                return Err(ProviderError::new(
                    ProviderErrorCategory::Cancelled,
                    false,
                    "Request cancelled by user.",
                    "cancelled_by_user",
                ));
            }
        }
        on_event(StreamEvent::Completed {
            request_id: request.request_id.clone(),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;

    use super::*;
    use crate::ChatMessage;
    use modelradar_domain::ApiProtocol;

    const TEST_KEY: &str = "sk-mock-test-key-0123456789";

    fn config(base_url: String) -> ProviderConfig {
        ProviderConfig {
            config_id: "cfg-mock".to_owned(),
            provider_id: "openai".to_owned(),
            display_name: "Mock".to_owned(),
            base_url,
            protocol: ApiProtocol::OpenaiChat,
            credential_ref: "modelradar/provider/cfg-mock".to_owned(),
            enabled: true,
            created_at: "2026-12-27T00:00:00Z".to_owned(),
            updated_at: "2026-12-27T00:00:00Z".to_owned(),
        }
    }

    fn request() -> ChatRequest {
        ChatRequest {
            request_id: "req-1".to_owned(),
            model_id: "gpt-4o-mini".to_owned(),
            messages: vec![ChatMessage {
                role: ChatRole::User,
                content: "hello".to_owned(),
            }],
            temperature: None,
            max_output_tokens: Some(32),
        }
    }

    fn start_mock_server(
        status: u16,
        content_type: &'static str,
        body: &'static str,
    ) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request_bytes = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let read = stream.read(&mut chunk).unwrap();
                if read == 0 {
                    break;
                }
                request_bytes.extend_from_slice(&chunk[..read]);
                if request_bytes.windows(4).any(|w| w == b"\r\n\r\n") {
                    let header_end = request_bytes
                        .windows(4)
                        .position(|w| w == b"\r\n\r\n")
                        .unwrap()
                        + 4;
                    let header_text =
                        String::from_utf8_lossy(&request_bytes[..header_end]).to_lowercase();
                    if let Some(pos) = header_text.find("content-length:") {
                        let value = header_text[pos + "content-length:".len()..]
                            .split("\r\n")
                            .next()
                            .unwrap_or("0")
                            .trim();
                        let expected: usize = value.parse().unwrap_or(0);
                        if request_bytes.len() >= header_end + expected {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
            let header = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {content_type}\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(header.as_bytes()).unwrap();
            stream.write_all(body.as_bytes()).unwrap();
            stream.flush().unwrap();
            String::from_utf8_lossy(&request_bytes).into_owned()
        });
        (format!("http://{address}/v1/"), handle)
    }

    #[test]
    fn chat_sends_expected_request_and_parses_response() {
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"hi there"}}],"usage":{"prompt_tokens":5,"completion_tokens":2,"total_tokens":7}}"#;
        let (base, handle) = start_mock_server(200, "application/json", body);
        let adapter = OpenAiChatAdapter::default();
        let response = adapter.chat(&config(base), TEST_KEY, &request()).unwrap();
        let captured = handle.join().unwrap();
        assert_eq!(response.content, "hi there");
        assert_eq!(response.usage.as_ref().unwrap().total_tokens, Some(7));
        assert!(captured
            .to_lowercase()
            .contains("authorization: bearer sk-mock-test-key-0123456789"));
        assert!(captured.contains("\"stream\":false"));
        assert!(captured.contains("\"model\":\"gpt-4o-mini\""));
        assert!(!format!("{response:?}").contains(TEST_KEY));
    }

    #[test]
    fn http_errors_are_never_misattributed_to_free_quota_exhaustion() {
        for (status, category) in [
            (401, ProviderErrorCategory::Authentication),
            (403, ProviderErrorCategory::Forbidden),
            (429, ProviderErrorCategory::RateLimited),
            (503, ProviderErrorCategory::Server),
        ] {
            let (base, handle) = start_mock_server(status, "application/json", "{}");
            let error = OpenAiChatAdapter::default()
                .chat(&config(base), TEST_KEY, &request())
                .unwrap_err();
            let _ = handle.join();
            assert_eq!(error.category, category);
            assert!(!error.user_message.contains("free"));
            assert!(!format!("{error:?}").contains(TEST_KEY));
        }
    }

    #[test]
    fn streaming_emits_started_delta_usage_and_completed() {
        let body = concat!(
            "data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"lo\"}}],\"usage\":{\"prompt_tokens\":3,\"completion_tokens\":2,\"total_tokens\":5}}\n\n",
            "data: [DONE]\n\n"
        );
        let (base, handle) = start_mock_server(200, "text/event-stream", body);
        let cancel = Arc::new(AtomicBool::new(false));
        let mut events = Vec::new();
        OpenAiChatAdapter::default()
            .stream_chat(&config(base), TEST_KEY, &request(), &cancel, &mut |event| {
                events.push(event)
            })
            .unwrap();
        let _ = handle.join();
        assert!(matches!(events.first(), Some(StreamEvent::Started { .. })));
        assert!(matches!(events.last(), Some(StreamEvent::Completed { .. })));
        let text: String = events
            .iter()
            .filter_map(|event| match event {
                StreamEvent::Delta { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(text, "Hello");
        assert!(events
            .iter()
            .any(|e| matches!(e, StreamEvent::Usage { .. })));
    }

    #[test]
    fn cancellation_emits_cancelled_event() {
        let body = concat!(
            "data: {\"choices\":[{\"delta\":{\"content\":\"first\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"second\"}}]}\n\n",
            "data: [DONE]\n\n"
        );
        let (base, handle) = start_mock_server(200, "text/event-stream", body);
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_clone = cancel.clone();
        let mut events = Vec::new();
        let err = OpenAiChatAdapter::default()
            .stream_chat(&config(base), TEST_KEY, &request(), &cancel, &mut |event| {
                if matches!(event, StreamEvent::Delta { .. }) {
                    cancel_clone.store(true, Ordering::SeqCst);
                }
                events.push(event);
            })
            .unwrap_err();
        let _ = handle.join();
        assert_eq!(err.category, ProviderErrorCategory::Cancelled);
        assert!(events
            .iter()
            .any(|e| matches!(e, StreamEvent::Cancelled { .. })));
    }

    #[test]
    fn validate_config_checks_models_endpoint() {
        let (base, handle) = start_mock_server(200, "application/json", r#"{"data":[]}"#);
        let adapter = OpenAiChatAdapter::default();
        assert_eq!(
            adapter.validate_config(&config(base), TEST_KEY).unwrap(),
            ConnectionStatus::Connected
        );
        let captured = handle.join().unwrap();
        assert!(captured.starts_with("GET /v1/models "));
    }
}
