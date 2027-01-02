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

### Added (Wave 2 — 2026-12-28/29)
- Migration `20261229000000_nzb_quotas_reputation_watchlist.sql`: `bonus_points_log_action_enum += 'nzb_upload_reward'`, `api_keys.{daily_download_limit,daily_search_limit}`, `nzb_api_key_usage`, `nzb_integrations` check adding `nzbget`, `nzb_releases.nfo_content`, and `nzb_anime_watchlist`.
- NFO/MediaInfo storage + PT-BR auto-detection (`nfo_indicates_ptbr_audio`), `1x05`/`Season N`/`Temporada N` + `dublado`/`nacional` parsing, season-pack matching in `tvsearch`, Newznab `t=details`/`t=getnfo`/`guid`/`password`/mapped language labels (`Portuguese (Brazil)`)/`cat` in `<caps>` `supportedParams`/proxy-aware base URL, TMDB/AniList URL normalization on upload.
- Daily API key search/download quota enforcement (Newznab `code="500"`), atomic API key rotation (`POST /api/users/api-keys/{id}/rotate`, invalidating old key with `code="100"`), `NzbUploadReward` (+10 BP on approved upload or `Pending -> Approved`), `nzbget` JSON-RPC `append` & health check, generic outbound webhooks (`nzb.uploaded`, `nzb.moderated`), `/api/nzb/push-targets`, `/api/nzb/anime/watchlist` CRUD, 5 OTEL NZB counters (`backend/common/src/metrics.rs`), `disable_legacy_bittorrent_tasks` flag in `periodic-tasks`, non-root `arcadia` user (`uid=10001`) in `backend/api/Dockerfile`, and `feature/usenet-nzb` CI triggers in `docker.yml`, `cargo-deny.yml`, `hygiene.yml`, and `npm-audit.yml`.
- Frontend UX Wave 2: persisted Dark/Light theme toggle (`arcadia_theme` in `localStorage`) in `TopBar.vue`/`App.vue`, `Skeleton` loaders, quick media presets (`All`/`Anime`/`Movies`/`TV`/`Audio`/`Books`), `.nfo` upload input, NFO `<pre>` preview + moderator Edit Metadata dialog + Push to Client selector in `NzbDetailView.vue`, `nzbget` option in `NzbIntegrationsView.vue`, Anime Watchlist tab (`+1` episode + `matched_releases`), API key Rotate button & daily limit inputs in `ApiKeysDialog.vue`, expanded `pt-BR.json`, and regenerated `frontend/src/services/api-schema/api.ts` (`+106`).

### Fixed (Live Docker & Browser Wave — 2026-12-29)
- `backend/api/src/services/nzb_integrations/{ssrf,adapter}.rs` (`cd8bb233`): pinned **all** validated DNS addresses sorted IPv4-first via `reqwest::ClientBuilder::resolve_to_addrs`, fixing dual-stack Docker hostnames (e.g. IPv6 `fdd0::5` returned ahead of IPv4 `172.16.19.5` on TrueNAS) while preserving full SSRF protection.
- `frontend/src/services/notificationPolling.ts` (`890c554e`): guarded `navigator.locks?.request(...)` so plain HTTP LAN deployments (where Web Locks API is absent) no longer crash into `app-loading-failed` after login.
- `frontend/src/views/nzb/NzbDetailView.vue`: guarded `loadPushTargets()` behind `userStore.permissions.includes('download_nzb')` so users without `download_nzb` do not receive a noisy `403` toast.

### Fixed (PR #1 `/ponytail-task-to-pr` Review Rounds 1–3 — 2026-12-29)
- **Round 1 (`30c263f6`, review `6539425457`, 18/18 resolved):** enforced API key daily quotas on REST `/api/nzb` search/detail/download/push; derived Newznab URLs from configured `api.frontend_url` (blocking spoofed `Host`/`X-Forwarded-Host` key leaks); masked `uploaded_by_id` on anonymous releases; guarded `NzbUploadReward` against moderation toggling; added explicit `clear_fields` metadata clearing; normalized `kind`/`secret_env_key` on upsert; converted NZB file/group/attribute inserts to bulk `UNNEST` and moved XML/gzip work onto `spawn_blocking`; enforced quota on `t=getnfo` and deferred `grab_count` until push succeeds; preserved reverse-proxy subpaths via `append_subpath`; hid internal push errors from non-admins; percent-decoded query keys in `RedactingRootSpanBuilder`; escaped `ILIKE` wildcards; mapped transient DB errors to HTTP `503` XML `code="900"`; clamped `max_age_days` and normalized `imdb_id`; expanded SSRF IPv4/IPv6 blocklist and split `dns_error` status; added API key rotation confirmation dialog, preserved integration `options` on conflict, and paginated the file `DataTable`.
- **Round 2 (`c93f2d5f`, review `6539564884`, 10/10 resolved):** read-only `has_api_key_quota_remaining` pre-check before reading/decompressing up to 64 MiB in `download_nzb`, Newznab `handle_get`, and `handle_search`; HTTP `503` `code="900"` on transient DB errors in `handle_search`; atomic `award_nzb_upload_reward_once` with `pg_advisory_xact_lock` on `release_id` for both `upload_nzb` and `moderate_release`; rejected non-JSON/non-object HTTP 200 responses in `check_client_json_ok`; short-circuited invalid `imdb_id` filters to empty results; aligned REST `max_age_days<=0` to unfiltered; blocked IPv6 Teredo (`2001::/32`) and local-use NAT64 (`64:ff9b:1::/48`); removed dead `get_nzb_release_for_download`; skipped `ssrf` metric on DNS errors in `push_nzb_to_nzbget`/`send_webhook_event`; rejected non-digit integer edits in `NzbDetailView.vue`.
- **Round 3 (`75284e3e`, review `6539656750`, 5/5 resolved):** added dialog-local `editErrorMsg` and `0..=32767` `SMALLINT` range check in `NzbDetailView.vue` so errors keep the Edit Metadata dialog mounted; rejected NZBGet `result: false` and numeric `result <= 0.0` (e.g. failed `append`) in `check_client_json_ok`; added atomic quota reservation before outbound push with `refund_api_key_download_quota` on failure in `push_release_to_integration`; added SSRF (excluding DNS errors) and `sabnzbd` `error`/`http_error` metrics to `push_nzb_to_sabnzbd`; added unit tests for `check_client_json_ok`, `append_subpath`, and all 9 blocked IPv4/IPv6 CIDR literals.

### Changed
- Moved legacy BitTorrent `tracker` service in `compose.yml` under `profiles: [legacy-bittorrent, full]`.
- Added `feature/usenet-nzb` CI trigger to `.github/workflows/backend.yml` and `.github/workflows/frontend.yml`.

## [1.0.0] - Unreleased

First release.

From this version on, existing database migrations are never modified: every schema change comes as a new migration, applied by the backend on startup. Installations set up before this release keep their current schema, see [Upgrading](https://arcadia-solutions.github.io/Arcadia/upgrade.html).
