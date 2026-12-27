# Data Model — Initial Concepts

This document defines domain concepts, not a finalized database schema. Field types and constraints will be formalized alongside implementation.

## Provider

Represents an organization or service offering model access.

Suggested fields:
- id: stable internal identifier
- name
- website_url
- api_base_url (optional; never assume it is public)
- documentation_url
- pricing_url
- terms_url
- status
- created_at / updated_at

## Model

Represents a model exposed by a provider.

Suggested fields:
- id: stable internal identifier
- provider_id
- provider_model_id
- display_name
- modalities
- context_window (optional, with source)
- capabilities
- lifecycle_status
- first_seen_at / last_seen_at

A model identifier is provider-scoped; identical display names do not imply identical models.

## AccessOffer

Represents the terms under which a user can access a model.

Suggested fields:
- provider_id / model_id
- access_type: free_tier, free_limited, trial, local_open_model, free_web_only, unknown
- api_available
- quota dimensions: requests, input tokens, output tokens, concurrency
- quota period and reset semantics
- payment_card_required
- account_requirements
- region_allowlist / region_denylist / region_unknown
- commercial_use_status
- terms_status
- valid_from / valid_until

Do not infer missing quota values as unlimited.

## Evidence

Stores the provenance for a claim.

Suggested fields:
- id
- subject_type / subject_id
- claim_type
- source_url
- source_kind: official_docs, official_pricing, official_announcement, community, observed
- retrieved_at
- published_at (optional)
- extracted_value
- excerpt_or_snapshot_reference
- verification_status
- confidence
- content_hash

Evidence snapshots must respect source terms and copyright constraints. Store normalized facts and short supporting excerpts rather than copying entire pages unnecessarily.

## Observation

Stores a time-bound runtime or policy observation.

Suggested fields:
- subject_id
- observation_type: endpoint_health, latency, error, quota_signal, policy_change
- region
- observed_at
- result
- error_category
- duration_ms
- probe_method
- confidence

Provider-reported quotas and ModelRadar-observed behavior must remain distinguishable.

## ChangeEvent

Represents a meaningful change derived from evidence or observations.

Suggested fields:
- id
- subject_type / subject_id
- event_type
- previous_value / current_value
- detected_at
- evidence_ids
- severity
- deduplication_key
- lifecycle_status

## UserSecret

Private user configuration, separate from public catalog data.

Suggested fields:
- id
- provider_id
- secret_reference
- created_at / last_validated_at
- validation_status

The secret value itself must be encrypted and must never be serialized into catalog APIs, logs, telemetry, or source control.
