# Zyro Client Credits

This directory contains the project's contributor credits.

## Files

- `credits.json` is the canonical, machine-readable credits manifest. The launcher embeds this file at build time for its Credits screen.
- `CONTRIBUTORS.md` is the human-readable contributor list for repository visitors.
- `CONTRIBUTING.md` explains how to add or update credits responsibly.

## Design principles

- Credit people for work they actually contributed.
- Use role and contribution labels that describe the work accurately.
- A contributor may have multiple roles or contribution areas.
- Keep optional profile links separate from a person's name.
- Ask contributors how they want to be credited before publishing personal names or links.
- Do not list someone as a contributor merely because they use, endorse, or are mentioned by the project.

The manifest is versioned with `schema_version`. When its structure changes, increment that value and update the launcher's manifest reader accordingly.
