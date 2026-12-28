# TESTING — Strategy & Evidence Log

Status values: `PASS` | `FAIL` | `BLOCKED` | `NOT RUN` | `SKIPPED`

## Baseline Environment (2026-12-28, commit `aa581e68`)

| Check | Command | Status | Evidence / Reason |
| --- | --- | --- | --- |
| Git clone & branch push | `git push -u origin feature/usenet-nzb` | PASS | Exit 0; remote branch created |
| Frontend `npm ci` | `npm.cmd ci --no-audit --no-fund` | PASS | Exit 0; 549 packages added |
| Frontend `type-check` | `npm.cmd run type-check` | PASS | Exit 0 (`vue-tsc --build`) |
| Frontend `check-format` | `npm.cmd run check-format` | PASS | Exit 0 (`All matched files use Prettier code style!`) |
| Frontend `test:unit` | `npm.cmd run test:unit -- --run` (with `config.yml` copied from `config.ci.yml`) | PASS | Exit 0; 13/13 files, 366/366 tests passed (15.28s) |
| Frontend `build-only` | `npm.cmd run build-only` (with `config.yml` copied from `config.ci.yml`) | PASS | Exit 0; built in 31.43s (non-blocking chunk warning: `index-*.js` 1,198.42 kB / gzip 311.64 kB) |
| Backend `cargo fmt --check` | `cargo fmt --all -- --check` | PASS | Exit 0 (Rust `1.100.1-x86_64-pc-windows-gnu` + WinLibs `gcc 16.2.0` installed user-space) |
| Backend `clippy arcadia-common` | `cargo clippy -p arcadia-common --all-targets -- -D warnings` | PASS | Exit 0 (zero warnings) |
| Backend `test arcadia-common` | `cargo test -p arcadia-common` (`SQLX_OFFLINE=true`) | PASS | Exit 0; 12/12 unit tests passed (9 new NZB/Newznab/release parser tests + 3 original) |
| SQLx schema migration test (PG 16.15) | `psql -f` all 8 migrations on disposable `127.0.0.1:5439` | PASS | Exit 0; 103 base tables, `pg_trgm`/`unaccent`/`plpgsql`, `api_key_scope_enum` includes `'nzb'` |
| Backend `cargo test --workspace` | `cargo test --workspace` | NOT RUN | Planned Wave 2 after storage/API/Newznab wiring |
| SQLx prepare check | `cargo sqlx prepare --workspace --check` | NOT RUN | Planned Wave 2 against disposable PG 16.15 |
| Docker config/build | `docker compose config && docker compose build` | BLOCKED | `docker` / `docker compose` not installed locally |
| GitHub Actions CI | `gh workflow list -R JoaoForce/Arcadia` | BLOCKED | `total_count: 0`; `/actions/permissions` returned HTTP 403 |

## Note for Windows Agents

PowerShell ExecutionPolicy blocks `npm.ps1`. Use `npm.cmd` and `npx.cmd`.
