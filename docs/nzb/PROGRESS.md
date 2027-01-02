# PROGRESS — Arcadia NZB

Status legend: `DONE` | `IN PROGRESS` | `BLOCKED` | `PENDING` | `SKIPPED`

| Phase | Title | Status | Notes |
| --- | --- | --- | --- |
| 00 | Repo init, upstream remote, `feature/usenet-nzb` branch | DONE | Cloned, pushed `feature/usenet-nzb` (`exit 0`) |
| 01 | Audit & baseline | DONE | Static audit + `/ponytail-audit` + frontend baseline PASS |
| 02 | AI agent documentation (`AGENTS.md`, `docs/nzb/*`, ADRs) | DONE | Core suite and ADRs 0001–0005 (`9bf19701`) |
| 03 | Native Usenet/NZB domain architecture | DONE | `backend/common/src/nzb/` + schema (`b4411d48`) |
| 04 | Secure Rust NZB parser + fixtures/tests | DONE | `quick-xml 0.43.0` + `flate2 1.1`; 13/13 unit tests PASS (`0.05s` synthetic 500-file/5,000-seg test) |
| 05 | PostgreSQL/SQLx migrations & repositories | DONE | 8 migrations on PG 16.15; `nzb_repository.rs` verified live (`test_nzb` IT PASS) |
| 06 | Newznab API (`caps`, `search`, `tvsearch`, `movie`, `music`, `book`, `get`) | DONE | `/api/newznab` + `RedactingRootSpanBuilder` + `test_nzb` IT PASS |
| 07 | Priority integrations (Ether, AIOStreams, InfiniDysk, Nuvio) | DONE | Official repos verified; SSRF guard w/ DNS pinning + shared `CircuitBreakerRegistry` + SABnzbd/InfiniDysk push/health; no Telegram/Discord/n8n |
| 08 | Usenet clients & automation (SABnzbd, NZBGet, *arr, NZBHydra2) | DONE | Newznab RSS/XML, SABnzbd/InfiniDysk `addfile`, NZBGet JSON-RPC `append`, webhooks verified live; real `lscr.io/linuxserver/prowlarr:latest` test **HTTP 200 PASS** |
| 09 | Anime catalog & release parser | DONE | `anilist` GraphQL external source + release parser + 5-print `AnimeCatalogView` (6 filter pills, Grid/List, 6-col poster cards w/ bookmark & NZB counts) |
| 10 | Frontend Vue 3 + PrimeVue + `pt-BR`/`en` | DONE | Full 5-print Arcadia NZB UI + Wave 4 redesign (`Pedidos`, `Fórum`, `Perfil` w/ 0 torrent mentions, `Collages`, `Wiki` `/wiki/article/2`, real-indexer `/nzb/integrations`, and 2-col `/staff-dashboard` w/ `Moderação NZB`) deployed to `http://192.168.3.33:15173` and verified via all 8 frontend checks + live `/browser` QA **PASS** |
| 11 | Community features preservation & reputation adaptation | DONE | Community tables/routes/tests preserved (`996/996` Linux/PG18 PASS); `Pedidos`, `Fórum`, `Collages`, `Wiki`, `Perfil` & `Staff Dashboard` modernized & seeded in PT-BR; `NzbUploadReward` (+10 BP) & honest Usenet grab disclaimer verified live |
| 12 | Gradual BitTorrent removal | IN PROGRESS | `tracker` under `profiles: [legacy-bittorrent, full]`; `disable_legacy_bittorrent_tasks` flag added; full tracker/`bip_metainfo` removal remains deferred until final cutover |
| 13 | Security audit & hardening | DONE | `Cors::permissive()`, `Content-Disposition`, `formula_to_sql`, DNS-pinned dual-stack SSRF (`cd8bb233`), `apikey` redaction, non-root `uid=10001`, `cargo-deny 0.22.3` (0 NZB advisories; 1 legacy `serde_bencode`), `npm audit` (3 high dev/lint-only) |
| 14 | Performance & homelab benchmarks | DONE | Parser (`0.04s` 500-file/5,000-seg debug) + **100k-row PG 18 benchmark** (`119 MB`: FTS `0.714 ms`, `pg_trgm` `20.129 ms`, `tvsearch` `9.696 ms`, latest `39.301 ms`) |
| 15 | Docker Compose / TrueNAS / Caddy deployment | DONE | Non-root `uid=10001(arcadia)`, `db` 0 host ports, `tracker` stopped, 19/19 live E2E checks PASS, real `pg_dump`/restore byte-for-byte match PASS |
| 16 | Observability (optional OpenTelemetry) | DONE | `RedactingRootSpanBuilder` (0 API key leaks live) + 5 dedicated NZB OTEL counters (`backend/common/src/metrics.rs`) |
| 17 | Automated testing suite | DONE | **996/996** Linux/PG 18 tests PASS (`0` failures), `cargo-machete` 0 unused, frontend lint/type/vitest (367/367)/build PASS, Prowlarr `HTTP 200`, `/browser` Steps 1–9 PASS |
| 18 | GitHub Actions CI for `feature/usenet-nzb` | DONE (config) | `backend.yml` & `frontend.yml` updated; `api-schema/api.ts` regenerated via Java 17; remote execution `BLOCKED` until Actions enabled on fork |
| 19 | Commits & Pull Requests | DONE (Draft) | Draft PR #1 open on `JoaoForce/Arcadia` (`has_issues: false`); `/ponytail-task-to-pr` Rounds 1–3 resolved (18/18, 10/10, 5/5) |
| 20 | Upstream sync strategy | DONE | Documented in `UPSTREAM_SYNC.md` |
| 21 | Final validation & report | DONE | Wave 2 Linux/PG18 CI (996/996), 100k benchmark, 19/19 live E2E, Prowlarr HTTP 200, `pg_dump`/restore byte match, live `/browser`, and PR review Rounds 1–3 complete |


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

### MyAnimeList Top Specials, 1-Click Import & Official Collage Sync (2026-12-30)
Added `/api/nzb/anime/mal/{top,import,sync-collage}` and built-in `/api/external-sources/myanimelist` with 6h TTL cache (`mal_v2` / `jikan_v4` / `anilist_mal_bridge` fallback) + compile-time SQLx coverage lookup. Added `Top MyAnimeList` (`★ Top Especiais`) tab in `/anime`, 1-click MAL import in `/nzb/upload`, official collage sync `"Top Especiais — MyAnimeList"`, regenerated OpenAPI `api-schema`, and verified Clippy offline + Rust ITs + Vitest (18/18 files, 392/392 tests) + live preview QA.

### Unified AniDB + AniList + MyAnimeList Integration & Broken-Name Repair (2026-12-30)
Added additive migration `20261230213000_nzb_anidb_and_episodes.sql` (`nzb_releases.anidb_id` + `nzb_title_anime_metadata`), unified 3-provider `anime_hub_service.rs` (24h cached 2026 `Anime-Lists/anime-lists` AniDB dump + `anidb.net` gzip fallback + `Fribb/anime-lists` cross-ID graph + split AniList GraphQL queries + MAL + optional throttled live AniDB HTTP XML API), built-in `/api/external-sources/anidb`, `/api/nzb/anime/{resolve,metadata/{title_group_id},reconcile}`, Newznab `anidbid` search/attribute support, broken-name/Unicode/synopsis-alias sanitization, and per-entry franchise collision isolation. Updated `/nzb/upload`, `/anime`, `/title-group/:id`, `/nzb`, `/nzb/:id`, and `/staff-dashboard` while preserving 100% of the Charcoal + Mint design; regenerated OpenAPI `api-schema` and passed all Rust, Frontend, and live `/browser` checks (`0` console errors, `0` HTTP >= 400).

### Anime identification and review
Season-aware matching guards against mismatched formats, years and IDs. Staff with moderate_nzb can preview, confirm and reverse release changes through /api/nzb/anime/quality. Keep the original filename and linked edition. Treat distinct seasons as review candidates. Check stale previews and audit history before retrying.

Preview verification on 2026-12-30: moderator 5 reviewed release 1 (E04 to E05, undo, reapply) and 6 (S02 AniDB 17196, AniList 145064, MAL 51009). Release 71 remains incomplete without a verified AniDB match. The spelling suggestion Friren requires manual selection. Use Staff dashboard > Metadata quality for subsequent review.

### Catalog Completeness Matrix & Gaps Tab (2026-12-30)
Added additive migration `20261231013000_nzb_catalog_completeness.sql` (`total_episodes`, `aired_episodes`, `primary_season`, `season_episode_counts`, partial index `nzb_releases_completeness_idx`), compile-time SQLx queries without N+1, AniList `nextAiringEpisode` + optional TMDB TV season counts, `GET /api/nzb/title-groups/{id}/completeness`, and `GET /api/nzb/catalog-gaps`. Added Charcoal + Mint `TitleCompletenessCard.vue`, Overview/Episodes integration in `TitleGroupView.vue`, 1-click `/requests/new` prefill, and the `Lacunas` tab in `/anime`. Fixed standalone special accounting (`tg #25`) and non-season sibling filtering (`tg #21` vs `#26`) in `793347d9`. Verified: `fmt`, `sqlx prepare --check`, `clippy -D warnings`, `common --lib` (13/13), `completeness --lib` (6/6), `test_nzb` (6/6), `test_api_keys` (8/8), `external_sources` (5/5), 4/4 hygiene scripts, 8/8 frontend checks (397/397 Vitest tests), and live REST assertions on isolated preview `http://192.168.3.33:15173`. Interactive `/browser` visual QA paused at `/login` awaiting user sign-in.

### Gap review
Use local numbering for overlapping seasons unless absolute numbering is explicit. Recover partial ranges and inspect batch files before assuming full coverage. Retry missing provider data independently. Catalog gaps use offset and limit with title ID as the final sort key.

### Catalog load and provider resilience
A per-instance snapshot shares sorted catalog gaps for up to five seconds. Search, filtering and paging run against this snapshot. Matrix backfill uses at most eight concurrent titles, skips duplicates and falls back to local data after 2.5 seconds. A subsequent request can retry.

### 2026-12-31 — Discovery and calendar
GET /api/nzb/anime/cards returns approved, non-deleted category 5070 aggregates in blocks of 500 using offset. A day=YYYY-MM-DD query returns up to 501 indexed releases in America/Sao_Paulo. The UI displays 500 and warns on truncation. Separate opt-in AniList tab via airing=YYYY-MM-DD, up to 50 broadcasts, 15 minute cache, 2.6 second deadline. No local watchlist identifiers sent. Home uses the first block. Catalog fetches all blocks before client filtering, so recheck time and memory with 10k cards. Calendar and home are separate routes. Test with cargo test -p arcadia-api --test it test_nzb and npm --prefix frontend run test:unit -- --run. Next verify /, /calendar, /anime, /staff-dashboard?tab=animeQuality and all remaining panels with tucho in the internal browser. Shallow tests do not validate panel contents.

### 2026-12-31 — Editorial picks and quality
Migration 20261231020000 adds nzb_spotlights and nzb_quality_preferences. Manage up to five eligible titles under /staff-dashboard?tab=siteHighlights. Clearing restores automatic picks. Forum highlights are independent. Episode selection saves one explicit criterion per signed-in account. Recheck after reload and reset to latest. Run cargo test -p arcadia-api --test it test_nzb and npm --prefix frontend run test:unit -- --run. Next verify concurrent editorial changes and large catalog filtering.
2026-12-31 — Home ranks approved titles and recommends by watchlist tags or format. Episode selection matches all checked traits. Narrow staff tables use labeled rows.
2026-12-31 — Ordered quality fallbacks per episode, mobile wide art, background catalog paging and searchable staff tables with 20 rows per page.
2026-12-31 — GET /api/nzb/staff-page filters and sorts 20 records at a time for badges, categories and emojis. Anime cards accept home=true with per-account ranking. Shared public snapshot expires after 30 seconds. No watchlist in the shared cache.
