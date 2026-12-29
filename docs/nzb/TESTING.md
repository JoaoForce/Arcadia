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
| Backend `arcadia-api --lib` | `cargo test -p arcadia-api --lib` | FAIL (preexisting Windows CRLF) | 49/57 passed; 8 failed ONLY in untouched `services::ip_check::documented_providers_tests` (splits on ````"```yaml\n"```` while git checkout on Windows has `\r\n`). `every_documented_endpoint_belongs_to_a_scope` PASS. |
| Backend NZB End-to-End IT (PG 16.15) | `cargo test -p arcadia-api --test it test_nzb_end_to_end_and_newznab_contract` | PASS | 1/1 passed (`3.69s`) — upload, binary/semantic dedup, FTS/`pg_trgm`, download, Newznab `caps`/`tvsearch`/`get`/errors `100`/`202`/`300`, moderation, soft delete, SSRF & excluded-kind rejection |
| Backend `test_api_keys` IT (PG 16.15) | `cargo test -p arcadia-api --test it test_api_keys` | PASS | 8/8 passed (`10.64s`) — zero regression |
| Backend OpenAPI dump | `cargo run -p arcadia-api -- openapi` | PASS | Exit 0; `37,017` bytes JSON; 13 lines referencing `/api/nzb` |
| SQL migrations (PG 16.15) | `psql -f` all 8 migrations on `127.0.0.1:5439` | PASS | 103 base tables, `pg_trgm`/`unaccent`/`plpgsql`, `api_key_scope_enum += 'nzb'` |
| Member `Cargo.toml` inheritance | PowerShell check mirroring `check_versions_non_root_toml.sh` | PASS | 0 hardcoded versions in workspace member crates |
| Compile-time SQLx macro rule | PowerShell check mirroring `check_sqlx_compile_time_only.sh` | PASS | 0 unchecked `sqlx::query()` calls in new NZB files |
| Frontend `oxlint` | `npx.cmd oxlint . -D correctness ...` | PASS | Exit 0; 0 warnings, 0 errors across 338 files |
| Frontend `eslint` | `npx.cmd eslint .` | PASS | Exit 0; 0 warnings, 0 errors |
| Frontend `stylelint` | `npx.cmd stylelint "**/*.{css,vue}"` | PASS | Exit 0 (`npm.cmd run lint` single-quote glob fails in Windows `cmd.exe`, works on bash/CI) |
| Frontend `knip` | `npm.cmd run lint:knip` | PASS | Exit 0 |
| Frontend `prettier` | `npm.cmd run check-format` | PASS | Exit 0 (`All matched files use Prettier code style!`) |
| Frontend `type-check` | `npm.cmd run type-check` | PASS | Exit 0 (`vue-tsc --build`) |
| Frontend `vitest` | `npm.cmd run test:unit -- --run` | PASS | 14/14 files, 367/367 tests passed (`32.32s`) |
| Frontend `build-only` | `npm.cmd run build-only` | PASS | Exit 0 (`23.59s`; preexisting chunk-size warning on `index-*.js`) |
| Frontend `npm run gen:api` | `openapi-generator-cli` | BLOCKED | `java` is not installed locally |
| `cargo sqlx prepare --workspace` | `cargo sqlx prepare --workspace` (PG 16.15, `sqlx-cli 0.9.0`) | PASS | Exit 0 (`2m16s`); `.sqlx/` cache updated in workspace root |
| Offline workspace check | `SQLX_OFFLINE=true cargo check --workspace` | PASS | Exit 0 (`1.02s`) — compiles without live DB |
| Docker config/build | `docker compose config && docker compose build` | BLOCKED | `docker` / `docker compose` not installed locally |
| GitHub Actions CI | `gh workflow list -R JoaoForce/Arcadia` | BLOCKED | `total_count: 0`; `/actions/permissions` returned HTTP 403 |
| Live UI screenshots (`Sulmar`) | Browser capture against running stack | NOT RUN | Requires live backend + frontend runtime session |
