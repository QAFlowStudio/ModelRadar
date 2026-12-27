# ModelRadar

**Discover. Monitor. Switch.**

ModelRadar is an open-source platform for discovering, verifying, monitoring, comparing, and switching between free and free-tier LLM services.

Its goal is to make free LLM availability understandable and actionable: where a model comes from, what "free" means, who can access it, whether it is currently usable, and when its terms or limits change.

> ModelRadar is not just an API gateway. Resource discovery, evidence-based free-tier classification, and ongoing availability intelligence are first-class product capabilities.

## Product goals

- **Discover** providers and models from official sources and trusted community sources.
- **Verify** pricing, free quotas, geographic restrictions, account requirements, and API availability.
- **Monitor** service health, latency, errors, quota signals, and policy changes.
- **Compare** models by capability, context window, limits, latency, reliability, and access conditions.
- **Notify** users about newly discovered models, changed terms, outages, recoveries, and better alternatives.
- **Switch** between providers through a unified interface, with explicit user control and configurable routing.

## What counts as free?

ModelRadar keeps different access models separate instead of labeling everything "free":

| Classification | Meaning |
| --- | --- |
| free_tier | An ongoing free allowance with documented limits |
| free_limited | Free access with strict rate, daily, or monthly limits |
| trial | Temporary or new-account promotional credits |
| local_open_model | Open-weight model that can be run locally; compute is not free |
| free_web_only | Free web/chat access without a supported free API |
| unknown | Insufficient or conflicting evidence; requires verification |

Every resource should carry its source, evidence, last-checked time, region, and confidence. A temporary trial must never be presented as a permanently free API.

## Initial product scope

1. Provider and model catalog
2. Evidence-backed free-access classification
3. Geographic and account eligibility information
4. Availability and latency monitoring
5. Change history and user notifications
6. User-managed API credentials and unified model access
7. Manual model selection first; configurable automatic routing later

## Product principles

- Prefer official provider documentation and pricing pages as the source of truth.
- Show source URLs and verification timestamps for claims that can change.
- Distinguish provider-reported quotas from limits observed by probes.
- Never claim a model is available in a region without evidence.
- Never use a user's credentials for discovery or probing without explicit consent.
- Do not store API keys in the public catalog or source repository.
- Do not bypass provider limits, access controls, or terms of service.
- Fail safely: an unknown status is not the same as available.

## Project status

ModelRadar is in the **foundation and product-definition stage**. The repository currently establishes the product direction; implementation details and compatibility guarantees will be added as they are verified.

See:
- [Product scope](docs/product-scope.md)
- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Contributing](CONTRIBUTING.md)

## Planned integrations

The initial design targets provider-neutral APIs and adapters. Potential integrations include OpenAI-compatible APIs, Anthropic-compatible APIs, and local runtimes. Specific clients such as Codex, Claude Code, and OpenCode will only be listed as supported after compatibility tests pass.

## Development

The initial implementation direction is a lightweight local-first application with a Python API/service layer and a web-based interface. The exact stack and packaging approach will be finalized in the architecture decision record before implementation.

## License

No license has been selected yet. Until a license is added, standard copyright restrictions apply to reuse of this repository.
