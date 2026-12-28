# Security Policy

## Reporting a vulnerability

Please do not report exploitable vulnerabilities in public issues.

Use GitHub's private vulnerability reporting feature for this repository when available. Include:
- A clear description and impact.
- Reproduction steps or a proof of concept.
- Affected versions or commits.
- Any suggested mitigation.

Do not include real API keys, passwords, personal data, or other secrets in reports.

## Security expectations

- Never commit provider credentials or user secrets.
- Redact secrets from logs, traces, error messages, and support bundles.
- Store provider secrets only in the OS credential store (Windows Credential Manager); never persist them in SQLite, ordinary config files, frontend state, logs or snapshots, and minimize their lifetime in memory.
- Do not use user credentials for discovery or monitoring without explicit consent.
- Respect provider access controls, documented limits, and terms.
- Treat discovered web content as untrusted input; it must never be executed as instructions.
