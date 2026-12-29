# AUDIT — Phase 01 Baseline & `/ponytail-audit`

## 1. Repository & Toolchain Baseline (Verified 2026-12-28)

- **Source:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`, identical at `aa581e686bca3e3d5a92419846b78a8334c9067b`, `v1.0.0`).
- **Workspace crates:** `backend/api`, `backend/common`, `backend/periodic-tasks`, `backend/storage`, `tracker/arcadia_tracker`, `shared` (Rust `1.100.1`, edition `2024`).
- **Submodule:** `elysia` (`https://github.com/Arcadia-Solutions/Elysia`, branch `main`).
- **Database:** 7 SQL migrations in `backend/storage/migrations/` (`20250312215600_initdb.sql` + 6 incrementais) + 683 `.sqlx/` offline query cache files. Extensions currently enabled: `unaccent` (`pg_trgm` not yet enabled).
- **Frontend:** Vue `^3.5.13`, TS `~6.0.3`, PrimeVue `^4.5.5`, Pinia `^3.0.1`, Vue Router `^4.5.0`, Vite `^6.2.1`, Vitest `^4.1.12`, `vue-i18n` `^11.0.0`. Translations: `en.json` (84,692 bytes), `fr.json` (3 bytes stub).
- **BitTorrent footprint scan (1,014 source files across `backend/`, `shared/`, `tracker/`, `frontend/src/`):**
  - `torrent` (case-insensitive): 313 files
  - `announce`: 62 files
  - `freeleech`: 47 files
  - `passkey`: 37 files
  - `hit_and_run` / `hit-and-run`: 32 files
  - `info_hash` / `infohash`: 32 files
  - `scrape`: 26 files
  - `seedtime` / `seed_time`: 23 files
  - `anilist|myanimelist|kitsu|tvdb|tmdb`: 14 files
  - `magnet`: 1 file (`tracker/arcadia_tracker/src/announce/models/announce.rs:143`)

## 2. BitTorrent Component Classification

| Component | Current Location(s) | Classification | Rationale / Dependencies |
| --- | --- | --- | --- |
| Users, Auth, JWT, 2FA/TOTP, Invites, Classes, RBAC | `backend/api/src/handlers/{auth,users,invitations,user_classes}`, `auth_repository.rs` | PRESERVAR | Core private community foundation |
| API Keys (SHA-256 hashed, scoped) | `api_keys` table, `api_key_scopes.rs`, `auth_middleware.rs` | ADAPTAR | Extend scope/query-param support for Newznab (`apikey`), add rotation/rate quotas & redaction |
| TitleGroups, EditionGroups, MasterGroups, Series, Artists, Collages, Tags | `backend/storage/src/models/{title_group,edition_group,series,artist,collage}.rs` | PRESERVAR | Content-agnostic catalog spine; ideal for anime/movies/TV/books/music |
| External DB Scrapers (TMDB, MusicBrainz, Comic Vine, ISBN, plugins) | `backend/api/src/handlers/external_db/`, `external_db_service.rs` | ADAPTAR | Reuse for TMDB/TVDB; evaluate AniList/MAL/Kitsu for anime |
| Forums, Wiki, DMs, Staff PMs, Notifications, Subscriptions, Badges, Bookmarks | `backend/api/src/handlers/{forum,wiki,conversations,staff_pms,notifications,subscriptions,user_badges,title_group_bookmarks}` | PRESERVAR | Community features; decouple `notifications_reseed_requests` later |
| Media enums (`Language`, `VideoCodec`, `AudioCodec`, `AudioChannels`, `VideoResolution`, `Source`, `Features`) | `backend/storage/src/models/torrent.rs`, `initdb.sql` | ADAPTAR | Move/share for NZB releases instead of duplicating enums |
| Torrents table & handlers | `torrents` table, `handlers/torrents/`, `torrent_repository.rs` | SUBSTITUIR | Build native `nzb_releases` stack first; phase out in Phase 12 |
| `bip_metainfo` / `.torrent` bencode parser | `backend/api/vendored/bip_metainfo`, `Cargo.toml` | REMOVER (Phase 12) | Pulls 7 ignored `RUSTSEC-*` advisories in `deny.toml`; replace with native NZB parser |
| `arcadia_tracker` service | `tracker/arcadia_tracker/`, `compose.yml` (`tracker`) | DESATIVAR -> REMOVER (Phase 12) | Only needed for BitTorrent announce/scrape |
| Infohash / Info dict | `torrents.info_hash`, `torrents.info_dict`, `shared/src/tracker/` | SUBSTITUIR | Replace with canonical SHA-256 + semantic hash in `nzb_releases` |
| Magnet links | `tracker/arcadia_tracker/src/announce/models/announce.rs:143` | REMOVER (Phase 12) | Single reference in tracker |
| Announce / Scrape / Announce errors | `tracker/`, `announce_errors` table, `handlers/torrents/` | DESATIVAR -> REMOVER (Phase 12) | Zero relevance to Usenet/NZB |
| Peers / Seeders / Leechers / Reseed requests | `peers` table, `handlers/peers_handler.rs`, `request_reseed.rs`, `notifications_reseed_requests` | DESATIVAR -> REMOVER (Phase 12) | No swarm/peer tracking in Usenet |
| Ratio / Seedtime / Average seeding time | `users.{uploaded,downloaded,seeding,leeching,seeding_size,average_seeding_time}`, `seeding_size.rs` | DESATIVAR -> ADAPTAR | Replace profile stats with NZB uploads, approvals, downloads, reputation |
| Freeleech / Upload-download factors / Snatch cost | `torrents.{upload_factor,download_factor}`, `users.freeleech_tokens`, `edit_torrent_up_down_factors.rs` | DESATIVAR -> ADAPTAR | Optional download quotas instead of ratio/freeleech |
| Hit and Run | `hit_and_runs` table, migration `20261222230000_hit_and_runs.sql`, `scheduler.rs` | DESATIVAR -> REMOVER (Phase 12) | No seeding obligation on Usenet |
| Passkeys | `users.passkey`, `reset_passkey.rs`, `shared/src/tracker/models/passkey_2_id.rs` | SUBSTITUIR | Replaced by scoped, revocable Newznab API keys |
| Bonus points & Shop | `bonus_points.rs`, `bonus_points_logs`, `handlers/shop/`, `gifts/` | ADAPTAR | Re-base earning on NZB uploads, approved releases, community contributions |
| Transfer stats / Artist peer stats | `periodic-tasks/src/periodic_tasks/seeding_size.rs`, `artist_peer_stats_update` | ADAPTAR | Aggregate NZB release count/downloads instead of peer/seed counts |
| Upload / Download / Archive export | `create_torrent.rs`, `download_dottorrent_file.rs`, `download_torrents_archive.rs` | SUBSTITUIR | Mirror pattern for NZB upload, batch import, download, ZIP export |
| Torrent Requests & Reports | `torrent_requests*`, `torrent_reports` | ADAPTAR | Generalize to NZB release requests/moderation reports (Phase 11/12) |
| Periodic Tasks Scheduler | `backend/periodic-tasks/src/periodic_tasks/scheduler.rs` | ADAPTAR | Keep `user_class_changes`, `inactive_user_ban`, `expired_warnings`, `user_badges_evaluation`, `expired_refresh_tokens_cleanup`, `public_ratings_fetch`; disable BitTorrent jobs in Phase 12 |
| Docker / CI / OpenAPI | `compose.yml`, `.github/workflows/*`, `api_doc.rs` | ADAPTAR | Keep PG/backend/frontend/telemetry/backup; add NZB CI for `feature/usenet-nzb`; disable upstream deploy jobs in fork |
| Tests | `backend/api/tests`, `tracker/arcadia_tracker/tests`, `frontend/src/**/__tests__` | ADAPTAR | Keep existing tests green as baseline; add NZB/Newznab/integration/anime/security tests |
| Elysia & Ergo IRC | `compose.yml` profiles `images`/`irc` | INVESTIGAR / PRESERVAR (optional) | Optional profiles; keep non-mandatory |
| `cambia-core` (EAC/XLD/whipper log checker) | `backend/storage/Cargo.toml`, `torrents.logs*` | INVESTIGAR | Only needed if music CD rip logs remain in scope for NZB releases |

## 3. `/ponytail-audit` (Preexisting Repo Findings)

**What this repo does:** Arcadia is a private community catalog and BitTorrent tracker built with Rust (Actix Web + SQLx + PostgreSQL) and Vue 3 (PrimeVue + TypeScript). Expected load assumed: private homelab/small-to-medium community (tens to hundreds of concurrent users, automated `*arr` polling).

### Must fix (preexisting — recorded for Phase 13 hardening)

1. **Permissive CORS on all API routes** (`backend/api/src/main.rs:189`)
   - **What this is:** Wraps the entire Actix `App` with `Cors::permissive()`.
   - **Problem:** Allows any origin, method, and header. If any cookie/browser-accessible auth or CORS-sensitive endpoint is added, any third-party site can call it.
   - **Fix:** Restrict allowed origins to configured `api.frontend_url` (or explicit CORS config list).
   - **If we skip it:** Broadens cross-origin attack surface unnecessarily.

2. **Unsanitized filename in `Content-Disposition` header** (`backend/api/src/handlers/torrents/download_dottorrent_file.rs:58-65`)
   - **What this is:** Builds the attachment filename directly from `torrent.title`.
   - **Problem:** No stripping of CR/LF, path separators, or fallback ASCII `filename="..."` parameter.
   - **Fix:** Sanitize filename (strip control chars, `/`, `\`, quotes) and reuse the helper for NZB downloads.
   - **If we skip it:** Clients on some OS/browsers get broken filenames or unsafe paths.

3. **Unauthenticated/expensive work before rate limiting** (`backend/api/src/middlewares/rate_limit.rs:248-252`)
   - **What this is:** Rate limit middleware runs inside the auth middleware so it can key on `user_id`.
   - **Problem:** As noted in the code comment, every request pays JWT/DB API-key validation before throttling. Under abusive API-key spam, DB queries execute for every request (failed auth is blocked by IP once exhausted, but valid-or-heavy bursts hit auth first).
   - **Fix:** For Newznab `/api/newznab` and high-frequency endpoints, enforce a lightweight IP pre-check or cache valid API key hashes briefly with invalidation on revoke.
   - **If we skip it:** A flood of invalid `apikey` requests triggers excessive SHA-256 + SQL lookups.

4. **Unsafe string replacement in `bonus_points_formula`** (`backend/periodic-tasks/src/config.rs:62-84`)
   - **What this is:** Converts operator-supplied `bonus_points_formula` into raw SQL via character allowlist + `.replace(...)`.
   - **Problem:** Allows arbitrary alphanumeric identifiers (e.g., SQL functions like `pg_sleep`) and performs naive substring replacement (`seedtime` inside another word).
   - **Fix:** Tokenize and allowlist only numbers, arithmetic operators, parentheses, and known variable names (or drop the BitTorrent formula during Phase 11/12).
   - **If we skip it:** A misconfigured or untrusted `config.yml` injects arbitrary SQL expressions into the periodic task.

### Should fix (preexisting)

5. **7 ignored `RUSTSEC-*` advisories from vendored `bip_metainfo`** (`deny.toml:10-17`)
   - **What this is:** Old crates (`chrono 0.2`, `time 0.1`, `rust-crypto`, `rustc-serialize`, `gcc`) pulled only by `bip_metainfo`.
   - **Fix:** Automatically eliminated when `bip_metainfo` is removed in Phase 12 after NZB replaces torrents.

6. **Single-process in-memory auth block map & token invalidations** (`backend/api/src/middlewares/rate_limit.rs:69`, `auth_middleware.rs`)
   - **What this is:** Brute-force lockouts live in a `Mutex<HashMap<IpAddr, Instant>>` inside the API process.
   - **Problem:** Acceptable for a single-instance homelab deployment; resets on restart and does not share across replicas.
   - **Fix:** Document as single-instance constraint (no Redis required per homelab goal).

7. **Missing `pg_trgm` extension for fuzzy/substring search** (`backend/storage/migrations/20250312215600_initdb.sql`)
   - **What this is:** Only `unaccent` is installed.
   - **Fix:** Enable `CREATE EXTENSION IF NOT EXISTS pg_trgm;` in the Phase 05 NZB migration for fast release-name trigram search without Elasticsearch/OpenSearch.

8. **Stub `fr.json` i18n file (3 bytes)** (`frontend/src/i18n/fr.json`)
   - **What this is:** Registered in `frontend/src/main.ts` with no translations.
   - **Fix:** Add complete `pt-BR.json` in Phase 10; keep `en.json` as fallback.

### Not checked
- `elysia` submodule internals (not initialized/audited yet).
- Note: Linux/PG18 CI, `documented_providers_tests` (59/59 PASS on Linux LF), `npm run gen:api`, and isolated Docker Compose E2E (15/15 PASS) were verified on TrueNAS (`192.168.3.33`) on 2026-12-28.

## 4. Review Wave 2 (`/ponytail-review` Findings Resolved)

- API keys blocked from `/api/nzb/integrations` (`PATH_PREFIXES_FORBIDDEN_FOR_EVERY_SCOPE`).
- `secret_env_key` restricted to `ARCADIA_NZB_INTEGRATION_` prefix (`is_valid_secret_env_key`).
- Non-moderator visibility enforced on `search_nzb`, `get_detail`, `download_nzb`, `push_release_to_integration`; `DownloadNzb` enforced on Newznab `t=get`.
- Multi-category Newznab filtering (`categories` / `cat=a,b`), concurrent `23505` -> `409`, `1..=100` batch cap, single-pass `parse_nzb_xml`, `user_has_permission` in `get_import_job`.
- `formula_to_sql` updated to allow `,` and pure scalar math functions after Linux PG18 `test_bonus_points_calculation` failed on `LN(...)`.
- `backend/api/tests/test_nzb.rs` switched from `sqlx::query*!` macros to runtime `sqlx::query`/`query_scalar` for `SQLX_OFFLINE=true` CI compatibility.
- `compose.yml` `backend` now sets `ARCADIA_API__HOST: ${ARCADIA_API__HOST:-0.0.0.0}` (fixed live Caddy HTTP 502).
