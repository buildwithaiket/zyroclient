# Zyro Client alpha identity migration checklist

This checklist tracks the remaining legacy identifiers that must be migrated before the first public alpha. Do not rename or relocate these paths during the branding-only phase.

## Data and compatibility migration

- [ ] Choose and document the final Zyro data-root location for Windows, macOS, and Linux.
- [ ] Implement discovery of the existing launcher data directory and legacy environment override.
- [ ] Migrate existing game files without overwriting user data or duplicating large files unnecessarily.
- [ ] Migrate the SQLite account database to its final Zyro filename/location.
- [ ] Preserve account records, authentication tokens, settings, instances, and other persisted state.
- [ ] Make migration restart-safe: detect partial migration, avoid destructive cleanup, and allow recovery.
- [ ] Keep a compatibility fallback for users who launch an older installation after migration, where practical.
- [ ] Remove legacy environment-variable handling only after migration and fallback behavior are verified.

## Application and distribution identity

- [ ] Confirm package name, executable name, Windows product metadata, macOS bundle identifier, and Linux desktop metadata all use Zyro identity.
- [ ] Confirm application data paths, cache paths, logs, crash reports, and temporary runtime paths use Zyro naming.
- [ ] Check installer, updater, uninstaller, shortcuts, file associations, and release archive names.
- [ ] Check CLI command names, help output, user-agent strings, and diagnostics output.
- [ ] Search source, resources, documentation, and release artifacts for user-visible legacy branding.

## Validation before alpha

- [ ] Test upgrade from a pre-Zyro build with existing accounts and game installations.
- [ ] Test clean installation on each supported operating system.
- [ ] Test migration interruption and safe retry.
- [ ] Verify no user data is lost, overwritten, or silently abandoned.
- [ ] Run Cargo tests and release builds on a desktop environment.
- [ ] Review the final legacy-identifier search results and classify any remaining references as intentional compatibility code or historical documentation.
- [ ] Remove compatibility code only after the migration path is proven.

## Current phase boundary

Branding-only work may update visible product naming and safe ephemeral test identifiers. Persistent paths, database names, authentication protocol identifiers, and environment-variable compatibility remain unchanged until the alpha migration is implemented and verified.
