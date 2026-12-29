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
| Backend `cargo-deny` (Linux) | `cargo-deny 0.18.2 check advisories bans sources` | BLOCKED (tool version) | `0.18.2` failed to parse newer `RUSTSEC-2026-0485.md` (`unsupported CVSS version: 4.0`) |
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
| Live UI screenshots (`Sulmar`) | Browser capture against running stack | NOT RUN | Backend API/Caddy verified via HTTP; visual browser screenshots still pending |
