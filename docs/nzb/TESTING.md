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
| Backend `cargo fmt --check` | `cargo fmt --all -- --check` | BLOCKED | `rustc`/`cargo`/`rustup` not installed locally |
| Backend `cargo clippy` | `cargo clippy --all-targets -- -D warnings` | BLOCKED | No Rust toolchain or C linker locally |
| Backend `cargo test` | `cargo test --workspace` | BLOCKED | No Rust toolchain, linker, or passwordless PostgreSQL |
| SQLx prepare check | `cargo sqlx prepare --workspace --check` | BLOCKED | No `sqlx-cli` or accessible PostgreSQL test DB |
| Docker config/build | `docker compose config && docker compose build` | BLOCKED | `docker` / `docker compose` not installed locally |
| GitHub Actions CI | `gh workflow list -R JoaoForce/Arcadia` | BLOCKED | `total_count: 0`; `/actions/permissions` returned HTTP 403 |

## Note for Windows Agents

PowerShell ExecutionPolicy blocks `npm.ps1`. Use `npm.cmd` and `npx.cmd`.
