export type AccessType =
  | "api"
  | "web"
  | "local_runtime"
  | "desktop_app"
  | "third_party_hosted_api";

export type FreeType =
  | "free_tier"
  | "free_limited"
  | "trial"
  | "local_open_model"
  | "free_web_only"
  | "unknown";

export type VerificationStatus =
  | "verified"
  | "provider_stated"
  | "unverified"
  | "stale"
  | "disputed";

export type ServiceStatus =
  | "available"
  | "degraded"
  | "unavailable"
  | "not_checked"
  | "unknown";

export type EligibilityStatus =
  | "eligible"
  | "ineligible"
  | "conditional"
  | "unknown";

export type QuotaStatus =
  | "available"
  | "near_limit"
  | "exhausted"
  | "unknown";

export type ApiProtocol =
  | "openai_chat"
  | "openai_responses"
  | "anthropic_messages"
  | "custom";

export type Capability =
  | "chat"
  | "tool_calling"
  | "json_mode"
  | "image_input"
  | "audio_input"
  | "audio_output"
  | "embeddings"
  | "code"
  | "reasoning";

export type SourceType =
  | "official_pricing"
  | "official_docs"
  | "official_announcement"
  | "community"
  | "other_public_source";

export type SubjectType = "provider" | "model" | "access_option";

export type EvidenceStatus =
  | "verified"
  | "provider_stated"
  | "unverified"
  | "stale"
  | "disputed";

export type Quota = {
  period: "daily" | "weekly" | "monthly" | "one_time" | "per_minute" | "unknown";
  requests: number | null;
  tokens: number | null;
  rpm: number | null;
  tpm: number | null;
  reset_timezone: string | null;
  notes: string | null;
};

export type Provider = {
  provider_id: string;
  name: string;
  official_url: string;
  docs_url: string | null;
  pricing_url: string | null;
  status: "active" | "deprecated" | "unknown";
  updated_at: string | null;
};

export type Model = {
  model_id: string;
  name: string;
  provider_id: string;
  description: string | null;
  capabilities: Capability[];
  context_window: number | null;
  input_modalities: string[];
  output_modalities: string[];
  lifecycle_status: "active" | "deprecated" | "retired" | "unknown";
  updated_at: string | null;
};

export type AccessOption = {
  access_option_id: string;
  model_id: string;
  provider_id: string;
  access_type: AccessType;
  free_type: FreeType;
  official_url: string;
  api_protocol: ApiProtocol | null;
  base_url: string | null;
  quota: Quota | null;
  regions: string[];
  account_requirement: string | null;
  verification_status: VerificationStatus;
  service_status: ServiceStatus;
  eligibility_status: EligibilityStatus;
  quota_status: QuotaStatus;
  last_verified_at: string | null;
  evidence_ids: string[];
  confidence: number | null;
  updated_at: string | null;
};

export type EvidenceRecord = {
  evidence_id: string;
  subject_type: SubjectType;
  subject_id: string;
  source_url: string;
  source_type: SourceType;
  claim: string;
  evidence_status: EvidenceStatus;
  checked_at: string | null;
  region: string | null;
  notes: string | null;
};

export type CatalogListItem = {
  model_id: string;
  model_name: string;
  provider_id: string;
  provider_name: string;
  access_option_id: string;
  access_type: AccessType;
  free_type: FreeType;
  verification_status: VerificationStatus;
  service_status: ServiceStatus;
  regions: string[];
  capabilities: Capability[];
  last_verified_at: string | null;
};

export type CatalogDetail = {
  model: Model;
  providers: Provider[];
  access_options: AccessOption[];
  evidence: EvidenceRecord[];
};

export type CatalogQuery = {
  text: string | null;
  provider_id: string | null;
  free_type: FreeType | null;
  region: string | null;
  capability: Capability | null;
  verification_status: VerificationStatus | null;
  limit: number;
  offset: number;
};

export type CatalogSyncState = {
  last_successful_sync: string | null;
  last_error: string | null;
  last_attempt_at: string | null;
};

export type CatalogSyncStatus = {
  catalog_version: number | null;
  source_url: string;
  state: CatalogSyncState;
};

export type SyncReport = {
  catalog_version: number;
  providers: number;
  models: number;
  access_options: number;
  completed_at: string;
};

export type LibraryTargetType = "model" | "access_option";

export type LibraryItem = {
  target_type: LibraryTargetType;
  target_id: string;
  is_favorite: boolean;
  note: string | null;
  tags: string[];
  updated_at: string;
};

export type AppInfo = {
  name: string;
  version: string;
  platform: string;
};

export type ProviderConfigDraft = {
  provider_id: string;
  display_name: string;
  base_url: string;
  protocol: ApiProtocol;
  allow_local_http: boolean;
};

export type ProviderConfigView = {
  config_id: string;
  provider_id: string;
  display_name: string;
  base_url: string;
  protocol: ApiProtocol;
  enabled: boolean;
  has_credential: boolean;
  updated_at: string;
};

export type ConnectionStatus =
  | "connected"
  | "authentication_failed"
  | "forbidden"
  | "not_found"
  | "rate_limited"
  | "server_error"
  | "timeout"
  | "network_error";

export type ChatRole = "system" | "user" | "assistant";

export type ChatMessage = {
  role: ChatRole;
  content: string;
};

export type ChatRequest = {
  request_id: string;
  model_id: string;
  messages: ChatMessage[];
  temperature: number | null;
  max_output_tokens: number | null;
};

export type ChatResponse = {
  request_id: string;
  model_id: string;
  content: string;
  usage: {
    prompt_tokens: number | null;
    completion_tokens: number | null;
    total_tokens: number | null;
  } | null;
};

export type StreamEvent =
  | { type: "started"; request_id: string }
  | { type: "delta"; request_id: string; text: string }
  | { type: "usage"; request_id: string; usage: NonNullable<ChatResponse["usage"]> }
  | { type: "completed"; request_id: string }
  | {
      type: "failed";
      request_id: string;
      error: {
        category: string;
        retryable: boolean;
        user_message: string;
        safe_diagnostic: string;
      };
    }
  | { type: "cancelled"; request_id: string };

export type ActiveModelRef = {
  provider_config_id: string;
  model_id: string;
};
