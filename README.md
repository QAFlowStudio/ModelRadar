# ModelRadar

**Discover. Verify. Manage. Switch.**

ModelRadar helps users discover, verify, and manage AI model access options. It makes clear where an option comes from, what “free” means, who can use it, what limitations apply, and how it can be connected through a provider API.

## Product goals

- Make model access options discoverable and comparable using evidence rather than unverified claims.
- Distinguish the model itself from each available access route (provider API, web interface, local runtime, or hosted third party).
- Help users understand eligibility, region, quotas, account requirements, and verification freshness before configuring a provider.
- Provide a safe local place to manage provider configuration and, in a later version, expose selected models to compatible local Agent clients.

## Free-access categories

ModelRadar uses explicit access categories so that different kinds of “free” access are never conflated.

| Category | Meaning |
| --- | --- |
| `free_tier` | Ongoing free API allowance with documented limits. |
| `free_limited` | Free API access with strict request, rate, daily, or monthly limits. |
| `trial` | Temporary, promotional, or new-account trial credits; not an ongoing free tier. |
| `local_open_model` | Open-weight model that can run locally; hardware, electricity, and hosting still have costs. |
| `free_web_only` | Free website access without a confirmed free API route. |
| `unknown` | Evidence is missing, stale, or conflicting; availability must not be assumed. |

A model may have multiple access routes with different terms. A free web interface does not prove that a free API exists, and trial credits do not count as a permanent free tier.

## Product direction

- **V1.0 — Windows desktop model manager:** deliver a traceable resource catalog, access classification, local cache, personal resource library, secure provider configuration, and user-controlled model selection and conversation.
- **V2.0 — Local Model Gateway:** expose selected, configured models to compatible local Agent clients through an authenticated loopback API.
- **Later versions:** richer resource discovery, verification and monitoring, additional provider protocols, explainable recommendations, and carefully scoped routing features.

## Technology

The technology stack is Tauri 2, React, TypeScript, Vite, Rust, and SQLite. SQLite access, credential handling, catalog validation and provider HTTP calls are owned by the Rust backend. Provider secrets are handled through Windows Credential Manager via Rust FFI (implemented in code; real Windows behavior still pending verification). Client compatibility will be claimed only after integration testing.

## Product principles

- Keep free API access, free web access, trials, and local compute clearly separated.
- Attach sources, evidence, region, account requirements, and verification timestamps to changing claims.
- Treat unknown or conflicting information as unknown; do not overstate availability.
- Keep the public resource catalog separate from personal provider configuration and credentials.
- Never use a user's API key for discovery or probing without explicit consent.
- Do not bypass provider access controls, regional restrictions, rate limits, or terms of service.
- Keep credentials local and avoid exposing secrets in logs or diagnostics.

## Repository status

The project is implementing V1.0 in stage order. The Windows desktop includes a local SQLite-backed resource catalog with evidence, bilingual catalog UI, static public catalog verification/sync, a personal favorites/notes library, provider configuration with Windows Credential Manager storage, an OpenAI Chat Completions compatible runtime with streaming and cancellation, and an unsigned NSIS installer produced by Windows CI. CI passes frontend and Rust test suites and generates an installer with SHA-256 checksum. Real Windows credential behavior, clean-machine installation/upgrade/uninstall, real provider integration and installer signing remain unverified; no signed release or Local Model Gateway is available yet. See [docs/roadmap.md](docs/roadmap.md) for actual stage status.

The public project website is published through GitHub Pages:

- [ModelRadar website](https://qaflowstudio.github.io/ModelRadar/)
- [Product scope](docs/product-scope.md)
- [Architecture](docs/architecture.md)
- [Technical design](docs/technical-design-v0.1.md)
- [Roadmap](docs/roadmap.md)
- [Development plan](docs/development-plan.md)
- [Windows release checklist](docs/windows-release-checklist.md)
- [Development setup](docs/development.md)
- [Installation, upgrade and uninstall](docs/installation.md)
- [User guide](docs/user-guide.md)
- [Known issues](docs/known-issues.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [GitHub Issues](https://github.com/QAFlowStudio/ModelRadar/issues)

The desktop application is located in `apps/desktop`. See [docs/development.md](docs/development.md) for Windows prerequisites and commands to run the desktop shell.

## License

The project is moving toward a custom license direction: personal use is intended to be free, while enterprise commercial use will be governed by separate authorization terms.

The final license text has not yet been published. Until a LICENSE file is added, no license grant should be inferred; all rights remain reserved. The eventual terms will define personal use, enterprise use, modification, redistribution, and related boundaries explicitly.
