# HANDOFF — Arcadia NZB

- **Date:** 2026-12-29
- **Agent:** Antigravity (Execution Mode)
- **Repository:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`)
- **Branch:** `feature/usenet-nzb` (base `main` @ `aa581e686bca3e3d5a92419846b78a8334c9067b`)
- **Current Phase:** Wave 2 + Rounds 1–3 PR reviews + **5-Print Arcadia NZB UI Redesign & `TitleGroup -> EditionGroup` NZB Catalog Integration** (code & local backend/frontend suites **100% PASS**; next step is rebuilding the NAS preview container on `192.168.3.33:15173` and seeding the 12 anime `TitleGroups`)
- **Issues / PRs:** `has_issues: false` on fork. Draft PR #1 (`feature/usenet-nzb` -> `main`, no auto-merge): `https://github.com/JoaoForce/Arcadia/pull/1`
- **Live Preview (temporary, LAN-only):** `http://192.168.3.33:15173` (3 isolated containers on TrueNAS `192.168.3.33`: `arcadia-nzb-verify-{db,backend,frontend}-1` under `/mnt/Curitiba/.arcadia-nzb-ci-tmp`; admin user `tucho` (`id=5`, 117 permissions) and synthetic user `Sulmar` (`id=3`) already exist in DB, **still serving older image `ebd736bd`+`890c554e` until rebuilt with latest commit**)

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

## Wave 2 & `/ponytail-task-to-pr` Review Rounds 1–3 (2026-12-28/29)

1. **Wave 2 Linux/PG 18 CI, Benchmark, Live E2E, Prowlarr, Backup/Restore & `/browser`:**
   - Full `cargo test --workspace -- --test-threads=4` on isolated PG 18: **996/996 PASS, 0 failures** (`arcadia-api --test it` 802/802 in `156.18s`).
   - `cargo-deny 0.22.3`: `bans ok`, `sources ok`, **0 NZB advisories** (1 legacy `serde_bencode 0.2.4` `RUSTSEC-2026-0715`). `npm audit`: `3 high` dev/lint-only transitive (`postcss-html -> htmlparser2 -> domutils <= 4.0.2`).
   - **100k-row PG 18 benchmark (`119 MB`):** FTS+cat `5070` `0.714 ms`, `pg_trgm` `20.129 ms`, `tvsearch` `9.696 ms`, paginated latest `39.301 ms`.
   - **19/19 live Docker Compose E2E checks PASS** (`uid=10001(arcadia)`, `db` 0 host ports, `tracker` stopped, mock `webhook`/`infinidysk`/`nzbget`, **0 API key leaks**).
   - **Real Prowlarr (`lscr.io/linuxserver/prowlarr:latest`):** `POST /api/v1/indexer/test` -> **`HTTP 200`**.
   - **Real `pg_dump`/restore:** byte-for-byte match verified.
   - **Live `/browser` (`http://192.168.3.33:15173`, `SulmarBrowser`):** Steps 1–9 **PASS** after `890c554e` (`navigator.locks?.request`) and `ed0b90f5` (`download_nzb` guard); dual-stack IPv4-first DNS pinning fixed in `cd8bb233`.
2. **Independent Review Rounds on Draft PR #1 (3-round cap reached):**
   - **Round 1 (`30c263f6`, review `6539425457`):** 18/18 findings fixed, replied, and resolved.
   - **Round 2 (`c93f2d5f`, review `6539564884`):** 10/10 findings fixed, replied, and resolved (+ `issuecomment-8173108246`).
   - **Round 3 (`75284e3e`, review `6539656750`):** 5/5 findings fixed, replied, and resolved (`editErrorMsg` + `0..=32767`, NZBGet `result <= 0`/`false`, atomic push quota reserve+refund, `push_nzb_to_sabnzbd` metrics, unit tests for `check_client_json_ok`, `append_subpath`, and 9 blocked SSRF CIDRs).

## Wave 3 — 5-Print Arcadia NZB Visual Redesign & `TitleGroup` Catalog Integration (2026-12-29)

1. **Backend & OpenAPI (`backend/storage/`, `backend/api/`, `.sqlx/`, `frontend/src/services/api-schema/api.ts`):**
   - `NzbReleaseSummary` now joins `title_groups` to expose `title_group_name` and `cover_url`.
   - `SearchNzbQuery` supports batch `title_group_ids` (comma-separated, up to 100 IDs).
   - `resolve_title_and_edition_tx` validates `(title_group_id, edition_group_id)` ownership on upload and metadata update, auto-infers `title_group_id` from `edition_group_id`, and clears stale `edition_group_id` when `title_group_id` changes or clears.
   - `torrent_repository.rs` (`search_torrents` & `find_latest_uploads`), `stats_repository.rs` (`find_home_stats` `titles`), and `handlers/nzb/mod.rs` (`arc.home_page_cache.latest_uploads` invalidation) include NZB-backed `TitleGroups` across catalog search, home latest uploads, and stats.
   - `backend/api/tests/test_nzb.rs` expanded with assertions for `EditionGroup -> TitleGroup` auto-linking, `cover_url`/`title_group_name`, anonymous `uploaded_by_id == 0` masking, mismatched `(title_group_id, edition_group_id) -> 400`, `title_group_ids` batch filter, `/api/search/torrents/lite` & `/api/home` inclusion, and failed-push daily download quota refund.
   - Verified: `cargo fmt --all -- --check` **PASS**, `cargo sqlx prepare --workspace` **PASS**, `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` **PASS**, `test_nzb` **1/1 PASS (`3.25s`)**, `test_upload_torrent_refreshes_cached_home_latest_uploads` **1/1 PASS (`4.07s`)**.
2. **Frontend 5-Print Redesign (`frontend/src/`):**
   - Charcoal-obsidian Aura dark palette + default `'pt-BR'` locale (`main.ts`), `1480px` layout container (`layout.css`), single unified `TopBar.vue` + `MenuBar.vue` + `DesktopNavMenu.vue` (`A Arcadia NZB` | `Catálogo`, `Calendário`, `Pedidos`, `Fórum` | `Buscar anime...` | `+ Enviar NZB` | `🔔` | cat avatar + username menu).
   - **Print 1 (`/anime` — `AnimeCatalogView.vue`):** `Catálogo de animes`, 6 filter selects (`Gênero`, `Ano`, `Formato`, `Áudio`, `Legendas`, `Resolução`), Grid/List switcher, 6-column `2:3` poster cards with bookmark button, year, and mint-green `N NZBs`.
   - **Print 2 (`/nzb/upload` — `NzbUploadView.vue`):** Top wide anime banner, 2-column `Enviar NZB` form with dashed `.nzb`/`.nzb.gz` drag-and-drop validation zone + file pill + 3-row metadata selects (`Anime`, `Temporada`, `Episódio`, `Fonte`, `Resolução`, `Codec`, `Áudio`, `Legenda`) + collapsible advanced/batch section + right `Prévia` poster card (`✓ Arquivo validado`).
   - **Print 3 (`/` & `/calendar` — `HomeView.vue`):** `DESTAQUE DO CATÁLOGO` hero spotlight, `Calendário de lançamentos` (BRT, week navigation, 7 day pills, daily schedule cards), `Meus alertas` sidebar with live `ToggleSwitch`, and collapsible community accordion.
   - **Print 4 (`/title-group/:id?view=episodes` — `TitleGroupView.vue`):** Breadcrumb `Catálogo / <Título> / 1ª temporada`, left poster, expandable `Episódio NN` cards with multi-version checkbox table (`Grupo | Fonte | Vídeo | Áudio | Legenda | Tamanho | NZB`), and sticky `Seleção` card (`Baixar NZB` + `Enviar ao SABnzbd`).
   - **Print 5 (`/title-group/:id` — `TitleGroupView.vue`):** `<Título> — 1ª temporada (Ano)`, wide scenic banner, `Sinopse`, `Temporada completa` grouped into `Blu-ray` & `WEB-DL` bars, `Ver N episódios →` link, collapsible community/technical panel, and right `2:3` poster + `Estúdio / Ano / Formato / Links` card.
   - Verified: `oxlint` **PASS**, `eslint` **PASS**, `stylelint` **PASS**, `knip --include files` **PASS**, `check-format` **PASS**, `vue-tsc --build` **PASS**, `vitest --run` **14/14 (367/367) PASS**, `vite build` **PASS (`12.02s`)**.

## Next Exact Task (Handoff to Codex)

1. **Rebuild & Redeploy Isolated NAS Preview (`http://192.168.3.33:15173`):**
   - SSH to `root@192.168.3.33` (key `~/.ssh/id_ed25519_truenas_codex`), update `/mnt/Curitiba/.arcadia-nzb-ci-tmp/repo` to latest `feature/usenet-nzb` (never touch any production container or Dockge stack; only operate on `compose.yml` + `/mnt/Curitiba/.arcadia-nzb-ci-tmp/compose.verify.yml` with `--env-file /mnt/Curitiba/.arcadia-nzb-ci-tmp/.env.verify` under project `arcadia-nzb-verify`).
   - Rebuild & recreate `backend` and `frontend` (`docker compose -p arcadia-nzb-verify --env-file /mnt/Curitiba/.arcadia-nzb-ci-tmp/.env.verify -f /mnt/Curitiba/.arcadia-nzb-ci-tmp/repo/compose.yml -f /mnt/Curitiba/.arcadia-nzb-ci-tmp/compose.verify.yml up -d --build backend frontend`), waiting until `arcadia-nzb-verify-backend-1` and `arcadia-nzb-verify-db-1` are `healthy` (note: keep existing Postgres volume so user `tucho` (`id=5`) and `Sulmar` (`id=3`) remain intact!).
2. **Seed the 12 Anime `TitleGroups` + `EditionGroups` + Studio `Artists` + `Frieren` Season Packs & Multi-Version Episodes in Preview DB:**
   - Currently `title_groups` in `arcadia-nzb-verify-db-1` has `0` rows (`16` unlinked `nzb_releases`).
   - Seed the 12 anime from Print 1 (`Frieren` 2023, `Solo Leveling` 2024, `Dandadan` 2024, `One Piece` 1999, `Demon Slayer` 2019, `Spy x Family` 2022, `Apothecary Diaries` 2023, `Vinland Saga` 2019, `Attack on Titan` 2013, `Jujutsu Kaisen` 2020, `Haikyu!!` 2014, `Chainsaw Man` 2022) with reachable `covers` (2:3 posters) and wide `screenshots` banners, studio affiliations (`Madhouse`, etc.), `Blu-ray` & `WEB-DL` season-pack NZBs + Episode 01–04 multi-version NZBs (`Sora`, `Hikari`, `Neko`) linked to `Frieren`, and `nzb_anime_watchlist` entries (`Frieren e a Jornada para o Além`, `Dandadan`, `One Piece`, `Spy x Family`) for `tucho` (`id=5`) and `Sulmar` (`id=3`). Never use the name "Felipe" in synthetic data.
3. **Visual & Interactive Verification on `http://192.168.3.33:15173`:**
   - Verify `/`, `/calendar`, `/anime`, `/title-group/:frierenId`, `/title-group/:frierenId?view=episodes`, and `/nzb/upload` match the 5 design prints end-to-end with zero console/network errors, and update Draft PR #1 (`https://github.com/JoaoForce/Arcadia/pull/1`).
