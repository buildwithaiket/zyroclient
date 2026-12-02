# Security Policy

## Supported versions

Security fixes are generally prepared for the current development line on the `main` branch. Older builds may not receive fixes.

## Reporting a vulnerability

Please do not disclose suspected vulnerabilities in a public issue, public discussion, or an untrusted channel.

Because this repository is private, report security concerns directly to the repository owner or maintainers through an already-established private contact channel. Include:

- A concise description and potential impact.
- The affected version, commit, or component.
- Reproduction steps or a proof of concept, if safe to share.
- Any suggested mitigation.

Do not include real passwords, authentication tokens, private keys, or personal user data in the report. Redact sensitive values from logs and screenshots.

The maintainers will acknowledge the report, investigate it, and coordinate any fix and disclosure with the reporter. Please allow time for a fix before sharing vulnerability details more broadly.

## Security expectations for contributors

- Never commit secrets or real user data.
- Validate untrusted input and downloaded content.
- Use HTTPS for network requests where supported.
- Avoid logging credentials, tokens, or sensitive account information.
- Treat database migrations and file operations as potentially destructive; preserve user data and provide safe failure behavior.
