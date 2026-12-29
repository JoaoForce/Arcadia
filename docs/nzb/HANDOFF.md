# HANDOFF — Arcadia NZB

- **Date:** 2026-12-29
- **Agent:** Antigravity (Execution Mode)
- **Repository:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`)
- **Branch:** `feature/usenet-nzb` (base `main` @ `aa581e686bca3e3d5a92419846b78a8334c9067b`)
- **Current Phase:** Wave 2 + full Linux/PG 18 CI + 100k benchmark + live Docker/Prowlarr/backup-restore + live `/browser` completed — running `/ponytail-task-to-pr` independent review loop on Draft PR #1
- **Issues / PRs:** `has_issues: false` on fork. Draft PR #1 (`feature/usenet-nzb` -> `main`, no auto-merge): `https://github.com/JoaoForce/Arcadia/pull/1`
- **Live Preview (temporary, LAN-only):** `http://192.168.3.33:15173` (3 isolated containers: `arcadia-nzb-verify-{db,backend,frontend}-1`; awaiting user confirmation for teardown)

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

## Review & NAS Verification Wave (2026-12-28)

1. **`/ponytail-review` + `/ponytail-audit` fixes (commit `507b02b` + follow-up commits):**
   - Blocked API keys from `/api/nzb/integrations` (`PATH_PREFIXES_FORBIDDEN_FOR_EVERY_SCOPE`).
   - Enforced `ARCADIA_NZB_INTEGRATION_` prefix allowlist on `secret_env_key`.
   - Enforced `ModerateNzb` visibility on search/detail/download/push; enforced `DownloadNzb` on Newznab `t=get`.
   - Added multi-category `categories` / Newznab `cat=a,b` filtering, `23505` concurrent duplicate -> `409`, `1..=100` batch cap, `parse_nzb_xml` (no double gzip), `user_has_permission` in `get_import_job` (no false `unauthorized_accesses`).
   - Fixed `formula_to_sql` regression (`test_bonus_points_calculation`) by allowing `,` and pure scalar math functions (`LN`, `LOG`, `LOG10`, `SQRT`, `ABS`, `FLOOR`, `CEIL`, `CEILING`, `ROUND`, `EXP`, `POWER`, `POW`, `GREATEST`, `LEAST`).
   - Converted 6 `sqlx::query*!` calls in `backend/api/tests/test_nzb.rs` to runtime `sqlx::query`/`query_scalar` so `cargo clippy --all-targets` passes under `SQLX_OFFLINE=true`.
   - Regenerated `frontend/src/services/api-schema/api.ts` on Linux (`arcadia-api openapi` + `npm run gen:api` + Java 17) and removed temporary `String(p)` casts in `navItems.ts` and `NzbDetailView.vue`.
   - Added `ARCADIA_API__HOST: ${ARCADIA_API__HOST:-0.0.0.0}` to `backend` in `compose.yml` after live Caddy test exposed `127.0.0.1:8080` bind (HTTP 502).
   - Completed `pt-BR.json`/`en.json` keys and error handling across all 6 Vue NZB views.
2. **TrueNAS Isolated Linux/PG18/Docker Verification (`192.168.3.33`, fully cleaned up):**
   - Hygiene scripts (`check_versions_non_root_toml.sh`, `check_sqlx_compile_time_only.sh`, `check_fixmes.sh`, `check_migrations.sh aa581e68`), `docker compose config -q`, `docker buildx bake --print`, `cargo-machete 0.8.0`: **ALL PASS**.
   - `arcadia-api --lib`: **59/59 PASS** on Linux LF.
   - `arcadia-api --test it`: run 1 was `801/802` (caught `formula_to_sql` `LN` regression); run 2 after fix: `test_bonus_points` **7/7 PASS**, `test_nzb` **1/1 PASS**.
   - Live Docker Compose E2E (`arcadia-nzb-verify` via Caddy on `127.0.0.1:15173`, `Sulmar` synthetic user): **15/15 PASS**, `db` has 0 host ports, `tracker` not started, **0 API key leaks** in backend logs.
   - Cleanup proof: `ARCADIA_CONTAINERS=0`, `TEMP_DIR_EXISTS=NO`, `PROD_RUNNING_CONTAINERS=126`, `PROD_UNHEALTHY=`.

## Remaining Pending Items / Blockers

- Live UI screenshots using fictional user `Sulmar` and live integration tests against real Prowlarr/Sonarr/Radarr/SABnzbd/InfiniDysk/Ether/AIOStreams/Nuvio instances.
- Upgrade `cargo-deny` past `0.18.2` in CI so it parses `CVSS:4.0` advisories.
- Phase 11/12 follow-up: adapt bonus/reputation formulas to NZB metrics and remove legacy `tracker/` + `bip_metainfo` (eliminating 7 ignored `RUSTSEC-*` advisories) only after production cutover validation.
- Phase 14/16 follow-up: 100k+ row PostgreSQL benchmark and dedicated OpenTelemetry NZB counters.
- Enable GitHub Actions on `JoaoForce/Arcadia` (repo admin UI) to run `backend.yml`, `frontend.yml`, and `docker.yml` on PR #1.

## Next Exact Task

1. Enable GitHub Actions on `JoaoForce/Arcadia` (repo admin UI) and review Draft PR #1 CI run.
2. Capture live UI screenshots with fictional user `Sulmar` and validate against real `*arr`/InfiniDysk/Ether/AIOStreams/Nuvio stack.
3. Proceed with Phase 12 legacy BitTorrent cleanup after cutover sign-off.
