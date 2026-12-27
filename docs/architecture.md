# Architecture

## 1. Architecture goals

- Local-first for the initial developer experience.
- Provider-neutral domain model; provider-specific behavior isolated behind adapters.
- Evidence and provenance are first-class data, not free-form notes.
- Discovery, verification, monitoring, notifications, and routing are separate capabilities.
- Secrets remain user-controlled and are never part of public catalog records.
- Components can evolve independently without requiring a distributed system in the MVP.

## 2. Logical components

| Component | Responsibility |
| --- | --- |
| Catalog | Providers, models, capabilities, access classifications |
| Source registry | Official and community source definitions |
| Discovery | Candidate extraction from approved sources |
| Evidence | Source snapshots, normalized claims, timestamps, provenance |
| Verification | Policy checks, freshness, conflict detection, confidence |
| Monitor | Availability probes, latency, error and quota observations |
| Change detector | Compare observations and identify material changes |
| Notification | Subscriptions, deduplication, delivery adapters |
| Credential vault | Local encrypted provider credentials |
| Provider adapters | Authentication and request/response normalization |
| Router | Manual selection and policy-based fallback |
| UI/API | Catalog, monitoring, settings, notifications, gateway access |

## 3. Data flow

1. Source registry schedules a source check.
2. Discovery fetches only approved public sources and records retrieval metadata.
3. Parsers extract candidate provider/model facts.
4. Verification compares extracted claims with current records and evidence.
5. Material changes are stored as versioned observations.
6. Monitor performs provider-compliant health checks where permitted.
7. Change detector creates events and deduplicates repeated signals.
8. Notification delivers events to subscribed users.
9. Router uses only configured, eligible provider adapters and records a safe decision trace.

Discovery must not silently promote an unverified candidate to a confirmed free API.

## 4. Proposed implementation direction

The following is a proposal for the MVP, not a claim that these technologies are already implemented:

- Backend: Python with FastAPI.
- Persistence: SQLite for a single-user/local-first MVP; PostgreSQL when multi-user or hosted deployment is introduced.
- UI: React with TypeScript.
- Background work: a lightweight scheduler initially; introduce a queue only when workload requires it.
- Provider integration: explicit adapters with contract tests.
- Packaging: Windows-friendly local installation first; Docker is optional, not a prerequisite.

A formal architecture decision record should be added before committing to framework-specific implementation.

## 5. Security boundaries

- Public catalog data and private user configuration use separate storage boundaries.
- API keys are encrypted at rest using an OS-backed or user-provided secret mechanism.
- Secrets are redacted from logs, traces, errors, and diagnostic exports.
- Provider probes use dedicated low-cost checks and respect documented limits.
- User credentials are never used for background probes unless the user opts in.
- Routing defaults to no automatic fallback until the user configures it.
- Prompt and response bodies are not retained by default.

## 6. Reliability and status semantics

Do not reduce all health to a single boolean. Keep separate dimensions:

- Policy status: current, changed, stale, disputed, unknown.
- Endpoint status: available, degraded, unavailable, not_checked, unknown.
- Eligibility: eligible, ineligible, conditional, unknown.
- Quota status: available, exhausted, near_limit, unknown.

A failed probe may indicate network or regional failure rather than provider-wide outage. Store probe region, timestamp, error category, and confidence.

## 7. Observability

Record structured events for source checks, parser failures, verification decisions, probes, notifications, and routing decisions. Never include raw credentials. Prompt content should be excluded by default.

## 8. Open architecture decisions

- Which OS-native secret store abstraction to use on Windows, macOS, and Linux.
- Whether the UI is embedded in a desktop shell or runs as a local web app.
- Which provider adapters are included in the first release.
- Whether multi-user hosted deployment is in scope.
- Which notification providers are P1 versus later.
- The exact probe policy and per-provider rate budgets.
