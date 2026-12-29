# HANDOFF — Arcadia NZB

- **Date:** 2026-12-28
- **Agent:** Antigravity (Execution Mode)
- **Repository:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`)
- **Branch:** `feature/usenet-nzb` (base `main` @ `aa581e686bca3e3d5a92419846b78a8334c9067b`)
- **Current Phase:** Core migration wave completed — Draft PR open for review on `JoaoForce/Arcadia`
- **Issues / PRs:** `has_issues: false` on fork. Draft PR opened from `feature/usenet-nzb` -> `main` (no auto-merge).

## Delivered & Verified

1. **Native NZB Core & Secure Parser (`backend/common/src/nzb/`):**
   - Bounded streaming XML parser (`quick-xml 0.43.0`), safe gzip (`flate2 1.1`), XXE/DTD/entity-expansion/gzip-bomb/overflow/path-traversal defenses, `binary_sha256` & `semantic_sha256` deduplication, anime/media release name parser (preserving original name, ambiguity flag), escaped Newznab XML builder.
   - `cargo test -p arcadia-common --lib`: **13/13 PASS** (500-file/5,000-segment benchmark: `0.05s` debug).
2. **PostgreSQL & SQLx (`backend/storage/`):**
   - Additive migration `20261228210000_nzb_native_schema.sql` (`pg_trgm`, `api_key_scope_enum += 'nzb'`, 4 `nzb` permissions, 10 `nzb_*` tables, FTS GIN + `pg_trgm` GIN, `gen_random_uuid()`).
   - Strongly typed models (`models/nzb.rs`) and compile-time checked repository (`repositories/nzb_repository.rs`).
   - `.sqlx/` offline cache refreshed via `sqlx-cli 0.9.0`; `SQLX_OFFLINE=true cargo check --workspace` **PASS (`1.02s`)**.
3. **REST `/api/nzb` & Newznab `/api/newznab` (`backend/api/`):**
   - Native REST endpoints (upload, batch import, import job status, search, detail, download, edit, moderation, soft delete, history, stats, integrations CRUD, health check, SABnzbd/InfiniDysk push), mapped in `api_key_scopes.rs`, documented in OpenAPI (`37,017` bytes JSON).
   - Standalone Newznab `/api/newznab` (`t=caps|search|tvsearch|movie|music|book|get`) with `RedactingRootSpanBuilder` omitting `apikey` query strings from logs/OTEL.
   - End-to-end integration test `test_nzb::test_nzb_end_to_end_and_newznab_contract` on real PG 16.15: **PASS (`3.69s`)**; `test_api_keys`: **8/8 PASS (`10.64s`)**.
4. **Integrations, SSRF Guard & AniList:**
   - Official repos verified: Ether (`braedonsaunders/ether`), AIOStreams (`Viren070/AIOStreams`), InfiniDysk (`infinidysk/infinidysk`), Nuvio (`NuvioMedia/NuvioTV`). No Telegram, Discord, or n8n.
   - DNS-pinned SSRF guard (`ssrf.rs`), `redirect::Policy::none()`, shared `Arcadia.integration_breakers` circuit breaker, retries/backoff, event logging.
   - Built-in `anilist` GraphQL external source (`get_anilist_data.rs`).
5. **Frontend Vue 3 + PrimeVue (`frontend/`):**
   - 6 functional views (`NzbSearchView`, `NzbDetailView`, `NzbUploadView`, `NzbHistoryView`, `AnimeCatalogView`, `NzbIntegrationsView`), `nzbService.ts` + Vitest test, complete `pt-BR.json`, persistent `EN`/`PT-BR` toggle in `TopBar.vue`.
   - `oxlint`, `eslint`, `stylelint`, `knip`, `prettier`, `type-check`, `vitest` (14/14 files, 367/367 tests), `build-only`: **ALL PASS**.
6. **Security Hardening, Decoupling & CI:**
   - Fixed `Cors::permissive()` -> restricted to `api.frontend_url` origin.
   - Sanitized `Content-Disposition` filename in `download_dottorrent_file.rs`.
   - Replaced substring `.replace()` in `formula_to_sql` with strict token allowlisting (+ unit test).
   - Moved `tracker` in `compose.yml` under `profiles: [legacy-bittorrent, full]`.
   - Enabled `feature/usenet-nzb` branch CI in `.github/workflows/{backend,frontend}.yml`.

## Remaining Pending Items / Blockers

- Regenerate `frontend/src/services/api-schema/` (`npm run gen:api` — blocked locally by missing `java`; runs in GitHub Actions once enabled).
- Run `docker compose config && docker compose build` + smoke test (blocked locally by missing Docker).
- Live UI screenshots using fictional user `Sulmar` and live integration tests against real Prowlarr/Sonarr/Radarr/SABnzbd/InfiniDysk/Ether/AIOStreams/Nuvio instances.
- Phase 11/12 follow-up: adapt bonus/reputation formulas to NZB metrics and remove legacy `tracker/` + `bip_metainfo` (eliminating 7 ignored `RUSTSEC-*` advisories) only after production cutover validation.
- Phase 14/16 follow-up: 100k+ row PostgreSQL benchmark and dedicated OpenTelemetry NZB counters.
- Preexisting Windows CRLF failure in `documented_providers_tests` (8 tests, passes on LF Linux checkouts).

## Next Exact Task

1. Enable GitHub Actions on `JoaoForce/Arcadia` (repo admin UI) and review the Draft PR CI run (`backend.yml`, `frontend.yml`, `docker.yml`).
2. Run `npm run gen:api` in an environment with Java to commit the updated TypeScript client schema in `frontend/src/services/api-schema/`.
3. Capture live UI screenshots with fictional user `Sulmar` and validate against real Docker Compose / TrueNAS SCALE + `*arr`/InfiniDysk/Ether/AIOStreams/Nuvio stack.
