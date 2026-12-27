use serde::{Deserialize, Serialize};
use url::Url;

use crate::enums::ApiProtocol;
use crate::validation::{is_valid_stable_id, ValidationError};

/// Stored provider configuration metadata. Contains a credential reference only,
/// never an API key or any other secret.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub config_id: String,
    pub provider_id: String,
    pub display_name: String,
    pub base_url: String,
    pub protocol: ApiProtocol,
    pub credential_ref: String,
    pub enabled: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Redacted view returned to the UI. No secret value is ever present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfigView {
    pub config_id: String,
    pub provider_id: String,
    pub display_name: String,
    pub base_url: String,
    pub protocol: ApiProtocol,
    pub enabled: bool,
    pub has_credential: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfigDraft {
    pub provider_id: String,
    pub display_name: String,
    pub base_url: String,
    pub protocol: ApiProtocol,
    pub allow_local_http: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveModelRef {
    pub provider_config_id: String,
    pub model_id: String,
}

fn is_disallowed_ipv4(host: &str) -> bool {
    let Ok(address) = host.parse::<std::net::Ipv4Addr>() else {
        return false;
    };
    let octets = address.octets();
    octets[0] == 0
        || octets[0] == 10
        || octets[0] == 127
        || octets[0] == 169 && octets[1] == 254
        || octets[0] == 172 && (16..=31).contains(&octets[1])
        || octets[0] == 192 && octets[1] == 168
        || octets[0] >= 224
}

fn is_localhost(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "[::1]" | "::1")
}

fn is_disallowed_ipv6(host: &str) -> bool {
    let trimmed = host.trim_start_matches('[').trim_end_matches(']');
    let Ok(address) = trimmed.parse::<std::net::Ipv6Addr>() else {
        return false;
    };
    !address.is_loopback()
}

/// Validates a provider Base URL against HTTPS, redirect/SSRF and local-model policies.
/// Returns a canonical URL ending in `/`.
pub fn validate_provider_base_url(
    raw: &str,
    allow_local_http: bool,
) -> Result<String, Vec<ValidationError>> {
    let mut errors = Vec::new();
    let parsed = match Url::parse(raw.trim()) {
        Ok(url) => url,
        Err(_) => {
            return Err(vec![ValidationError::new(
                "base_url",
                "Base URL must be a valid absolute URL.",
            )]);
        }
    };
    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    let is_http = parsed.scheme() == "http";
    let is_https = parsed.scheme() == "https";

    if !is_https && !(is_http && allow_local_http && is_localhost(&host)) {
        errors.push(ValidationError::new(
            "base_url",
            "HTTPS is required; plain HTTP is allowed only for explicitly authorized localhost models.",
        ));
    }
    if parsed.username() != "" || parsed.password().is_some() {
        errors.push(ValidationError::new(
            "base_url",
            "Credentials must not be embedded in the Base URL.",
        ));
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        errors.push(ValidationError::new(
            "base_url",
            "Base URL must not contain query parameters or fragments.",
        ));
    }
    if !(allow_local_http && is_localhost(&host))
        && (is_disallowed_ipv4(&host)
            || is_disallowed_ipv6(&host)
            || host.ends_with(".local")
            || host.ends_with(".internal")
            || host == "metadata.google.internal")
    {
        errors.push(ValidationError::new(
            "base_url",
            "Private, loopback, link-local and metadata hosts are blocked.",
        ));
    }
    if host.is_empty() {
        errors.push(ValidationError::new(
            "base_url",
            "Base URL host is missing.",
        ));
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    let mut canonical = parsed;
    canonical.set_query(None);
    canonical.set_fragment(None);
    if !canonical.path().ends_with('/') {
        let path = format!("{}/", canonical.path());
        canonical.set_path(&path);
    }
    Ok(canonical.to_string())
}

pub fn validate_provider_config_draft(
    draft: &ProviderConfigDraft,
) -> Result<String, Vec<ValidationError>> {
    let mut errors = Vec::new();
    if !is_valid_stable_id(&draft.provider_id) {
        errors.push(ValidationError::new(
            "provider_id",
            "Provider identifier must be 3-64 lowercase alphanumeric or hyphen characters.",
        ));
    }
    let name = draft.display_name.trim();
    if name.is_empty() || name.len() > 120 {
        errors.push(ValidationError::new(
            "display_name",
            "Display name must be 1-120 characters.",
        ));
    }
    match validate_provider_base_url(&draft.base_url, draft.allow_local_http) {
        Ok(canonical) => {
            if draft.protocol != ApiProtocol::OpenaiChat && !draft.allow_local_http {
                errors.push(ValidationError::new(
                    "protocol",
                    "Only openai_chat is supported in V1.0.",
                ));
            }
            if errors.is_empty() {
                return Ok(canonical);
            }
        }
        Err(mut url_errors) => errors.append(&mut url_errors),
    }
    Err(errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(base_url: &str, allow_local_http: bool) -> ProviderConfigDraft {
        ProviderConfigDraft {
            provider_id: "openai".to_owned(),
            display_name: "My OpenAI".to_owned(),
            base_url: base_url.to_owned(),
            protocol: ApiProtocol::OpenaiChat,
            allow_local_http,
        }
    }

    #[test]
    fn accepts_public_https_and_canonicalizes_path() {
        assert_eq!(
            validate_provider_config_draft(&draft("https://api.openai.com/v1", false)).unwrap(),
            "https://api.openai.com/v1/"
        );
    }

    #[test]
    fn rejects_http_unless_explicit_localhost_opt_in() {
        assert!(
            validate_provider_config_draft(&draft("http://api.example.com/v1", false)).is_err()
        );
        assert!(
            validate_provider_config_draft(&draft("http://127.0.0.1:11434/v1", false)).is_err()
        );
        assert!(validate_provider_config_draft(&draft("http://127.0.0.1:11434/v1", true)).is_ok());
    }

    #[test]
    fn blocks_private_metadata_and_embedded_credentials() {
        for url in [
            "https://10.0.0.5/v1",
            "https://192.168.1.10/v1",
            "https://169.254.169.254/latest/meta-data",
            "https://metadata.google.internal/v1",
            "https://model.internal/v1",
            "https://user:pass@api.example.com/v1",
            "https://api.example.com/v1?key=abc",
        ] {
            assert!(
                validate_provider_base_url(url, true).is_err(),
                "should reject {url}"
            );
        }
    }

    #[test]
    fn rejects_unsupported_protocol_in_v1() {
        let mut value = draft("https://api.openai.com/v1", false);
        value.protocol = ApiProtocol::AnthropicMessages;
        let errors = validate_provider_config_draft(&value).unwrap_err();
        assert!(errors.iter().any(|e| e.path == "protocol"));
    }
}
