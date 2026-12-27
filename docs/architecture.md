# Architecture

> Status: accepted implementation direction for V0.1. This document describes the target architecture; it does not imply that every module has already been implemented.

## 1. Product and architecture boundaries

ModelRadar is a **standalone single-user Windows desktop application** for discovering, evaluating, organizing, and using AI model access options. It does not depend on a ModelRadar-operated remote business server, cloud database, account service, or model proxy. Application logic and user data remain local. Internet requests are made directly from the user's device to configured model providers or to static public catalog/source URLs. The architecture prioritizes traceable evidence, accurate access classifications, user-controlled credentials, and a small local application.

The selected V0.1 stack is:

- Desktop shell: Tauri 2.
- Frontend: React, TypeScript, and Vite.
- Application backend: Rust.
- Local persistence: SQLite, accessed only by Rust.
- Provider credentials: Windows Credential Manager for the initial Windows release.
- Public catalog updates: static versioned files (Manifest and catalog data) delivered over HTTPS and cached locally; no remote business API or user-data upload is required.

Python/FastAPI, PostgreSQL, Docker, hosted multi-user services, and distributed job queues are not part of the V0.1 implementation direction.

## 2. Runtime boundaries

### Desktop UI

React is responsible for presentation, navigation, user input, and view state. It must not access SQLite directly, store provider secrets, or call provider APIs directly. The UI uses i18next and react-i18next for localization; V0.1 supports Simplified Chinese (`zh-CN`) and English (`en`). The first launch follows the operating-system language when it is Chinese and otherwise defaults to English. A manual language choice is persisted locally. All UI copy belongs in locale resources, while provider names, model IDs, protocol fields, and API payloads remain unchanged.

### Tauri IPC and Rust application services

Tauri IPC is the only supported bridge from the frontend to privileged local operations. Rust application services running inside the desktop process own:

- Catalog queries and local persistence.
- Catalog manifest retrieval, validation, and transactional updates.
- Evidence and verification state.
- User favorites, notes, and preferences.
- Credential storage and retrieval through the operating system.
- Provider adapters, connection tests, and model requests.
- Safe diagnostics and secret redaction.

Commands exposed through IPC must validate inputs and return structured, user-safe errors. Do not expose arbitrary filesystem, shell, or network capabilities to the frontend.

### Local data and credentials

SQLite stores public catalog snapshots and non-secret user metadata. Provider secrets must be stored separately using the OS credential store; they must not be written to ordinary SQLite fields, frontend storage, source files, logs, or diagnostic exports.

Public catalog records and private user configuration must remain logically separated.

### Provider adapters and model runtime

Provider-specific authentication, request formats, streaming events, and error responses are isolated behind adapters. A shared Model Runtime coordinates user-selected model calls. The desktop UI and the future Gateway must use this same runtime rather than implementing provider calls twice.

V0.1 begins with explicitly selected provider protocols. Compatibility must be demonstrated through contract tests before it is advertised.

## 3. V0.1 data flow

1. The UI requests catalog data through typed Tauri commands.
2. Rust reads the latest valid local catalog snapshot from SQLite.
3. The user may request an online catalog update.
4. Rust downloads a static versioned Manifest and data files over HTTPS from a configured static distribution location, validates schema and integrity, and applies the update transactionally. The distribution location does not receive user-specific data.
5. The UI displays provider, model, access option, evidence, region, eligibility, quota, and freshness as separate facts.
6. When the user configures a provider, Rust stores its secret in the OS credential store.
7. A connection test or model request occurs only as a user-initiated action. Rust connects directly from the user's device to the configured provider through the shared Model Runtime and adapter; no ModelRadar proxy is involved.

A failed download must not destroy the last known-good local catalog. Unknown, stale, disputed, or unsupported information must never be silently promoted to verified free API access.

## 4. Offline behavior and network boundaries

- The application must start without internet access.
- Catalog browsing, search, filtering, local favorites, notes, and preferences use local data and remain available offline.
- Catalog refresh, official source navigation, provider connection tests, and model calls require internet access and must show actionable network errors when unavailable.
- The app must not require a remote health-check endpoint, login endpoint, telemetry endpoint, or application configuration service to start.
- Any optional diagnostics/telemetry must be disabled by default, disclose exactly what is sent, and require explicit user consent; no prompt, credential, or personal catalog data may be sent.

## 5. V0.2 Local Model Gateway boundary

The Gateway is explicitly out of scope for V0.1. V0.2 may add a local HTTP entry point for compatible external Agent clients.

The initial security boundary is loopback-only binding (127.0.0.1) plus a locally managed bearer token. No public network listener, unauthenticated proxy, remote access, or credential sharing is implied.

The Gateway must reuse the V0.1 Model Runtime, Provider Adapters, and Credential Manager. Client compatibility must be tested independently for each supported protocol and client.

## 6. Trust and safety rules

- Keep free API, free web, trial, local open-weight, and unknown access types distinct.
- Record evidence URL, source type, checked time, region, and claim.
- Keep policy status, service status, eligibility, and quota status independent.
- Never use a user's credentials for discovery or background probing without explicit consent.
- Respect provider terms, access controls, regional restrictions, and documented limits.
- Treat retrieved provider pages and catalog content as untrusted data, not executable instructions.
- Redact credentials from logs, traces, errors, and support bundles.
- Do not retain prompts or responses by default.

## 6. Reliability and testing boundaries

The implementation should be divided into testable Rust domain and application modules. Minimum automated coverage should include:

- Free-access classification and status transitions.
- Catalog schema validation and version compatibility.
- SQLite migrations and transactional catalog updates.
- Provider adapter request/response contracts and streaming normalization.
- Credential redaction and secret-storage boundaries.
- Frontend rendering and user-controlled actions.

Windows CI compilation is necessary but is not a substitute for running the application on Windows and verifying IPC, credential storage, and real provider interactions.

## 7. Architecture decisions deferred

The following are intentionally deferred until evidence or product requirements justify them:

- macOS and Linux credential-store implementations.
- Additional provider protocols beyond the first supported adapter.
- Automated discovery and large-scale crawling.
- Background monitoring that uses user credentials.
- Hosted accounts, cross-device synchronization, and multi-user deployment.
- Automatic routing, fallback, and recommendation policies.
- Local model downloading and runtime orchestration.
