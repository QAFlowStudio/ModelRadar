# Product Scope

## 1. Product definition

ModelRadar is a **standalone, single-user Windows desktop application** for discovering, evaluating, organizing, and using AI model access options. It runs its application logic and stores user data locally; it does not require a ModelRadar-operated remote business server, cloud database, account system, or model proxy. Internet access is used only when the user chooses to connect directly to a model provider API, retrieve static public catalog files, or open official source material. It makes access conditions understandable: where an option comes from, what “free” means, who can use it, what limits apply, and how to connect through a supported provider API.

The product prioritizes trustworthy resource information and user-controlled model access. Core application behavior and user data remain on the user's device. Public catalog distribution may use static HTTPS files, which are not a remote application backend. A local API Gateway for external Agent clients is a later, optional capability that runs on the user's own device; it is not a hosted service or a prerequisite for the first desktop release.

## 2. Target users

- Developers who want to find and compare free and free-tier LLM API access.
- AI-agent and coding-tool users who need to manage provider configurations and select models.
- Self-hosters who want to compare hosted free tiers with locally runnable open-weight models.
- Maintainers who need trustworthy, current information about provider limits and availability.

## 3. Core user journeys

### Discover and evaluate a model

1. Open the model catalog.
2. Filter by access type, provider, region, API availability, capability, and verification status.
3. Open a model or access-option detail.
4. Review official evidence, limits, eligibility requirements, and last verification time.
5. Save the option to a personal library if desired.

### Understand whether access is really free

1. Read the free-access classification.
2. Review request/token quotas and reset periods when documented.
3. Check whether a credit card, phone verification, new account, or specific region is required.
4. Distinguish official policy from observed behavior.
5. See when the information was last checked and whether evidence is stale or disputed.

### Configure and use a provider

1. Select a supported provider and access option.
2. Enter the user's own API credential.
3. Store the credential through the operating system's credential store.
4. Explicitly initiate a connection test.
5. Select a model and use it in the desktop application's conversation interface.
6. Manually switch between configured models.

### Connect an external Agent (V0.2)

1. Enable the local ModelRadar Gateway.
2. Create or rotate a local access token.
3. Configure a compatible external client to use the loopback endpoint.
4. Verify the specific client and protocol through an automated compatibility test.

## 4. Free-access taxonomy

| Value | Definition | User-facing treatment |
| --- | --- | --- |
| free_tier | Ongoing free allowance documented by the provider | Free tier |
| free_limited | Free access with restrictive or conditional quotas | Limited free |
| trial | Temporary credits or promotional access | Trial; never label permanent free |
| local_open_model | Open-weight model requiring user-provided compute | Local; compute costs apply |
| free_web_only | Free browser/chat access without a supported free API | Web only; not API-connectable |
| unknown | Evidence is missing, stale, or contradictory | Unverified |

The taxonomy describes access conditions, not model quality. A model can be capable but unavailable to a user because of region, account, or quota restrictions. Access type and free-access classification are separate dimensions.

## 5. Version boundaries

### V0.1 — Windows desktop model manager

V0.1 must deliver a usable desktop workflow:

- Curated model and access-option catalog with evidence and six-way free classification.
- Search, filtering, details, region and eligibility display.
- SQLite local catalog cache and offline read.
- Versioned online catalog update with validation and safe rollback to the last known-good snapshot.
- Personal favorites, notes, and provider configuration.
- Credential storage through Windows Credential Manager.
- Initial OpenAI Chat Completions-compatible provider adapter.
- User-initiated connection test, in-app conversation, streaming output, and manual model switching.

V0.1 does not include a local HTTP Gateway, external Agent compatibility commitments, large-scale crawling, automated account creation, local model downloading, hosted accounts, or automatic model routing.

### V0.2 — Local Model Gateway

V0.2 adds an authenticated local HTTP entry point for supported external Agent clients. It must reuse the V0.1 Model Runtime, Provider Adapters, and Credential Manager. It must default to loopback-only access and require a local bearer token.

Client compatibility is claimed only after a client-specific automated compatibility test passes.

### Later versions

Expanded source discovery, monitoring, notifications, cross-platform credential stores, recommendations, and routing policies are considered only after the V0.1 and V0.2 foundations are stable.

## 6. Deployment model and non-goals

- Single-user local installation; no ModelRadar account registration or remote identity service.
- No ModelRadar-operated application backend, cloud database, user-data synchronization service, model proxy, or server-side task queue.
- Local SQLite, user preferences, favorites, notes, and provider configuration remain on the device.
- Static public catalog files may be distributed over HTTPS (for example, from a static site or release asset). The distribution endpoint does not receive user data and does not execute application business logic.
- Provider requests go directly from the user's device to the configured provider endpoint.
- When offline, the application can still start and browse the last valid local catalog; online model calls and catalog refresh are unavailable until connectivity returns.

## 7. Non-goals and safety boundaries

- Do not bypass provider rate limits, account checks, geographic restrictions, or terms of service.
- Do not automate account creation or obtain credentials on behalf of users.
- Do not claim that a service is free based only on a community list or an old announcement.
- Do not probe a provider using a user's credential without explicit consent.
- Do not treat a free web UI as a free API.
- Do not promise compatibility with a client until an integration test demonstrates it.
- Do not proxy or store user prompts by default when a direct provider connection is possible.
- Do not expose provider secrets to the frontend, public catalog, logs, or diagnostics.

## 8. Data quality and trust

Every volatile claim should have:

- A source URL and source category.
- A checked-at timestamp.
- A region or an explicit unknown value.
- A status such as confirmed, provider-stated, observed, stale, or disputed.
- A confidence level with an explanation.
- A change history.

Official provider documentation and pricing pages take precedence. Community sources can identify candidates, but should not independently establish a definitive free-tier claim. Policy status, service status, user eligibility, and quota status must remain independent.

## 9. V0.1 acceptance criteria

The first usable release is acceptable when:

1. A user can browse, search, and filter a curated catalog of providers, models, and access options.
2. Each access option has an explicit free classification and access type.
3. Volatile free-tier claims link to evidence and display their last-checked time.
4. Region and account requirements are visible or marked unknown.
5. Stale or contradictory records are visibly marked and never silently promoted to verified.
6. The catalog is available from the last known-good local snapshot when offline.
7. A user can save favorites and configure a supported provider.
8. Provider credentials are stored outside ordinary application data and are never exposed in logs.
9. A user can explicitly test a connection, start an in-app conversation, receive streaming output, and manually switch configured models.
10. Automated domain, persistence, provider-contract, security, frontend, and Windows build checks pass.
11. No external Agent Gateway compatibility is advertised as a V0.1 capability.
