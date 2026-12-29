use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessType {
    Api,
    Web,
    LocalRuntime,
    DesktopApp,
    ThirdPartyHostedApi,
}

impl AccessType {
    pub fn is_api(self) -> bool {
        matches!(self, Self::Api | Self::ThirdPartyHostedApi)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreeType {
    FreeTier,
    FreeLimited,
    Trial,
    LocalOpenModel,
    FreeWebOnly,
    Unknown,
}

impl FreeType {
    /// Only explicitly documented ongoing free API categories may be presented as free API.
    pub fn is_free_api_category(self) -> bool {
        matches!(self, Self::FreeTier | Self::FreeLimited)
    }

    pub fn display_key(self) -> &'static str {
        match self {
            Self::FreeTier => "catalog.freeType.free_tier",
            Self::FreeLimited => "catalog.freeType.free_limited",
            Self::Trial => "catalog.freeType.trial",
            Self::LocalOpenModel => "catalog.freeType.local_open_model",
            Self::FreeWebOnly => "catalog.freeType.free_web_only",
            Self::Unknown => "catalog.freeType.unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    Verified,
    ProviderStated,
    Unverified,
    Stale,
    Disputed,
}

impl VerificationStatus {
    pub fn needs_warning(self) -> bool {
        matches!(self, Self::Unverified | Self::Stale | Self::Disputed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStatus {
    Available,
    Degraded,
    Unavailable,
    NotChecked,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EligibilityStatus {
    Eligible,
    Ineligible,
    Conditional,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaStatus {
    Available,
    NearLimit,
    Exhausted,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiProtocol {
    OpenaiChat,
    OpenaiResponses,
    AnthropicMessages,
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderStatus {
    Active,
    Deprecated,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelLifecycleStatus {
    Active,
    Deprecated,
    Retired,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Chat,
    ToolCalling,
    JsonMode,
    ImageInput,
    AudioInput,
    AudioOutput,
    Embeddings,
    Code,
    Reasoning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceStatus {
    Verified,
    ProviderStated,
    Unverified,
    Stale,
    Disputed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    OfficialPricing,
    OfficialDocs,
    OfficialAnnouncement,
    Community,
    OtherPublicSource,
}

impl SourceType {
    pub fn is_official(self) -> bool {
        matches!(
            self,
            Self::OfficialPricing | Self::OfficialDocs | Self::OfficialAnnouncement
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubjectType {
    Provider,
    Model,
    AccessOption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modality {
    Text,
    Image,
    Audio,
    Video,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaPeriod {
    Daily,
    Weekly,
    Monthly,
    OneTime,
    PerMinute,
    Unknown,
}
