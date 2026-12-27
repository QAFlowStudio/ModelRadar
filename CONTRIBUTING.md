# Contributing

Thank you for helping improve ModelRadar.

## Before starting

- Read the [product scope](docs/product-scope.md) and [architecture](docs/architecture.md).
- Check existing issues and pull requests to avoid duplicate work.
- For substantial behavior or architecture changes, open an issue first to agree on scope.
- Keep changes focused; one task should use one dedicated branch.

## Development workflow

1. Create a branch from the current main branch.
2. Make the smallest coherent change.
3. Add or update tests and documentation.
4. Run the relevant checks locally.
5. Open a pull request with context, scope, validation results, and known limitations.
6. Wait for review and required checks before merging.

Do not push unrelated changes to main. Do not merge your own pull request without the required review and approval.

## Data and source contributions

- Prefer official provider documentation, pricing pages, and announcements.
- Include the exact source URL and the date checked.
- Distinguish provider-stated facts from observed runtime behavior.
- Include region and account eligibility where known.
- Mark missing or conflicting information as unknown; do not guess.
- Do not submit API keys, cookies, account data, or other secrets.
- Respect provider terms, robots policies, rate limits, and applicable law.

## Pull request checklist

- [ ] Scope is focused and linked to an issue when appropriate.
- [ ] Product behavior matches the documented taxonomy and trust principles.
- [ ] Tests and documentation are updated.
- [ ] No credentials or sensitive user data are included.
- [ ] Provider claims have source evidence and checked-at dates.
- [ ] Limitations and unverified compatibility claims are stated clearly.
- [ ] CI checks pass.
