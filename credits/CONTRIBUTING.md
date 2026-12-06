# Updating Contributor Credits

Zyro Client is currently developed by Aniket Banerjee. As other people contribute, this directory is designed to recognize their work clearly and consistently.

## Who can be credited?

Depending on their actual contribution, people may be credited for:

- Core development and engineering
- UI and UX design
- Visual design, artwork, icons, and branding
- Testing and quality assurance
- Documentation and tutorials
- Localization and translation
- Build, release, and infrastructure work
- Security research and responsible vulnerability reports
- Community support and other substantial project contributions

These are examples, not fixed job titles. Add a role or contribution area when it accurately describes the work.

## How to add someone

1. Confirm the person's preferred public name and profile links.
2. Get their permission before publishing personal identifying details or links.
3. Add a contributor object to `credits.json`.
4. Give the contributor a stable, unique `id` using lowercase letters and hyphens.
5. Add accurate `roles` and specific `contributions`. Multiple entries are supported.
6. Add only links the contributor wants published.
7. Add the same person and contribution summary to `CONTRIBUTORS.md`.
8. Keep `sort_order` intentional. The project creator may remain first; other contributors can be ordered by the project's chosen credit convention.

## Manifest format

Each contributor uses this structure:

```json
{
  "id": "unique-person-id",
  "name": "Preferred Public Name",
  "roles": ["UI/UX Designer"],
  "contributions": ["Designed the launcher interface"],
  "links": [
    {
      "label": "GitHub",
      "url": "https://github.com/example"
    },
    {
      "label": "Portfolio",
      "url": "https://example.com"
    }
  ],
  "sort_order": 20
}
```

- `id`, `name`, `roles`, and `contributions` are required.
- `links` is optional and may contain multiple public links.
- `sort_order` is optional; lower numbers appear first.
- Roles and contributions are arrays so one person can be credited for several kinds of work.
- Do not add email addresses, private contact details, or other sensitive information to the public manifest.

## Credit standards

- Be specific and truthful. Do not inflate titles or imply employment, sponsorship, or endorsement.
- Do not remove a person's credit without a valid reason and, where appropriate, discussion with them.
- Keep the JSON valid and preserve the existing schema unless the launcher reader is updated for a new schema version.
- Update both the machine-readable manifest and the human-readable list in the same change.
