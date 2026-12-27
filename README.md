# ModelRadar

**Discover. Verify. Manage. Switch.**


The goal is to make model access understandable and actionable: where an option comes from, what “free” means, who can use it, what limitations apply, and how to connect through a provider API.

## Product principles

- Keep free API access, free web access, trials, and local compute clearly separated.
- Attach sources, evidence, region, account requirements, and verification timestamps to changing claims.
- Treat unknown or conflicting information as unknown; do not overstate availability.
- Keep the public resource catalog separate from personal provider configuration and credentials.
- Never use a user's API key for discovery or probing without explicit consent.
- Do not bypass provider access controls, regional restrictions, rate limits, or terms of service.

## Free-access categories

| Category | Meaning |
| --- | --- |
| free_tier | Ongoing free allowance with documented limits |
| free_limited | Free access with strict request, rate, daily, or monthly limits |
| trial | Temporary, promotional, or new-account trial credits |
| local_open_model | Open-weight model that can run locally; compute is not free |
| free_web_only | Free website access without a confirmed free API |
| unknown | Evidence is missing, stale, or conflicting |

An access option is separate from a model: the same model may have different API, web, local, or third-party hosted access routes.

## Product direction

- **V0.1 — Windows desktop manager:** resource catalog, evidence and classification, local cache, personal favorites, provider configuration, and user-controlled model selection inside the app.
- **V0.2 — Local Model Gateway:** expose selected configured models to compatible local Agent clients through an authenticated loopback API.
- **Later versions:** richer resource discovery, verification and monitoring, additional provider protocols, and carefully scoped routing features.

Features are delivered incrementally. A roadmap item is not a claim that the feature is already implemented.

## Technology

- Tauri 2
- React + TypeScript + Vite + i18next (English and Simplified Chinese)
- Rust
- SQLite for local catalog and user metadata
- Windows Credential Manager for provider secrets (implementation is planned in V0.1)

## Repository status

The project is in its engineering foundation stage. The Windows desktop shell is being established; the model catalog, provider adapters, credential management, and Gateway are not yet available.

The public project website is published through GitHub Pages:

- [ModelRadar website](https://qaflowstudio.github.io/ModelRadar/)
- [Product scope](docs/product-scope.md)
- [Architecture](docs/architecture.md)
- [Technical design](docs/technical-design-v0.1.md)
- [Roadmap](docs/roadmap.md)
- [Development setup](docs/development.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [GitHub Issues](https://github.com/QAFlowStudio/ModelRadar/issues)

## Development

See [docs/development.md](docs/development.md) for Windows prerequisites and commands to run the desktop shell.

The desktop application is located in `apps/desktop`.

## License

The project is moving toward a custom license direction: personal use is intended to be free, while enterprise commercial use will be governed by separate authorization terms.

The final license text has not yet been published. Until a LICENSE file is added, no license grant should be inferred; all rights remain reserved. The eventual terms will define personal use, enterprise use, modification, redistribution, and related boundaries explicitly.
