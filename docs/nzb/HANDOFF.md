# HANDOFF — Arcadia NZB

- **Date:** 2026-12-29
- **Agent:** Antigravity (Execution Mode)
- **Repository:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`)
- **Branch:** `feature/usenet-nzb` (base `main` @ `aa581e686bca3e3d5a92419846b78a8334c9067b`)
- **Current Phase:** Wave 4 complete — **Community, Wiki, Profile (Zero Torrent Jargon), Real-Indexer Newznab Integrations & Staff Dashboard Redesign + Seeded Preview & Live `/browser` QA PASS**
- **Issues / PRs:** `has_issues: false` on fork. Draft PR #1 (`feature/usenet-nzb` -> `main`, no auto-merge): `https://github.com/JoaoForce/Arcadia/pull/1`
- **Live Preview (temporary, LAN-only):** `http://192.168.3.33:15173` (3 isolated containers on TrueNAS `192.168.3.33`: `arcadia-nzb-verify-{db,backend,frontend}-1` under `/mnt/Curitiba/.arcadia-nzb-ci-tmp`, deployed with Wave 4 UI + 12 curated anime `TitleGroups`, 24 `EditionGroups`, 5 PT-BR NZB Requests, 2 Forum Categories / 4 Subcategories / 5 Threads / 10 Posts, 3 Curated Collages / 12 Entries, PT-BR Wiki `#1` & `#2`, 4 Usenet User Classes, and 4 active Push Integrations)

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

3. **Live NAS Preview Deployment & `/browser` Visual QA (`http://192.168.3.33:15173`):**
   - Deployed `ee2bfa72` + Wave 3 polish to isolated `arcadia-nzb-verify-{backend,frontend}-1` (`healthy`, `0` production containers affected, backups saved in `/mnt/Curitiba/.arcadia-nzb-ci-tmp/recovery-ee2/`).
   - Seeded & linked the 12 curated anime `TitleGroups` (`Frieren`, `Solo Leveling`, `Dandadan`, `One Piece`, `Demon Slayer`, `Spy x Family`, `Apothecary Diaries`, `Vinland Saga`, `Attack on Titan`, `Jujutsu Kaisen`, `Haikyu!!`, `Chainsaw Man`), 24 `Blu-ray`/`WEB-DL` `EditionGroups`, 11 studio `Artists`, 9 genre tags (`44` applied tags), `AniList` + `MyAnimeList` external links, 4 distinct `Frieren` episode scene stills, `Meus alertas` watchlist entries, and `SABnzbd` push target (`http://172.16.19.1:9099`).
   - Verified all 5 screens interactively via `/browser` (`0` console errors, `HTTP 200` on all pages & AniList/Crunchyroll artwork, `.nzb` dropzone validation pill `✓ Arquivo validado`, genre filtering, and `Enviar ao SABnzbd` push).

## Wave 4 — Community, Profile, Wiki, Real-Indexer Newznab Integrations & Staff Dashboard Redesign (2026-12-29)

1. **Full PT-BR Localization & Zero-BitTorrent User Profiles (`frontend/src/i18n/pt-BR.json`, `UserView.vue`, `UserSidebar.vue`, `UserSettingsView.vue`, `ParanoiaSettingsTable.vue`):**
   - Expanded `pt-BR.json` (~714 lines) covering community, forum, requests, collages, wiki, stats, settings, notifications, and staff administration modules.
   - Removed remaining BitTorrent terminology (`Ratio`, `Seeding`, `Leeching`, `Snatched`, `Hit and runs`, `Freeleech tokens`, `Passkey`, `Clients and IP-Addresses`, empty torrent tables) from member profiles and settings; added `PERFIL DO MEMBRO` hero, NZB KPI strip, `Acesso Externo & API Newznab` endpoint/key card, `Últimos NZBs enviados`, and Usenet-adapted `Resumo da Conta` + `Atividade na Comunidade` sidebar (`0` occurrences of 9 legacy BitTorrent terms verified live across `/user/5`, `/user/3`, own profile, and `/user-settings`).
2. **Requests, Forum, Collages & Wiki PT-BR Redesign (`TorrentRequest*`, `Forum*`, `Collage*`, `WikiView.vue`, `Caddyfile`):**
   - **Pedidos (`/torrent-requests`, `/torrent-request/:id`, `/new-torrent-request`):** Arcadia NZB header, status filter pills, `+ Novo pedido` mint CTA, `/nzb/upload` action routing, PT-BR submit label, and 5 seeded anime NZB requests with `BP` bounties.
   - **Fórum (`/forum`, `/forum/sub-category/:id`, `/forum/thread/:id`):** Charcoal-obsidian + mint redesign, BBCode-clean latest post previews, and seeded PT-BR categories, subcategories, threads, and replies.
   - **Collages (`/collages`, `/collage/:id`):** `Coleções Curadas` 3-column visual cover cards grid + table, non-overlapping detail header, PT-BR sidebar charts, and 3 seeded anime collections (12 entries).
   - **Wiki (`/wiki/article/2`, `/wiki/article/1`):** 2-column `Wiki & Documentação` layout with quick navigation pills, graceful not-found handling, and PT-BR Quick Guide (`#2`) + Quality Rules (`#1`).
   - **Caddy Unauth Fallback (`frontend/Caddyfile`):** Served valid empty JS/CSS fallbacks on `/custom_unauth.js` and `/custom_unauth.css` when optional custom files are absent (`0` console `SyntaxError` on `/login` & `/register`).
3. **Real-Indexer Newznab Integrations Hub & Staff Dashboard (`NzbIntegrationsView.vue`, `StaffDashboardView.vue`):**
   - **`/nzb/integrations`:** Accessible to all members with copyable Server URL, API Path `/api/newznab`, Full Endpoint, Anime RSS feed (`cat=5070`), Capabilities XML link, 1-click `+ Gerar chave Newznab` API key generator/manager, Prowlarr/Sonarr/Radarr/SABnzbd/NZBGet/AIOStreams/Nuvio setup cards, Newznab categories map (`2000`–`8000`), and permission-gated Admin Push Clients & Webhooks (`Online` status + live `Testar conexão` health check).
   - **`/staff-dashboard`:** Redesigned `Painel da Administração` with quick links, 4 NZB KPI cards, 2-column vertical PT-BR navigation sidebar, built-in `Moderação NZB` (`Fila de Moderação de Releases NZB`) first tab, and all 15 Arcadia staff modules (`staffDashboard.test.ts` 8/8 PASS, Vitest 14/14 files / 367/367 tests PASS).
   - **Live `/browser` End-to-End QA (`http://192.168.3.33:15173`):** All 8 user-requested areas verified PASS at `1440x900` with `0` console errors and `0` HTTP `>= 400` responses.

## Remaining Pending Items / Next Steps

1. Enable GitHub Actions on `JoaoForce/Arcadia` (repo admin UI; `/actions/permissions` returned HTTP 403) and review Draft PR #1 CI run before marking Ready for Review.
2. Validate against production/live Ether, AIOStreams, InfiniDysk, Nuvio, SABnzbd, NZBGet, Sonarr, Radarr, Lidarr, and NZBHydra2 instances (currently proven via mocks + real Prowlarr container).
3. Tear down temporary isolated preview `arcadia-nzb-verify-{db,backend,frontend}-1` and `/mnt/Curitiba/.arcadia-nzb-ci-tmp` once user approves, and proceed with Phase 12 legacy BitTorrent (`tracker/`, `bip_metainfo`, `serde_bencode 0.2.4`) removal after cutover sign-off.


2026-12-29 — Notifications: grouped navigation with mobile selector and localized mentions empty state. Verify /notifications?tab=mentions at 390px and desktop, switch to forum replies, then use browser Back. Check unread links with a browser fixture before exercising read actions.

2026-12-29 — [NZB community UI audit](COMMUNITY_UI_REVIEW.md). Next check the privileged settings and historical events with dedicated fixtures. Keep legacy IDs distinct from NZB release IDs.

## 2026-12-30 — NZB request completion and staff UI

Backend fd6542ce adds native request fill, reversal, history and NZB safeguards for empty-title cleanup. The default UI accepts a release link or ID and asks for confirmation after upload. Staff screens separate legacy controls and keep stored permissions intact. Local verification covered 32 Rust integration tests and the 16 dashboard modules in Portuguese and English. See docs/nzb/COMMUNITY_UI_REVIEW.md for reproduction steps and metadata limits. Backend 7bcd1daf adds moderator-verified metadata for channels, sampling, features, language and other technical requirements. Next, open the metadata editor for an approved NZB on a test database, confirm its media facts, then verify the request match and reversal as described in the review. Never infer missing data to award a bounty.

## 2026-12-30 — Preview QA for staff and requests

All 16 staff sections opened under an administrator on the isolated preview. Historical denied paths were preserved as audit evidence. A synthetic request paid 50 BP to the NZB uploader and 50 BP to the member who filled it. The request actions now support keyboard use, reopening has a visible label, and the client refreshes balances after reversal. Verify the history link, counter and both balances after reopening, then refund the test vote during cleanup.

## 2026-12-30 — Staff dashboard visual review

Inspected the 16 preview sections with an administrator in Edge. Fixed compressed table headers and subjects at desktop widths, wrapping of NZB release names and maintenance actions, unlabeled creation controls, empty states and missing translations. Check both empty and populated tables when reviewing these screens. Historical API paths must remain accurate.

### Follow-up on the deployed dashboard

Reviewed all 16 staff sections in Edge on the isolated preview. The file picker needs a nonempty localized fallback because an empty slot restores the PrimeVue English default. Keep the period visible in the tag filters and the approved host hint separate from its field label.

### Administrative conversation list

Display localized titles for the exact request notices sent by the system account. Preserve stored subjects, search terms and all user-authored content. The dashboard regression test checks the sender and exact match.

### Shared palette and contrast review

Align dark surfaces, link colors, muted text, status indicators, and form borders with the charcoal reference. Respect the active light/dark scheme across the catalog, forum, dashboard, profile, and NZB forms. Run npm run test:unit -- --run src/palette.test.ts in frontend. Next, visually compare both themes in the internal browser on /staff-dashboard?tab=allConversations, /notifications?tab=mentions and the catalog. The browser was unavailable during this change. Verify alias discovery separately. On the isolated fixture the REST query for Frieren matched 20 releases, while Sousou no Frieren matched none.

### Discovery, release quality and observability
Migration 20261230181500 adds staff availability observations and a recent index. REST and Newznab share ranked title/alias matching and codec equivalents. GET /api/nzb adds is_batch, release_group and needs_review. GET /api/nzb/integration-events requires ManageNzbIntegrations and omits raw errors. Run cargo test -p arcadia-api --test it test_nzb. The frontend health check uses the internal HTTP listener.

## 2026-12-30 — MyAnimeList Top Specials Integration, Discovery UI & Preview Sync

1. **MyAnimeList Native Integration (`backend/api/src/services/mal_service.rs`, `handlers/nzb/mal.rs`, `handlers/external_db/get_myanimelist_data.rs`):**
   - Triple-resilient MyAnimeList metadata & ranking provider with 6-hour in-memory TTL cache (`MalRankingCache`): official MyAnimeList API v2 (`api.mal_client_id`), configurable Jikan v4 (`api.jikan_base_url`), and keyless official AniList `idMal` GraphQL bridge.
   - `GET /api/nzb/anime/mal/top?kind=special|all|tv|movie|ova|bypopularity`: enriches ranked entries with live Arcadia NZB coverage (`match_mal_entries_in_catalog` matching `nzb_releases.mal_id` and `title_groups.external_links` via compile-time `sqlx::query_as!`).
   - `POST /api/nzb/anime/mal/import`: idempotent 1-click import of any `https://myanimelist.net/anime/<id>` URL or numeric ID into `title_groups` with aliases, `especial` tag, studio, year, and cover/banner.
   - `POST /api/nzb/anime/mal/sync-collage`: idempotent sync of official `Staff Picks` collage (`"Top Especiais — MyAnimeList"`) with `#rank · ★ score MAL` notes and coverage counts.
   - Built-in `myanimelist` external source (`GET /api/external-sources/myanimelist`) + OpenAPI v7.17.0 `api-schema/api.ts` regenerated.
2. **Frontend Vitrine, 1-Click Upload & UI Polish (`AnimeCatalogView.vue`, `NzbUploadView.vue`, `MobileNavMenu.vue`, `CollageSearchView.vue`, `CollagesTable.vue`, `ApplyForm.vue`):**
   - `/anime`: accessible `Acervo Arcadia | Top MyAnimeList` tablist (`★ Top Especiais` default), coverage filter (`Todos / Disponíveis / Faltando`), `Formato: Especial` filter, `Ver NZBs` / `+ Pedir NZB` / `Importar ficha` actions, and `Sincronizar Coleção Oficial`.
   - `/nzb/upload`: 1-click MyAnimeList URL/ID import bar auto-filling anime `TitleGroup`, `mal_id`, `anilist_id`, format, aliases, and MAL score badge on `Prévia`.
   - Preserved and finalized all 11 collaborator discovery/quality UI files (`NzbQuality.vue`, `NzbDetailView.vue`, `NzbSearchView.vue`, `NzbIntegrationsView.vue`, `StaffDashboardView.vue`, moved `StaffDashboardView.test.ts` into `src/views/__tests__/`), fixed dark mobile hamburger contrast, eager top collage covers + PT-BR category labels, and PT-BR `/apply` placeholder.
3. **Verification:**
   - Rust: `cargo fmt --all -- --check` **PASS**, `cargo sqlx prepare --workspace --check` **PASS**, `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` **PASS**, `test_nzb` (including `test_myanimelist_top_import_and_collage_sync`), `test_external_sources` (5/5), `test_config` (3/3), `test_nzb_title_is_not_empty`, `test_nzb_verified_media_requires_moderation` **ALL PASS**.
   - Frontend: `oxlint`, `eslint`, `stylelint`, `knip`, `prettier --check`, `vue-tsc --build`, `vitest` (**18/18 files, 392/392 tests PASS**), `vite build` **ALL PASS**.

## 2026-12-30 — Unified AniDB + AniList + MyAnimeList Integration & Broken-Name Reconciliation

1. **Unified 3-Provider Hub & Broken-Name Repair (`backend/common/src/nzb/`, `backend/storage/`, `backend/api/src/services/anime_hub_service.rs`, `handlers/nzb/mal.rs`, `handlers/external_db/get_anidb_data.rs`):**
   - **Broken-Name Parser & Unicode Hygiene (`release_name.rs`, `newznab_xml.rs`):** Added yEnc quoted subject unwrapping, styled mathematical Unicode & Roman numeral folding (`𝟐𝟎𝐭𝐡 -> 20th`, `Ⅳ -> IV`), expanded technical/format stop tokens (`SPECIAL`, `OVA 01`, `COMPLETE`, `Blu-ray`, `AVC`, `H264`/`H265`, `10bit`, `FLAC`, `PT-BR`, `Vol`, `CBZ`/`EPUB`, ordinal seasons `2nd Season`), corrupted synopsis-alias rejection (`is_valid_title_alias` `<= 95` chars / `<= 14` words), and Newznab `anidbid` search + `<newznab:attr name="anidb">`.
   - **Additive Migration & Storage (`20261230213000_nzb_anidb_and_episodes.sql`, `nzb_repository.rs`):** Added `nzb_releases.anidb_id` + partial index and `nzb_title_anime_metadata` (`anidb_id`, `anilist_id`, `mal_id`, `tvdb_id`, `tmdb_id`, `imdb_id`, `format_kind`, `mal_score`, `anidb_score`, `studio_name`, `episode_titles` JSONB), plus compile-time SQLx reconciliation helpers and refreshed `.sqlx/` cache.
   - **Unified Anime Hub (`anime_hub_service.rs`):** 24h disk+memory cached AniDB `anime-titles` dump (`ScudLee/anime-lists` mirror + `anidb.net` gzip fallback) + `Fribb/anime-lists` cross-ID graph (`anidb <-> anilist <-> mal <-> tvdb <-> tmdb <-> imdb`) + AniList GraphQL (`streamingEpisodes`, HD covers/banners, studios) + MyAnimeList (`mal_service.rs` with PT-BR genre normalization) + optional rate-limited (`>= 2.5s`, 12h ban circuit-breaker) live AniDB HTTP XML API (`api.anidb_client`).
   - **Endpoints:** Built-in `"anidb"` external source (`GET /api/external-sources/anidb`), `POST /api/nzb/anime/resolve` (accepts AniDB/AniList/MAL URL/ID or raw `.nzb` filename), `GET /api/nzb/anime/metadata/{title_group_id}`, `POST /api/nzb/anime/reconcile` (`ModerateNzb`), automatic non-blocking upload/batch-import enrichment, and Newznab `anidbid` support.
2. **Frontend Refinements Preserving 100% Charcoal + Mint Design (`NzbUploadView.vue`, `AnimeCatalogView.vue`, `TitleGroupView.vue`, `NzbSearchView.vue`, `NzbDetailView.vue`, `StaffDashboardView.vue`):**
   - `/nzb/upload`: Extended `.mal-import-box` to 1-click **AniDB / AniList / MyAnimeList URL, ID, or broken `.nzb` filename** resolution (with automatic lookup on `.nzb` file drop), 3-provider ID chips (`AniDB #... · AniList #... · MAL #...`), and `AniDB ID / URL` field under `Opções avançadas`.
   - `/anime`: 2-line title clamp on `Acervo Arcadia` and `Top MyAnimeList` cards, synopsis-alias suppression, PT-BR normalized tag display, and `AniList ↗` / `MAL ↗` quick links.
   - `/title-group/:id`: Hydrates `nzb_title_anime_metadata` for accurate `Especial`/`OVA`/`Filme` headers, real studio names, real episode titles on `?view=episodes`, wrap-safe flex chips (`AniDB ↗`, `AniList ↗`, `MyAnimeList ↗`, `TVDB ↗`, `TMDB ↗`, `IMDb ↗`), and horizontal-fit `.versions-table` at `1440x900`.
   - `/nzb`, `/nzb/:id`, `/staff-dashboard`: Canonical title + separate release line in `/nzb` `Lista` view, non-clipping resolution badge on `/nzb` cards, `ANIDB` filter in `Busca avançada`, `AniDB ID` & `MyAnimeList ID` + 1-click auto-fill in `/nzb/:id` edit dialog, and `"Reconciliar Nomes & IDs (AniDB / AniList / MAL)"` action in `/staff-dashboard`.
3. **Verification:**
   - Rust: `arcadia-common --lib` (**13/13 PASS**), `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` (**PASS**), `anime_hub_service` (**2/2 PASS**), `mal_service` (**2/2 PASS**), `api_key_scopes` (**12/12 PASS**), `test_nzb` (**5/5 PASS**, including `test_unified_anidb_anilist_mal_and_broken_name_reconcile` + shared TMDB/IMDb franchise collision regression), `test_external_sources` (**5/5 PASS**), `test_config` (**3/3 PASS**).
   - Frontend: Regenerated `api-schema/api.ts` via `openapi-generator-cli:v7.17.0`; `oxlint`, `eslint`, `stylelint`, `knip`, `prettier --check`, `vue-tsc --build`, `vitest` (**18/18 files, 392/392 tests PASS**), `vite build` **ALL PASS**.
4. **Post-Audit Fixes & Live Preview Verification (`http://192.168.3.33:15173`):**
   - `72c20b20`: Replaced stale 2021 `ScudLee/anime-lists` dump with active 2026 `Anime-Lists/anime-lists` mirror (+ `anidb.net` gzip fallback), split AniList GraphQL queries (`id` / `idMal` / `search`) to avoid `404` on explicit `null` args, added in-memory caches (`anilist_cache` & `MalRankingCache.singles`), and reused local `nzb_title_anime_metadata` during reconciliation.
   - `b995f8fe`: Replaced PrimeVue `<Tag>` with non-clipping `.nzb-res-pill` on `/nzb` `Capas` cards, prevented single-token `H1` letter-by-letter wrapping on `/nzb/:id`, and filtered lowercase studio slugs (`artland`, `shuka`, `mappa`) out of PT-BR genre tags in `/anime` `Lista` view.
   - Franchise isolation fix: Restricted `find_existing_anime_title_group` matching in `anime_hub_service.rs` to per-entry anime URLs (`anidb.net/anime/`, `anilist.co/anime/`, `myanimelist.net/anime/`), never shared franchise TMDB/IMDb URLs (preventing `Kanketsu-hen` `tg #26` from overwriting `Attack on Titan` `tg #21`), and gated internal `upsert_title_anime_metadata` on `import_to_catalog == true`.
   - Live `/browser` QA (`1440x900`, `390x844`, Dark & Light mode): **0** JS console errors, **0** HTTP `>= 400` responses; verified `ONE PIECE FAN LETTER — Especial (2024)` / `Toei Animation`, `Frieren` (`AniDB #17617`, `AniList #154587`, `MAL #52991`, `TVDB #424536`, `TMDB #209867`, `IMDb tt22248376`, 28 episode titles, `The Journey's End`), non-overflowing `.versions-table`, clean `1080p`/`720p` pills, and Newznab `t=tvsearch&anidbid=17617` (`18` items).

### Anime identification and review
Season-aware matching guards against mismatched formats, years and IDs. Staff with moderate_nzb can preview, confirm and reverse release changes through /api/nzb/anime/quality. Keep the original filename and linked edition. Treat distinct seasons as review candidates. Check stale previews and audit history before retrying.

Preview verification on 2026-12-30: moderator 5 reviewed release 1 (E04 to E05, undo, reapply) and 6 (S02 AniDB 17196, AniList 145064, MAL 51009). Release 71 remains incomplete without a verified AniDB match. The spelling suggestion Friren requires manual selection. Use Staff dashboard > Metadata quality for subsequent review.

## 2026-12-30 — Catalog Completeness Matrix, Gaps Tab & 1-Click Episode Requests

1. **Backend & Storage (`a44535e4`, `793347d9`):**
   - Additive migration `backend/storage/migrations/20261231013000_nzb_catalog_completeness.sql` adding `total_episodes`, `aired_episodes`, `primary_season`, `season_episode_counts` to `nzb_title_anime_metadata` and partial index `nzb_releases_completeness_idx`.
   - Extended `NzbTitleAnimeMetadataRow`/`UpsertNzbTitleAnimeMetadata`, added OpenAPI schemas (`TitleCompletenessResponse`, `SeasonCompletenessRow`, `EpisodeCompletenessSlot`, `TitleSiblingSeasonLink`, `NzbCatalogGapsQuery`, `NzbCatalogGapsResponse`, `NzbCatalogGapItem`), and 5 compile-time `sqlx::query_as!` repository methods (zero N+1 SQL).
   - Updated `anime_hub_service.rs` with AniList `status`/`nextAiringEpisode` (`aired_episodes = next - 1`) and optional `fetch_tmdb_tv_season_counts`.
   - Added `backend/api/src/handlers/nzb/completeness.rs` with pure `compute_title_completeness(...)` (supporting partial batch ranges + `nzb_release_files`, fallback `parse_release_name`, 200-slot visual cap with exact totals, `Especiais` (`season 0`) outside `overall`, absolute numbering, standalone specials like `tg #25`, and sibling filtering excluding specials/movies/same-season collisions), lazy backfill, `GET /api/nzb/title-groups/{id}/completeness`, and `GET /api/nzb/catalog-gaps`.
   - Regenerated `.sqlx/` and `frontend/src/services/api-schema/api.ts`.
2. **Frontend (`a44535e4`):**
   - Added `TitleCompletenessCard.vue` (Charcoal + Mint theme-safe tokens, 3-state legend, `Só incompletas`, conditional `Numeração absoluta`, sibling chips, active filter chip, native `>= 24px` buttons with `aria-label`/`aria-pressed`/`:focus-visible`).
   - Integrated into `TitleGroupView.vue` (Overview Print 5 below `Temporada completa` with `#season-packs-section` highlight + Episodes Print 4 compact matrix with on-demand fetch when `total_loaded_releases > 100`).
   - Added `?title_group_id`/`?season`/`?episode` hydration & prefill in `NewTorrentRequestView.vue` and `CreateOrEditTorrentRequest.vue`.
   - Added 3rd `Lacunas` tab (`#tab-catalog-gaps`) in `AnimeCatalogView.vue` keeping `Acervo Arcadia` default intact.
   - Added `nzb.completeness.*` keys in `pt-BR.json`/`en.json` and 4 Vitest tests in `TitleCompletenessCard.test.ts`.
3. **Verification:**
   - Local PG 16 (`127.0.0.1:5439`, superuser `arcadia`): `cargo fmt --all -- --check`, `cargo sqlx prepare --workspace --check`, `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings`, `arcadia-common --lib` (13/13), `arcadia-api completeness --lib` (6/6), `test_nzb` (6/6), `test_api_keys` (8/8), `test_external_sources` (5/5), and 4/4 hygiene scripts (`check_migrations.sh`, `check_sqlx_compile_time_only.sh`, `check_fixmes.sh`, `check_versions_non_root_toml.sh`).
   - Frontend: `oxlint`, `eslint`, `stylelint` (`npx stylelint "**/*.{css,vue}"`), `knip`, `check-format`, `type-check`, `vitest` (19/19 files, 397/397 tests), `vite build`.
   - Live isolated preview (`http://192.168.3.33:15173`, backup `/mnt/Curitiba/.arcadia-nzb-ci-tmp/recovery-completeness-20261230-223349/arcadia_db.dump`, 514,161 bytes; 3 containers `healthy`, `NAS_UNHEALTHY=NONE`):
     - `tg #13` (`Frieren`): `28/28 (100%)`, `official`, `5` individual + `23` pack_only, `S00 Especiais 1/1`.
     - `tg #21` (`Attack on Titan`): `25/25 (100%)`, `official`, `season_pack`, `siblings=[]`.
     - `tg #25` (`ONE PIECE FAN LETTER`): `1/1 (100%)`, `complete`, `siblings=[]`.
     - `tg #37` (`Suzume no Tojimari`): `is_episodic=false`.
     - `GET /api/nzb/catalog-gaps`: `all=5` (`pack_only`: `#21, #15, #13, #16, #14`), `missing_episode=0`.
   - Pending: interactive `/browser` visual QA (`d9da75bf-5e8d-49d9-b8c1-567808df80ab`) paused at `/login` (requires user sign-in inside the browser pane).

### Gap review
Use local numbering for overlapping seasons unless absolute numbering is explicit. Recover partial ranges and inspect batch files before assuming full coverage. Retry missing provider data independently. Catalog gaps use offset and limit with title ID as the final sort key.

### Catalog load and provider resilience
A per-instance snapshot shares sorted catalog gaps for up to five seconds. Search, filtering and paging run against this snapshot. Matrix backfill uses at most eight concurrent titles, skips duplicates and falls back to local data after 2.5 seconds. A subsequent request can retry.

### 2026-12-31 — Discovery and calendar
GET /api/nzb/anime/cards returns approved, non-deleted category 5070 aggregates in blocks of 500 using offset. A day=YYYY-MM-DD query returns up to 501 indexed releases in America/Sao_Paulo. The UI displays 500 and warns on truncation. Separate opt-in AniList tab via airing=YYYY-MM-DD, up to 50 broadcasts, 15 minute cache, 2.6 second deadline. No local watchlist identifiers sent. Home uses the first block. Catalog fetches all blocks before client filtering, so recheck time and memory with 10k cards. Calendar and home are separate routes. Test with cargo test -p arcadia-api --test it test_nzb and npm --prefix frontend run test:unit -- --run. Next verify /, /calendar, /anime, /staff-dashboard?tab=animeQuality and all remaining panels with tucho in the internal browser. Shallow tests do not validate panel contents.

### 2026-12-31 — Editorial picks and quality
Migration 20261231020000 adds nzb_spotlights and nzb_quality_preferences. Manage up to five eligible titles under /staff-dashboard?tab=siteHighlights. Clearing restores automatic picks. Forum highlights are independent. Episode selection saves one explicit criterion per signed-in account. Recheck after reload and reset to latest. Run cargo test -p arcadia-api --test it test_nzb and npm --prefix frontend run test:unit -- --run. Next verify concurrent editorial changes and large catalog filtering.
