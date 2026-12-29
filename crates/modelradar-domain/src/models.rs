use serde::{Deserialize, Serialize};

use crate::enums::{
    AccessType, ApiProtocol, Capability, EligibilityStatus, EvidenceStatus, FreeType, Modality,
    ModelLifecycleStatus, ProviderStatus, QuotaPeriod, QuotaStatus, ServiceStatus, SourceType,
    SubjectType, VerificationStatus,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub provider_id: String,
    pub name: String,
    pub official_url: String,
    pub docs_url: Option<String>,
    pub pricing_url: Option<String>,
    pub status: ProviderStatus,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub model_id: String,
    pub name: String,
    pub provider_id: String,
    pub description: Option<String>,
    pub capabilities: Vec<Capability>,
    pub context_window: Option<u64>,
    pub input_modalities: Vec<Modality>,
    pub output_modalities: Vec<Modality>,
    pub lifecycle_status: ModelLifecycleStatus,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quota {
    pub period: QuotaPeriod,
    pub requests: Option<u64>,
    pub tokens: Option<u64>,
    pub rpm: Option<u64>,
    pub tpm: Option<u64>,
    pub reset_timezone: Option<String>,
    pub notes: Option<String>,
}

impl Quota {
    pub fn unknown() -> Self {
        Self {
            period: QuotaPeriod::Unknown,
            requests: None,
            tokens: None,
            rpm: None,
            tpm: None,
            reset_timezone: None,
            notes: None,
        }
    }

    pub fn is_fully_unknown(&self) -> bool {
        self.period == QuotaPeriod::Unknown
            && self.requests.is_none()
            && self.tokens.is_none()
            && self.rpm.is_none()
            && self.tpm.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessOption {
    pub access_option_id: String,
    pub model_id: String,
    pub provider_id: String,
    pub access_type: AccessType,
    pub free_type: FreeType,
    pub official_url: String,
    pub api_protocol: Option<ApiProtocol>,
    pub base_url: Option<String>,
    pub quota: Option<Quota>,
    /// An empty region list means unknown, not worldwide availability.
    pub regions: Vec<String>,
    pub account_requirement: Option<String>,
    pub verification_status: VerificationStatus,
    pub service_status: ServiceStatus,
    pub eligibility_status: EligibilityStatus,
    pub quota_status: QuotaStatus,
    pub last_verified_at: Option<String>,
    pub evidence_ids: Vec<String>,
    pub confidence: Option<f64>,
    pub updated_at: Option<String>,
}

impl AccessOption {
    /// True only when the option may be presented as a confirmed free API route.
    pub fn is_confirmed_free_api(&self) -> bool {
        self.access_type.is_api()
            && self.free_type.is_free_api_category()
            && matches!(
                self.verification_status,
                VerificationStatus::Verified | VerificationStatus::ProviderStated
            )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceRecord {
    pub evidence_id: String,
    pub subject_type: SubjectType,
    pub subject_id: String,
    pub source_url: String,
    pub source_type: SourceType,
    pub claim: String,
    pub evidence_status: EvidenceStatus,
    pub checked_at: Option<String>,
    pub region: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangelogEntry {
    pub catalog_version: u64,
    pub published_at: Option<String>,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFile {
    pub path: String,
    pub sha256: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogManifest {
    pub catalog_version: u64,
    pub schema_version: String,
    pub generated_at: Option<String>,
    pub files: Vec<ManifestFile>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    pub manifest: CatalogManifest,
    pub providers: Vec<Provider>,
    pub models: Vec<Model>,
    pub access_options: Vec<AccessOption>,
    pub evidence: Vec<EvidenceRecord>,
    pub changelog: Vec<ChangelogEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogDetail {
    pub model: Model,
    pub providers: Vec<Provider>,
    pub access_options: Vec<AccessOption>,
    pub evidence: Vec<EvidenceRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogQuery {
    pub text: Option<String>,
    pub provider_id: Option<String>,
    pub free_type: Option<FreeType>,
    pub region: Option<String>,
    pub capability: Option<Capability>,
    pub verification_status: Option<VerificationStatus>,
    pub limit: u32,
    pub offset: u32,
}

impl Default for CatalogQuery {
    fn default() -> Self {
        Self {
            text: None,
            provider_id: None,
            free_type: None,
            region: None,
            capability: None,
            verification_status: None,
            limit: 50,
            offset: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogListItem {
    pub model_id: String,
    pub model_name: String,
    pub provider_id: String,
    pub provider_name: String,
    pub access_option_id: String,
    pub access_type: AccessType,
    pub free_type: FreeType,
    pub verification_status: VerificationStatus,
    pub service_status: ServiceStatus,
    pub regions: Vec<String>,
    pub capabilities: Vec<Capability>,
    pub last_verified_at: Option<String>,
}
