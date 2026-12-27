# Roadmap

This roadmap is directional. A milestone is complete only when its acceptance criteria and tests pass. Checked items record decisions or repository work already completed; they do not imply that future product capabilities are implemented.

## M0 — Repository and product foundation

- [x] Create repository and product homepage.
- [x] Define product scope, taxonomy, and trust principles.
- [x] Select the V0.1 implementation architecture: Tauri 2, React, TypeScript, Vite, Rust, and SQLite.
- [x] Add contribution and security guidance.
- [x] Add documentation validation workflow and local validator.
- [ ] Complete baseline engineering checks and protect the main branch.

## M1 — Catalog MVP

- Provider, model, access-option, and evidence schemas.
- SQLite migrations and repository layer.
- Import a small curated set of provider records.
- Search, filter, and detail views.
- Region, account, and access-type display.
- Staleness and confidence indicators.
- Versioned online catalog update and offline read.

**Exit criteria:** catalog records are traceable to evidence and never present unknown or trial access as confirmed permanent free API access.

## M2 — Discovery and verification

- Official source connectors.
- Candidate extraction and normalization.
- Duplicate detection.
- Evidence comparison and conflict handling.
- Scheduled refresh and manual re-check.
- Change history.

**Exit criteria:** a source update can be traced from source retrieval through verification to the resulting catalog change.

## M3 — Monitoring and notifications

- Provider-compliant endpoint probes.
- Regional availability observations.
- Latency and error history.
- Incident detection and recovery.
- In-app notifications and subscriptions.
- Email, Telegram, or webhook delivery adapters.

**Exit criteria:** users receive deduplicated, evidence-linked notifications for material changes and incidents.

## M4 — Unified model access

- Local credential management.
- Provider adapter contracts.
- Connection test initiated by the user.
- Manual model selection.
- Unified API endpoint for the desktop application.
- Usage and routing diagnostics.

**Exit criteria:** supported providers pass adapter contract tests and credentials are not exposed in logs or public catalog data.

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
