# Product Scope

## 1. Product definition

ModelRadar discovers and maintains an evidence-backed catalog of free and free-tier LLM access. It monitors the real-world availability of those services, informs users when meaningful changes occur, and provides a user-controlled way to connect and switch between providers.

The product is a resource intelligence platform first and an API gateway second.

## 2. Target users

- Developers who want to find and compare free LLM API access.
- AI-agent and coding-tool users who need to switch providers without repeatedly editing configuration.
- Self-hosters who want to compare hosted free tiers with locally runnable open models.
- Maintainers who need trustworthy, current information about provider limits and availability.

## 3. Core user journeys

### Discover a model

1. Open the model catalog.
2. Filter by access type, provider, region, API availability, capability, and verification status.
3. Open a model detail page.
4. Review official evidence, limits, eligibility requirements, and last verification time.
5. Save or connect the model if desired.

### Understand whether it is really free

1. Read the free-access classification.
2. Review request/token quotas and reset periods when documented.
3. Check whether a credit card, phone verification, new account, or specific region is required.
4. Distinguish official policy from observed behavior.
5. See when the information was last checked and how confident the system is.

### Receive a meaningful change notification

1. Subscribe to a provider, model, or change category.
2. ModelRadar detects a material change or monitoring incident.
3. The system deduplicates and classifies the event.
4. The user receives an in-app notification or a configured external notification.
5. The event links to its evidence and change history.

### Switch models

1. Add a provider credential locally.
2. Select a model or routing policy.
3. Test the connection with explicit user action.
4. Use a unified API endpoint or supported client integration.
5. Inspect routing decisions, failures, and usage without exposing secrets.

## 4. Free-access taxonomy

| Value | Definition | User-facing treatment |
| --- | --- | --- |
| free_tier | Ongoing free allowance documented by the provider | Free tier |
| free_limited | Free access with restrictive or conditional quotas | Limited free |
| trial | Temporary credits or promotional access | Trial; never label permanent free |
| local_open_model | Open-weight model requiring user-provided compute | Local; compute costs apply |
| free_web_only | Free browser/chat access without a supported free API | Web only; not API-connectable |
| unknown | Evidence is missing, stale, or contradictory | Unverified |

The taxonomy describes access conditions, not model quality. A model can be capable but unavailable to a user because of region, account, or quota restrictions.

## 5. Functional requirements

### P0 — foundation

- Provider and model records with stable identifiers.
- Evidence records containing source URL, source type, observed content or normalized facts, retrieval time, and validity status.
- Explicit free-access taxonomy.
- Region and account eligibility fields.
- Last-checked timestamps and verification status.
- Search and filtering over the catalog.
- A clear distinction between provider claims and ModelRadar observations.
- Safe handling of credentials: secrets must not be part of public catalog data, logs, or repository files.

### P1 — monitoring and notifications

- Scheduled checks for official pricing/documentation changes.
- Availability probes with configurable frequency and provider-aware limits.
- Latency and error measurements with region and timestamp.
- Incident lifecycle: detected, confirmed, recovered, and dismissed.
- Notification subscriptions, deduplication, and delivery history.
- Manual re-check and correction workflow.

### P2 — unified access and routing

- User-managed provider credentials.
- Provider adapters with normalized request/response behavior.
- Manual model selection.
- Explicit fallback configuration and failure handling.
- OpenAI-compatible gateway where technically appropriate.
- Usage and routing audit trail with secrets and sensitive prompt content excluded by default.

### P3 — recommendation

- Task-aware model recommendations based on capability, latency, reliability, region, and current free limits.
- User-defined preferences and routing policies.
- Confidence-aware ranking and explanations.
- Evaluation harness for quality and performance comparisons.

## 6. Non-goals and boundaries

- Do not bypass provider rate limits, account checks, geographic restrictions, or terms of service.
- Do not automate account creation or obtain credentials on behalf of users.
- Do not claim that a service is free based only on a community list or an old announcement.
- Do not probe a provider using a user's credential without explicit consent.
- Do not treat a free web UI as a free API.
- Do not promise compatibility with a client until an integration test demonstrates it.
- Do not proxy or store user prompts by default when a direct provider connection is possible.

## 7. Data quality and trust

Every volatile claim should have:
- A source URL and source category.
- A checked-at timestamp.
- A region or an explicit global/unknown value.
- A status such as confirmed, provider-stated, observed, stale, or disputed.
- A confidence level with an explanation.
- A change history.

Official provider documentation and pricing pages take precedence. Community sources can identify candidates, but should not independently establish a definitive free-tier claim.

## 8. MVP acceptance criteria

The first usable release is acceptable when:

1. A user can browse and filter a catalog of providers and models.
2. Each listed model has an explicit access classification.
3. Every volatile free-tier claim links to evidence and displays its last-checked time.
4. Region and account requirements are visible or marked unknown.
5. The system does not misrepresent trials, local compute, or web-only access as free API access.
6. Stale or contradictory records are visibly marked.
7. No credential is required to browse the public catalog.
8. Automated documentation and data-schema checks pass in CI.
