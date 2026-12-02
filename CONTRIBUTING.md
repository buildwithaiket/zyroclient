# Internal Contribution Guidelines

This is a proprietary, closed-source company project. This guide is for employees, contractors, and other people explicitly authorized by the project owner to contribute. It is not an invitation for public contributions. Do not share this repository or its contents outside the authorized team.

Repository access does not grant ownership, a license to reuse the code, or permission to redistribute it. Follow any applicable company agreements and instructions from the project owner.

## Before starting work

- Check existing issues, project notes, and relevant documentation.
- Discuss substantial changes with the maintainer before implementation.
- Keep changes focused and avoid unrelated refactors.
- Never commit credentials, access tokens, private keys, personal account data, or real user databases.
- Treat source code, release artifacts, design files, and internal documentation as confidential.

## Development setup

Zyro Client is a native Minecraft launcher written in Rust and uses the `eframe`/`egui` GUI stack.

1. Install a stable Rust toolchain with the components needed for your platform.
2. Clone the private repository using your authorized account.
3. Create a working branch from the current `main` branch, following the team's branch policy.
4. Review the README and relevant project documentation.
5. Build the project with:

   ```sh
   cargo build
   ```

6. Run available tests with:

   ```sh
   cargo test
   ```

7. For a release-mode build:

   ```sh
   cargo build --release
   ```

Platform packaging and installer scripts live under `installer/` and `packaging/`. Test changes on the target operating system whenever possible.

## Engineering guidelines

- Match the existing Rust style and keep code readable.
- Preserve user data and configuration compatibility. Treat account records, tokens, game files, instances, and databases as user data.
- Handle errors explicitly. Do not silently discard failed downloads, migrations, or file operations.
- Update documentation when behavior, setup, supported platforms, or user-facing workflows change.
- Add or update tests when practical.
- Do not add dependencies, telemetry, external services, or permissions without maintainer approval.
- Do not publish screenshots, logs, source snippets, or release artifacts outside approved project channels.

## Commits and review

Use concise commit messages that describe the change, for example:

- `fix: handle missing launcher database`
- `feat: add instance import`
- `docs: clarify Linux installation`

Before requesting review:

- [ ] The change builds on the relevant target.
- [ ] Relevant tests pass, or the review description explains why they could not be run.
- [ ] No secrets, personal data, generated build output, or unrelated files are included.
- [ ] User-facing documentation is updated where needed.
- [ ] Platform-specific behavior and limitations are described.

Open a merge request against `main` using the team's approved review process. Include the reason for the change, a concise summary, test results, affected platforms, and screenshots for meaningful UI changes. Do not merge without the required maintainer approval.

## Reporting bugs

Use the private issue tracker or the team's approved reporting channel. Include the Zyro Client version, operating system, steps to reproduce, expected behavior, actual behavior, and relevant redacted logs. Never attach passwords, tokens, or an unredacted account database.
