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

### Fixed & Hardened (Review Wave 2 — 2026-12-28)
- Forbidden API key access to `/api/nzb/integrations` (`PATH_PREFIXES_FORBIDDEN_FOR_EVERY_SCOPE` in `api_key_scopes.rs`) so leaked keys cannot mutate integrations or trigger SSRF/health checks.
- Restricted `nzb_integrations.secret_env_key` to the `ARCADIA_NZB_INTEGRATION_` prefix (`is_valid_secret_env_key` in `adapter.rs` + handler validation) to block arbitrary process secret reads.
- Enforced `ModerateNzb` visibility on non-approved releases in `search_nzb`, `get_detail`, `download_nzb`, and `push_release_to_integration`; enforced `DownloadNzb` on Newznab `t=get`.
- Added multi-category filtering (`categories` comma-separated) in `SearchNzbQuery` / `nzb_repository.rs` / Newznab `cat=...`; handled concurrent unique-constraint `23505` race on `binary_sha256` returning HTTP `409`; capped batch import to `1..=100` files; removed double gzip decompression via `parse_nzb_xml`; replaced `require_permission` probe in `get_import_job` with `user_has_permission` (eliminates false `unauthorized_accesses` rows).
- Fixed `formula_to_sql` regression caught by Linux/PG18 `test_bonus_points_calculation` by allowing `,` and pure scalar math functions (`LN`, `LOG`, `LOG10`, `SQRT`, `ABS`, `FLOOR`, `CEIL`, `CEILING`, `ROUND`, `EXP`, `POWER`, `POW`, `GREATEST`, `LEAST`) while still rejecting arbitrary identifiers.
- Converted 6 `sqlx::query*!` calls in `backend/api/tests/test_nzb.rs` to runtime `sqlx::query`/`query_scalar` (matching repo integration tests) so `cargo clippy --all-targets` succeeds with `SQLX_OFFLINE=true`.
- Regenerated `frontend/src/services/api-schema/api.ts` on Linux (`arcadia-api openapi` + `npm run gen:api` with Java 17) and replaced temporary `String(p)` casts with typed `permissions.includes(...)` in `navItems.ts` and `NzbDetailView.vue`.
- Completed `pt-BR.json`/`en.json` i18n keys for `api_key_scope.nzb` and the 4 `nzb` permissions; added error banners and `.catch()` handling across all 6 Vue NZB views.
- Set `ARCADIA_API__HOST: ${ARCADIA_API__HOST:-0.0.0.0}` on the `backend` service in `compose.yml` after live Caddy smoke testing caught `arcadia-api` binding `127.0.0.1:8080` inside its container (HTTP 502).

### Changed
- Moved legacy BitTorrent `tracker` service in `compose.yml` under `profiles: [legacy-bittorrent, full]`.
- Added `feature/usenet-nzb` CI trigger to `.github/workflows/backend.yml` and `.github/workflows/frontend.yml`.

## [1.0.0] - Unreleased

First release.

From this version on, existing database migrations are never modified: every schema change comes as a new migration, applied by the backend on startup. Installations set up before this release keep their current schema, see [Upgrading](https://arcadia-solutions.github.io/Arcadia/upgrade.html).
