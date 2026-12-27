use crate::enums::*;
use crate::models::*;
use crate::validation::*;

fn base_option() -> AccessOption {
    AccessOption {
        access_option_id: "openai-gpt-mini-api".to_owned(),
        model_id: "gpt-mini".to_owned(),
        provider_id: "openai".to_owned(),
        access_type: AccessType::Api,
        free_type: FreeType::Unknown,
        official_url: "https://platform.openai.com/docs/api-reference/chat".to_owned(),
        api_protocol: Some(ApiProtocol::OpenaiChat),
        base_url: Some("https://api.openai.com/v1".to_owned()),
        quota: Some(Quota::unknown()),
        regions: Vec::new(),
        account_requirement: None,
        verification_status: VerificationStatus::Unverified,
        service_status: ServiceStatus::NotChecked,
        eligibility_status: EligibilityStatus::Unknown,
        quota_status: QuotaStatus::Unknown,
        last_verified_at: None,
        evidence_ids: Vec::new(),
        confidence: None,
        updated_at: Some("2026-12-27T00:00:00Z".to_owned()),
    }
}

fn base_catalog() -> Catalog {
    Catalog {
        manifest: CatalogManifest {
            catalog_version: 1,
            schema_version: SUPPORTED_SCHEMA_VERSION.to_owned(),
            generated_at: Some("2026-12-27T00:00:00Z".to_owned()),
            files: ALLOWED_MANIFEST_PATHS
                .iter()
                .map(|path| ManifestFile {
                    path: (*path).to_owned(),
                    sha256: "0".repeat(64),
                    size_bytes: 100,
                })
                .collect(),
        },
        providers: vec![
            Provider {
                provider_id: "openai".to_owned(),
                name: "OpenAI".to_owned(),
                official_url: "https://openai.com/".to_owned(),
                docs_url: None,
                pricing_url: None,
                status: ProviderStatus::Active,
                updated_at: None,
            },
            Provider {
                provider_id: "alt-provider".to_owned(),
                name: "Alternate Provider".to_owned(),
                official_url: "https://alt.example.com/".to_owned(),
                docs_url: None,
                pricing_url: None,
                status: ProviderStatus::Active,
                updated_at: None,
            },
        ],
        models: vec![Model {
            model_id: "gpt-mini".to_owned(),
            name: "GPT Mini".to_owned(),
            provider_id: "openai".to_owned(),
            description: None,
            capabilities: vec![Capability::Chat],
            context_window: None,
            input_modalities: vec![Modality::Text],
            output_modalities: vec![Modality::Text],
            lifecycle_status: ModelLifecycleStatus::Unknown,
            updated_at: None,
        }],
        access_options: vec![base_option()],
        evidence: vec![EvidenceRecord {
            evidence_id: "ev-official-docs".to_owned(),
            subject_type: SubjectType::AccessOption,
            subject_id: "openai-gpt-mini-api".to_owned(),
            source_url: "https://platform.openai.com/docs/api-reference/chat".to_owned(),
            source_type: SourceType::OfficialDocs,
            claim: "Official API reference.".to_owned(),
            evidence_status: EvidenceStatus::Unverified,
            checked_at: None,
            region: None,
            notes: None,
        }],
        changelog: vec![ChangelogEntry {
            catalog_version: 1,
            published_at: None,
            summary: "Seed catalog".to_owned(),
        }],
    }
}

#[test]
fn valid_seed_catalog_passes_validation() {
    assert!(validate_catalog(&base_catalog()).is_ok());
}

#[test]
fn stable_id_rules_reject_uppercase_and_short_ids() {
    assert!(is_valid_stable_id("openai"));
    assert!(is_valid_stable_id("gpt-4o-mini"));
    assert!(!is_valid_stable_id("ab"));
    assert!(!is_valid_stable_id("OpenAI"));
    assert!(!is_valid_stable_id("-leading"));
}

#[test]
fn one_model_supports_multiple_providers_and_access_options() {
    let mut catalog = base_catalog();
    let mut second = base_option();
    second.access_option_id = "alt-gpt-mini-api".to_owned();
    second.provider_id = "alt-provider".to_owned();
    second.free_type = FreeType::Trial;
    second.api_protocol = None;
    second.base_url = None;
    catalog.access_options.push(second);

    assert_eq!(catalog.access_options.len(), 2);
    assert!(validate_catalog(&catalog).is_ok());
}

#[test]
fn free_web_only_cannot_be_described_as_api() {
    let mut catalog = base_catalog();
    catalog.access_options[0].free_type = FreeType::FreeWebOnly;
    let errors = validate_catalog(&catalog).unwrap_err();
    assert!(errors.iter().any(|e| e.path.ends_with("free_type")));
    assert!(!catalog.access_options[0].is_confirmed_free_api());
}

#[test]
fn trial_and_local_open_model_are_never_confirmed_free_api() {
    for free_type in [FreeType::Trial, FreeType::LocalOpenModel, FreeType::Unknown] {
        let mut option = base_option();
        option.free_type = free_type;
        option.verification_status = VerificationStatus::Verified;
        assert!(!option.is_confirmed_free_api());
    }
}

#[test]
fn four_independent_status_dimensions_are_preserved() {
    let mut option = base_option();
    option.verification_status = VerificationStatus::Stale;
    option.service_status = ServiceStatus::Degraded;
    option.eligibility_status = EligibilityStatus::Conditional;
    option.quota_status = QuotaStatus::Exhausted;

    assert!(option.verification_status.needs_warning());
    assert_eq!(option.service_status, ServiceStatus::Degraded);
    assert_eq!(option.eligibility_status, EligibilityStatus::Conditional);
    assert_eq!(option.quota_status, QuotaStatus::Exhausted);
}

#[test]
fn zero_quota_is_rejected_but_null_unknown_is_accepted() {
    let mut catalog = base_catalog();
    catalog.access_options[0].quota.as_mut().unwrap().requests = Some(0);
    assert!(validate_catalog(&catalog).is_err());

    catalog.access_options[0].quota = Some(Quota::unknown());
    assert!(validate_catalog(&catalog).is_ok());
}

#[test]
fn verified_status_requires_timestamp_and_direct_verified_evidence() {
    let mut catalog = base_catalog();
    catalog.access_options[0].verification_status = VerificationStatus::Verified;
    let errors = validate_catalog(&catalog).unwrap_err();
    assert!(errors.iter().any(|e| e.path.ends_with("last_verified_at")));
    assert!(errors.iter().any(|e| e.path.ends_with("evidence_ids")));

    catalog.access_options[0].last_verified_at = Some("2026-12-27T00:00:00Z".to_owned());
    catalog.access_options[0].evidence_ids = vec!["ev-official-docs".to_owned()];
    catalog.evidence[0].evidence_status = EvidenceStatus::Verified;
    catalog.evidence[0].checked_at = Some("2026-12-27T00:00:00Z".to_owned());
    assert!(validate_catalog(&catalog).is_ok());
}

#[test]
fn manifest_rejects_unknown_paths_and_bad_digests() {
    let mut catalog = base_catalog();
    catalog.manifest.files[0].path = "../secrets.json".to_owned();
    catalog.manifest.files[1].sha256 = "XYZ".to_owned();
    let errors = validate_catalog(&catalog).unwrap_err();
    assert!(errors.len() >= 3);
}

#[test]
fn enums_round_trip_as_snake_case_json() {
    assert_eq!(
        serde_json::to_string(&FreeType::FreeWebOnly).unwrap(),
        "\"free_web_only\""
    );
    assert_eq!(
        serde_json::to_string(&VerificationStatus::ProviderStated).unwrap(),
        "\"provider_stated\""
    );
    assert_eq!(
        serde_json::to_string(&AccessType::LocalRuntime).unwrap(),
        "\"local_runtime\""
    );
}
