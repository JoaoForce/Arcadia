# Changelog

All notable changes to Arcadia are documented here. Versions follow [Semantic Versioning](https://semver.org/): breaking changes only come with a new major version, and are listed under **Breaking** with what has to be done when upgrading.

## [Unreleased] - Arcadia NZB (`feature/usenet-nzb`)

### Added
- Native Usenet/NZB domain core (`backend/common/src/nzb/`): bounded streaming XML parser (`quick-xml 0.43.0`), safe gzip decompression (`flate2 1.1`), XXE/DTD/entity-expansion/overflow/path-traversal defenses, binary & semantic SHA-256 deduplication, anime/media release name parser (preserving original name and flagging ambiguity), and escaped Newznab XML builder.
- Incremental PostgreSQL migration `20261228210000_nzb_native_schema.sql`: `pg_trgm`, `api_key_scope_enum += 'nzb'`, 4 `nzb` permissions, 10 `nzb_*` tables, FTS GIN + `pg_trgm` GIN indexes, `gen_random_uuid()` default GUID.
- Compile-time checked SQLx repository (`backend/storage/src/repositories/nzb_repository.rs`) and models (`backend/storage/src/models/nzb.rs`).
- Native REST API `/api/nzb/*` (OpenAPI documented, scoped via `APIKeyScope::Nzb`) and standalone Newznab API `/api/newznab` (`t=caps|search|tvsearch|movie|music|book|get`) with `RedactingRootSpanBuilder` omitting `apikey` query strings from logs/traces.
- SSRF-guarded outbound integration adapters with DNS pinning, `redirect::Policy::none()`, retries/backoff, and shared `Arcadia.integration_breakers` circuit breaker (Newznab covers Ether/AIOStreams/Nuvio/Prowlarr/*arr/NZBHydra2; SABnzbd-compatible push/health covers SABnzbd/InfiniDysk). Telegram, Discord, and n8n are excluded.
- Built-in `anilist` GraphQL external source (`backend/api/src/handlers/external_db/get_anilist_data.rs`) mapping romaji/english/native titles, aliases, MAL link, genres, studio tags, and cover/banner into `TitleGroup`.
- Frontend Vue 3 + PrimeVue views (`NzbSearchView`, `NzbDetailView`, `NzbUploadView`, `NzbHistoryView`, `AnimeCatalogView`, `NzbIntegrationsView`), `nzbService.ts` + Vitest test, complete `pt-BR.json` i18n, and persistent `EN`/`PT-BR` language switcher in `TopBar.vue`.
- End-to-end integration test `backend/api/tests/test_nzb.rs` verified against PostgreSQL 16.15.
- Self-contained AI agent documentation (`AGENTS.md`, `docs/nzb/*`, ADRs `0001`–`0005`, phase notes).

### Security & Hardening
- Replaced `Cors::permissive()` in `backend/api/src/main.rs` with origin restriction derived from `api.frontend_url`.
- Sanitized `Content-Disposition` filename in `download_dottorrent_file.rs` via `sanitize_download_filename`.
- Hardened `formula_to_sql` in `backend/periodic-tasks/src/config.rs` with strict token allowlisting (+ unit test).

### Changed
- Moved legacy BitTorrent `tracker` service in `compose.yml` under `profiles: [legacy-bittorrent, full]`.
- Added `feature/usenet-nzb` CI trigger to `.github/workflows/backend.yml` and `.github/workflows/frontend.yml`.

## [1.0.0] - Unreleased

First release.

From this version on, existing database migrations are never modified: every schema change comes as a new migration, applied by the backend on startup. Installations set up before this release keep their current schema, see [Upgrading](https://arcadia-solutions.github.io/Arcadia/upgrade.html).
