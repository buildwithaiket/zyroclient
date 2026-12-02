# Contributing to Zyro Client

Thanks for helping improve Zyro Client. This repository is currently private, so contributions are coordinated within the repository team.

## Before you start

- Check the existing issues, project notes, and relevant documentation before starting work.
- For a substantial change, discuss the approach with the maintainers first so two people do not solve the same problem differently.
- Keep changes focused. Avoid unrelated refactors in bug-fix contributions.
- Do not commit credentials, access tokens, private keys, personal account data, or real user databases.

## Development setup

Zyro Client is a native Minecraft launcher written in Rust and uses the `eframe`/`egui` GUI stack.

1. Install a current stable Rust toolchain with the components needed for your platform.
2. Clone the repository and create a working branch from the current `main` branch.
3. Review the project README and relevant files under `docs/`.
4. Build the project with:

   ```sh
   cargo build
   ```

5. Run the available tests with:

   ```sh
   cargo test
   ```

6. For a release-mode build:

   ```sh
   cargo build --release
   ```

Platform packaging and installer scripts live under `installer/` and `packaging/`. Changes to those files should be tested on the target operating system whenever possible.

## Making a change

- Use a descriptive branch name, such as `fix/windows-installer`, `feat/modpack-import`, or `docs/contributing-guide`.
- Match the existing Rust style and keep code readable.
- Preserve existing user data and configuration compatibility. Treat account records, tokens, game files, instances, and databases as user data.
- Handle errors explicitly. Do not silently discard failed downloads, migrations, or file operations.
- Update documentation when behavior, setup, supported platforms, or user-facing workflows change.
- Add or update tests when practical.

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

Open a merge request against `main` when the repository's collaboration settings allow it. Include the reason for the change, a concise summary, test results, affected platforms, and screenshots for meaningful UI changes. If merge requests are unavailable to the team, coordinate the proposed commit with a maintainer before it is integrated.

## Reporting bugs

Use the project's issue tracker or the team's agreed private reporting channel. Include the Zyro Client version, operating system, steps to reproduce, expected behavior, actual behavior, and relevant redacted logs. Never attach passwords, tokens, or an unredacted account database.
