# TROUBLESHOOTING

## Windows PowerShell: `npm.ps1` cannot be loaded

- **Cause:** PowerShell ExecutionPolicy blocks `.ps1` shims.
- **Fix:** Use `npm.cmd` and `npx.cmd` instead of `npm` / `npx`.

## Missing Rust Toolchain / Linker Locally

- **Symptom:** `rustc`, `cargo`, `vswhere.exe`, `gcc`, `clang`, `lld` are not present.
- **Impact:** Cannot run `cargo check`, `cargo clippy`, `cargo test`, or `sqlx prepare` locally on this machine without installing a toolchain + linker or using a Linux/WSL/CI runner.

## PostgreSQL Local Connection Fails

- **Symptom:** `psql -U postgres -w` returns `fe_sendauth: no password supplied`.
- **Impact:** Local integration tests and `sqlx prepare` need valid credentials or a disposable test DB container. Note `compose.yml` uses `postgres:18`.

## GitHub Actions Not Visible on Fork

- **Symptom:** `gh workflow list -R JoaoForce/Arcadia` returns empty; `/actions/permissions` returns HTTP 403.
- **Cause:** Forks typically require enabling Actions in GitHub UI, and `GaTuchoHD` has `push` but not `admin` permission.
