pub mod openai_compatible;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use modelradar_credentials::{CredentialError, CredentialErrorCategory, CredentialStore};
use modelradar_domain::{ApiProtocol, ProviderConfig};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChatRequest {
    pub request_id: String,
    pub model_id: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f32>,
    pub max_output_tokens: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatResponse {
    pub request_id: String,
    pub model_id: String,
    pub content: String,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityValue {
    Supported,
    Unsupported,
    Unknown,
    ProviderSpecific,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub streaming: CapabilityValue,
    pub tool_calling: CapabilityValue,
    pub json_mode: CapabilityValue,
    pub image_input: CapabilityValue,
    pub audio_input: CapabilityValue,
    pub audio_output: CapabilityValue,
    pub usage_reporting: CapabilityValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionStatus {
    Connected,
    AuthenticationFailed,
    Forbidden,
    NotFound,
    RateLimited,
    ServerError,
    Timeout,
    NetworkError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderErrorCategory {
    InvalidConfig,
    Authentication,
    Forbidden,
    NotFound,
    RateLimited,
    Server,
    Timeout,
    Network,
    InvalidResponse,
    Cancelled,
    CredentialUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderError {
    pub category: ProviderErrorCategory,
    pub retryable: bool,
    pub user_message: String,
    pub safe_diagnostic: String,
}

impl ProviderError {
    pub fn new(
        category: ProviderErrorCategory,
        retryable: bool,
        user_message: impl Into<String>,
        safe_diagnostic: impl Into<String>,
    ) -> Self {
        Self {
            category,
            retryable,
            user_message: user_message.into(),
            safe_diagnostic: safe_diagnostic.into(),
        }
    }

    pub fn from_credential(err: &CredentialError) -> Self {
        Self::new(
            ProviderErrorCategory::CredentialUnavailable,
            err.category == CredentialErrorCategory::BackendUnavailable,
            err.user_message.clone(),
            err.safe_diagnostic.clone(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamEvent {
    Started {
        request_id: String,
    },
    Delta {
        request_id: String,
        text: String,
    },
    Usage {
        request_id: String,
        usage: Usage,
    },
    Completed {
        request_id: String,
    },
    Failed {
        request_id: String,
        error: ProviderError,
    },
    Cancelled {
        request_id: String,
    },
}

impl StreamEvent {
    pub fn request_id(&self) -> &str {
        match self {
            Self::Started { request_id }
            | Self::Delta { request_id, .. }
            | Self::Usage { request_id, .. }
            | Self::Completed { request_id }
            | Self::Failed { request_id, .. }
            | Self::Cancelled { request_id } => request_id,
        }
    }
}

pub trait ProviderAdapter: Send + Sync {
    fn provider_id(&self) -> &'static str;
    fn supported_protocols(&self) -> Vec<ApiProtocol>;
    fn capabilities(&self) -> ProviderCapabilities;

    fn validate_config(
        &self,
        config: &ProviderConfig,
        api_key: &str,
    ) -> Result<ConnectionStatus, ProviderError>;

    fn chat(
        &self,
        config: &ProviderConfig,
        api_key: &str,
        request: &ChatRequest,
    ) -> Result<ChatResponse, ProviderError>;

    fn stream_chat(
        &self,
        config: &ProviderConfig,
        api_key: &str,
        request: &ChatRequest,
        cancel: &Arc<AtomicBool>,
        on_event: &mut dyn FnMut(StreamEvent),
    ) -> Result<(), ProviderError>;
}

pub struct ProviderRegistry {
    adapters: HashMap<ApiProtocol, Box<dyn ProviderAdapter>>,
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl ProviderRegistry {
    pub fn new() -> Self {
        let mut adapters: HashMap<ApiProtocol, Box<dyn ProviderAdapter>> = HashMap::new();
        let openai = Box::new(openai_compatible::OpenAiChatAdapter::default());
        for protocol in openai.supported_protocols() {
            adapters.insert(
                protocol,
                Box::new(openai_compatible::OpenAiChatAdapter::default()),
            );
        }
        Self { adapters }
    }

    pub fn get(&self, protocol: ApiProtocol) -> Option<&dyn ProviderAdapter> {
        self.adapters.get(&protocol).map(|boxed| boxed.as_ref())
    }
}

/// Coordinates credential lookup and provider dispatch. UI never reads secrets directly.
pub struct ModelRuntime {
    registry: ProviderRegistry,
}

impl ModelRuntime {
    pub fn new(registry: ProviderRegistry) -> Self {
        Self { registry }
    }

    pub fn test_connection(
        &self,
        config: &ProviderConfig,
        credentials: &dyn CredentialStore,
    ) -> Result<ConnectionStatus, ProviderError> {
        let secret = self.read_secret(config, credentials)?;
        let adapter = self.adapter_for(config)?;
        adapter.validate_config(config, &secret)
    }

    pub fn chat(
        &self,
        config: &ProviderConfig,
        request: &ChatRequest,
        credentials: &dyn CredentialStore,
    ) -> Result<ChatResponse, ProviderError> {
        let secret = self.read_secret(config, credentials)?;
        let adapter = self.adapter_for(config)?;
        adapter.chat(config, &secret, request)
    }

    pub fn stream_chat(
        &self,
        config: &ProviderConfig,
        request: &ChatRequest,
        credentials: &dyn CredentialStore,
        cancel: &Arc<AtomicBool>,
        on_event: &mut dyn FnMut(StreamEvent),
    ) -> Result<(), ProviderError> {
        let secret = self.read_secret(config, credentials)?;
        let adapter = self.adapter_for(config)?;
        adapter.stream_chat(config, &secret, request, cancel, on_event)
    }

    fn read_secret(
        &self,
        config: &ProviderConfig,
        credentials: &dyn CredentialStore,
    ) -> Result<String, ProviderError> {
        let reference =
            modelradar_credentials::CredentialRef::for_provider_config(&config.config_id)
                .map_err(|err| ProviderError::from_credential(&err))?;
        if reference.as_str() != config.credential_ref {
            return Err(ProviderError::new(
                ProviderErrorCategory::InvalidConfig,
                false,
                "Configuration credential reference is inconsistent.",
                "credential_ref_mismatch",
            ));
        }
        credentials
            .get(&reference)
            .map_err(|err| ProviderError::from_credential(&err))
    }

    fn adapter_for(&self, config: &ProviderConfig) -> Result<&dyn ProviderAdapter, ProviderError> {
        if !config.enabled {
            return Err(ProviderError::new(
                ProviderErrorCategory::InvalidConfig,
                false,
                "Provider configuration is disabled.",
                "provider_disabled",
            ));
        }
        self.registry.get(config.protocol).ok_or_else(|| {
            ProviderError::new(
                ProviderErrorCategory::InvalidConfig,
                false,
                "This API protocol is not supported in V1.0.",
                "unsupported_protocol",
            )
        })
    }
}

pub struct CancelRegistry {
    flags: std::sync::Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl Default for CancelRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl CancelRegistry {
    pub fn new() -> Self {
        Self {
            flags: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub fn register(&self, request_id: String) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut map) = self.flags.lock() {
            map.insert(request_id, flag.clone());
        }
        flag
    }

    pub fn cancel(&self, request_id: &str) -> bool {
        self.flags
            .lock()
            .ok()
            .and_then(|map| map.get(request_id).cloned())
            .map(|flag| {
                flag.store(true, Ordering::SeqCst);
                true
            })
            .unwrap_or(false)
    }

    pub fn unregister(&self, request_id: &str) {
        if let Ok(mut map) = self.flags.lock() {
            map.remove(request_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_exposes_only_openai_chat_in_v1() {
        let registry = ProviderRegistry::new();
        assert!(registry.get(ApiProtocol::OpenaiChat).is_some());
        assert!(registry.get(ApiProtocol::AnthropicMessages).is_none());
        assert!(registry.get(ApiProtocol::OpenaiResponses).is_none());
    }

    #[test]
    fn cancel_registry_marks_only_requested_id() {
        let registry = CancelRegistry::new();
        let first = registry.register("req-1".to_owned());
        let second = registry.register("req-2".to_owned());
        assert!(registry.cancel("req-1"));
        assert!(first.load(Ordering::SeqCst));
        assert!(!second.load(Ordering::SeqCst));
        assert!(!registry.cancel("missing"));
    }
}
