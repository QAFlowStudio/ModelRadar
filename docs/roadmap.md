# Roadmap

This roadmap is directional. A milestone is complete only when its acceptance criteria and tests pass. Checked items record decisions or repository work already completed; they do not imply that future product capabilities are implemented.

## M0 — Repository and product foundation

- [x] Create repository and product homepage.
- [x] Define product scope, taxonomy, and trust principles.
- [x] Select the V0.1 implementation architecture: Tauri 2, React, TypeScript, Vite, Rust, and SQLite.
- [x] Add contribution and security guidance.
- [x] Add documentation validation workflow and local validator.
- [ ] Complete baseline engineering checks and protect the main branch.

## M1 — V0.1 desktop model manager

- Provider, model, access-option, and evidence schemas.
- SQLite migrations and repository layer.
- Import a small curated set of provider records.
- Search, filter, and detail views.
- Region, account, free-access type, and verification display.
- Versioned online catalog update and offline read.
- Favorites, notes, and local provider configuration.
- Windows Credential Manager integration.
- Initial OpenAI Chat Completions-compatible provider adapter.
- User-initiated connection test, in-app conversation, streaming output, and manual model switching.

**Exit criteria:** a Windows user can browse traceable catalog records, configure a supported provider, securely store a credential, test the connection, converse with a model, and manually switch models. Automated tests cover the core domain, persistence, adapter contracts, and credential redaction.

## M2 — V0.2 Local Model Gateway

- Local HTTP Gateway with loopback-only binding by default.
- Local bearer-token authentication and token rotation.
- OpenAI Chat Completions-compatible endpoint.
- Shared Model Runtime and Provider Adapter integration.
- Client-specific compatibility tests before claiming support.

**Exit criteria:** a supported external client can connect to the local Gateway using explicit authentication, without exposing credentials or listening on public interfaces.

## M3 — Discovery and verification

- Official source connectors.
- Candidate extraction and normalization.
- Duplicate detection.
- Evidence comparison and conflict handling.
- Manual re-check and change history.
- Scheduled refresh only where source access and provider terms permit it.

**Exit criteria:** a source update can be traced from source retrieval through verification to the resulting catalog change.

## M4 — Monitoring and notifications

- Provider-compliant endpoint probes that do not use user credentials without consent.
- Regional availability observations.
- Latency and error history.
- Incident detection and recovery.
- In-app notifications and subscriptions.
- Email, Telegram, or webhook delivery adapters.

**Exit criteria:** users receive deduplicated, evidence-linked notifications for material changes and incidents.

## M5 — Intelligent recommendations

- Task/capability metadata.
- User-defined routing preferences.
- Quality, latency, reliability, and quota signals.
- Explainable model ranking.
- Configurable fallback policies.

**Exit criteria:** every recommendation explains the signals used and respects user constraints.

## Release discipline

- No client integration is advertised as supported before an automated compatibility test exists.
- No provider is labeled free without evidence and a freshness timestamp.
- No automatic routing or credential-based probe is enabled without explicit user configuration.
- Changes are developed on a dedicated branch and proposed through a pull request.
