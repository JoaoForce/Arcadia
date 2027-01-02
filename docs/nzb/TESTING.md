# TESTING — Strategy & Evidence Log

Status values: `PASS` | `FAIL` | `BLOCKED` | `NOT RUN` | `SKIPPED`

## Verification Matrix (2026-12-28, branch `feature/usenet-nzb`)

| Check | Command | Status | Evidence |
| --- | --- | --- | --- |
| Git clone & branch push | `git push -u origin feature/usenet-nzb` | PASS | Exit 0; remote branch active (`9bf19701`, `b4411d48`, + final commits) |
| Backend `cargo fmt` | `cargo fmt --all -- --check` | PASS | Exit 0 |
| Backend `cargo clippy` | `cargo clippy --workspace --all-targets -- -D warnings` | PASS | Exit 0 (zero warnings across all 6 crates incl. `test_nzb.rs`) |
| Backend `arcadia-common --lib` | `cargo test -p arcadia-common --lib` | PASS | 13/13 passed (`0.13s`), incl. 500-file/5,000-segment parser test (`0.05s`) |
| Backend `arcadia-storage --lib` | `cargo test -p arcadia-storage --lib` | PASS | 39/39 passed (`0.01s`) |
| Backend `arcadia-periodic-tasks --lib` | `cargo test -p arcadia-periodic-tasks --lib` | PASS | 1/1 passed (`0.00s`) — strict `formula_to_sql` tokenizer |
| Backend `arcadia-shared --lib` | `cargo test -p arcadia-shared --lib` | PASS | 9/9 passed (`0.01s`) |
| Backend `arcadia_tracker --lib` | `cargo test -p arcadia_tracker --lib` | PASS | 1/1 passed (`0.03s`) |
| Backend `arcadia-api --lib` | `cargo test -p arcadia-api --lib` | FAIL (preexisting Windows CRLF) | 49/57 passed on Windows; **59/59 PASS on Linux LF (`0.08s`)** incl. `documented_providers_tests` |
| Backend NZB End-to-End IT (PG 16.15) | `cargo test -p arcadia-api --test it test_nzb_end_to_end_and_newznab_contract` | PASS | 1/1 passed (`1.81s` local PG16; **`1.23s` Linux PG18**) — upload, binary/semantic dedup, FTS/`pg_trgm`, download, Newznab `caps`/`tvsearch`/`cat=5040,5070`/`get`/errors `100`/`102`/`202`/`300`, non-mod visibility, API key `403` on integrations, SSRF & env-prefix `400`, 0 false `unauthorized_accesses`, empty batch `400`, moderation, soft delete |
| Backend `test_api_keys` IT (PG 16.15) | `cargo test -p arcadia-api --test it test_api_keys` | PASS | 8/8 passed (`8.87s`) — zero regression |
| Backend full IT suite (Linux PG 18) | `cargo test --workspace` (isolated `postgres:18` tmpfs on TrueNAS) | PASS (after fix) | Run 1: `801/802` (`test_bonus_points_calculation` caught `formula_to_sql` rejecting `LN`). Run 2 after math allowlist fix: `test_bonus_points` **7/7 PASS (`1.36s`)**, `test_nzb` **1/1 PASS (`1.23s`)**, `arcadia-shared` **9/9 PASS**, `arcadia_tracker` **1/1 PASS** |
| Backend hygiene scripts (Linux) | `check_versions_non_root_toml.sh`, `check_sqlx_compile_time_only.sh`, `check_fixmes.sh`, `check_migrations.sh aa581e68` | PASS | All 4 exited 0 on Linux |
| Backend `cargo-machete` (Linux) | `cargo-machete 0.8.0` | PASS | Exit 0 — zero unused dependencies |
| Backend `cargo-deny` (Linux) | `cargo-deny 0.22.3 check advisories bans licenses sources` | PASS (with 1 legacy advisory) | `bans ok`, `sources ok`; **0 advisories in NZB/Usenet code**; 1 real advisory in legacy BitTorrent `serde_bencode 0.2.4` (`RUSTSEC-2026-0715`, fixed in `>=0.2.5`, used by `arcadia_tracker`/dev `arcadia-api`) |
| Backend full workspace suite (Wave 2, Linux PG 18) | `cargo test --workspace -- --test-threads=4` (`postgres:18` tmpfs, `arcadiadb`) | PASS | **996/996 passed, 0 failed** (`arcadia-api --lib` 59/59, `arcadia-api --test it` 802/802 in `156.18s`, `arcadia-common` 13/13, `periodic-tasks` 52+10+2+1, `shared` 39/39, `arcadia_tracker` 9+1) |
| Frontend `npm audit` | `npm audit --audit-level=moderate` (`node:22-bookworm`) | WARN (dev/lint only) | `3 high severity vulnerabilities`: `postcss-html -> htmlparser2 -> domutils <= 4.0.2` (no fix available; dev/lint-only transitive dep) |
| Dual-stack SSRF fix (`cd8bb233`) | `cargo fmt --check && cargo clippy -p arcadia-api --all-targets -- -D warnings && cargo test -p arcadia-api --lib services::nzb_integrations` | PASS | Exit 0; `5/5` passed (`0.00s`); image `arcadia-nzb-verify` ran `ebd736bd` via `MOCK_IP` |
| 100k-row PG 18 benchmark | `generate_series(1, 100000)` + `EXPLAIN (ANALYZE, BUFFERS)` | PASS | `119 MB`: FTS+cat `5070` **`0.714 ms`**, `pg_trgm` **`20.129 ms`**, `tvsearch` **`9.696 ms`**, paginated latest **`39.301 ms`** (`Parallel Seq Scan`) |
| Live Docker Compose Wave 2 + Mocks | `-p arcadia-nzb-verify` (`uid=10001(arcadia)`, `db` 0 host ports, `tracker` stopped) | PASS | **19/19 E2E checks PASS** (`Sulmar`): SPA 200, register/login, mock `webhook`/`infinidysk`/`nzbget` healthy, SSRF `169.254.169.254` & bad env `400`, ep5 + PT-BR NFO + TMDB URL normalized, dup `409`, season pack `is_batch=true`, `NzbUploadReward` 2 rows, webhooks `['nzb.uploaded','nzb.uploaded']`, push `infinidysk addfile=1` & `nzbget append=1`, Newznab `caps`/`tvsearch` ep5+pack+`Portuguese (Brazil)`/quota `code="500"`/`t=details`/`t=getnfo`/`t=get`, API key `403` on integrations, rotation `code="100"`/OK, watchlist `matched_releases=2`, **0 API key leaks** |
| Real Prowlarr Newznab compatibility | Ephemeral `lscr.io/linuxserver/prowlarr:latest` -> `POST /api/v1/indexer/test` (`http://frontend/api/newznab`, `appProfileId=1`, `redirect=true`) | PASS | `{}`, **`HTTP_CODE=200`** (`PROWLARR_NEWZNAB_TEST=PASS`); container removed immediately after |
| Real `pg_dump` / restore check | `pg_dump --no-owner --no-privileges` -> `arcadia_restore_test` | PASS | Exact row count, `binary_sha256`, `md5(nfo_content)`, and `md5(encode(nzb_payload_gz,'hex'))` matched byte-for-byte |
| Backend OpenAPI dump | `cargo run -p arcadia-api -- openapi` | PASS | Exit 0; `930K` JSON exported on Linux |
| SQL migrations (PG 16.15 & PG 18) | `sqlx migrate run` on `arcadia` + `template1` | PASS | Applied cleanly on PG 16.15 and PG 18 (`sqlx prepare --workspace --check` PASS on both) |
| Frontend `oxlint` | `npm run lint:oxlint` | PASS | Exit 0; 0 warnings, 0 errors across 343 files |
| Frontend `eslint` | `npm.cmd run lint:eslint` | PASS | Exit 0; 0 warnings, 0 errors (`configuration.ts` restored) |
| Frontend `stylelint` | `npm run lint:stylelint` (Linux) / `npx.cmd stylelint "**/*.{css,vue}"` (Win) | PASS | Exit 0 natively on Linux (`node:22-bookworm`) and Windows |
| Frontend `knip` | `npm run lint:knip` | PASS | Exit 0 |
| Frontend `prettier` | `npm run check-format` | PASS | Exit 0 (`All matched files use Prettier code style!`) |
| Frontend `type-check` | `npm run type-check` | PASS | Exit 0 (`vue-tsc --build`) with regenerated `api-schema/api.ts` |
| Frontend `vitest` | `npm run test:unit -- --run` | PASS | 14/14 files, 367/367 tests passed (`22.98s` local; PASS on Linux) |
| Frontend `build-only` | `npm run build-only` | PASS | Exit 0 (`14.66s` local; `15.98s` Linux; preexisting chunk-size warning) |
| Frontend `npm run gen:api` | `OPENAPI_SPEC=/work/openapi.json npm run gen:api` (`node:22-bookworm` + OpenJDK 17) | PASS | Regenerated `frontend/src/services/api-schema/api.ts` (`+575/-2`) with `APIKeyScope.Nzb`, 4 NZB permissions, `/api/nzb/*` client methods |
| `cargo sqlx prepare --workspace --check` | PG 16.15 & PG 18 | PASS | Exit 0 |
| Offline workspace check & clippy | `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` | PASS | Exit 0 on Linux after converting `test_nzb.rs` to runtime `sqlx::query` |
| Docker Compose config & bake | `docker compose config -q && docker buildx bake -f compose.yml --print backend tracker` | PASS | Exit 0 (`COMPOSE_CONFIG_OK`, `BAKE_PRINT_OK`) |
| Docker Compose live E2E smoke test | `docker compose -p arcadia-nzb-verify -f compose.yml -f compose.verify.yml up -d --build --wait` + `verify_live.py` | PASS | **15/15 PASS** through Caddy (`127.0.0.1:15173`): SPA 200, Newznab `caps` 200, register/login `Sulmar`, API key, upload 201, dup 409, search `total=1`, download 200, Newznab multi-cat `tvsearch` + `get`, `api-key` on `/api/nzb/integrations` 403, SSRF `169.254.169.254` 400, bad env prefix 400, **0 API key leaks in backend logs**. `db` has 0 host ports; `tracker` not started by default. Cleanup verified (`ARCADIA_CONTAINERS=0`, `TEMP_DIR_EXISTS=NO`, `PROD_RUNNING_CONTAINERS=126`, `PROD_UNHEALTHY=`). |
| GitHub Actions CI | `gh workflow list -R JoaoForce/Arcadia` | BLOCKED | `total_count: 0`; `/actions/permissions` returned HTTP 403 |
| Live UI `/browser` test (`192.168.3.33:15173`) | `browser` subagent (`SulmarBrowser`, `Model: "flash"`) | PASS (after `890c554e`) | Steps 1–9 passed (login, register, Dark/Light & EN/PT-BR persisted across reload, `/nzb` stats + 6 presets + 2 Frieren rows, `/nzb/1` NFO `Portuguese (Brazil)`, `/anime` 3 tabs + Watchlist `+1` to `1/28`, `/nzb/upload`, `/nzb/history`, `/user-settings` API keys create + Rotate). Caught & fixed `navigator.locks` HTTP LAN crash (`890c554e`) and unguarded `loadPushTargets()` `403` toast. Host-verified origin `http://192.168.3.33:15173`, `latest_screenshot: final_step_73.png`. |
| PR #1 Review Round 1 (`30c263f6`, `6539425457`) | `cargo fmt`, offline `clippy`, `arcadia-common`, `services::nzb_integrations`, `test_nzb`, `test_api_keys`, Windows frontend 8/8 | PASS | 18/18 threads replied & resolved; `pre-push` hook passed |
| PR #1 Review Round 2 (`c93f2d5f`, `6539564884`) | `cargo sqlx prepare --workspace`, `cargo fmt --check`, offline `clippy`, `services::nzb_integrations` (5/5), `test_nzb` (1/1, `4.03s`), `test_api_keys` (8/8, `16.82s`), `vue-tsc`/`prettier`/`nzbService.test.ts` | PASS | 10/10 threads replied & resolved + follow-up note (`issuecomment-8173108246`); `pre-push` hook passed |
| PR #1 Review Round 3 (`75284e3e`, `6539656750`) | `cargo sqlx prepare --workspace`, `cargo fmt`, offline `clippy`, `services::nzb_integrations` (7/7), `test_nzb` (1/1, `4.49s`), `prettier`, `vue-tsc --build`, `nzbService.test.ts` (1/1) | PASS | 5/5 threads replied & resolved; `pre-push` hook (`sqlx prepare` + `clippy`) passed |
| Read-only NAS preview & prod check | SSH read-only `docker ps`/`inspect`/`curl http://192.168.3.33:15173/` | PASS | Only 3 preview containers (`arcadia-nzb-verify-{db,backend,frontend}-1`), `HTTP 200`, `backend` healthy `user=arcadia`, `db` healthy 0 host ports, `129` running total, `UNHEALTHY=none` |
