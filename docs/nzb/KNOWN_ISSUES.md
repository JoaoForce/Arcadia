# KNOWN_ISSUES

## Environment Blockers (Not Code Bugs)

- Local Windows host lacks `rustc`/`cargo`/`rustup`, `sqlx-cli`, C/C++ linker (MSVC/MinGW/LLVM), `docker`/`docker compose`, and WSL distros.
- Local PostgreSQL 16 service requires password authentication (no test credentials configured).
- `JoaoForce/Arcadia` has `has_issues: false` and `admin: false` for `GaTuchoHD`.
- GitHub Actions API reports 0 workflows and HTTP 403 on `/actions/permissions` (unverified whether Actions are enabled on the fork).

## Preexisting Upstream Issues (Tracked Separately from NZB Changes)

See [AUDIT.md](AUDIT.md) section 3 (`/ponytail-audit`) for exact file/line evidence:
- `Cors::permissive()` in `backend/api/src/main.rs:189`.
- Unsanitized `Content-Disposition` filename in `download_dottorrent_file.rs:58-65`.
- Rate limiting executed after auth middleware (`rate_limit.rs:248-252`).
- Unsafe string replacement in `formula_to_sql` (`backend/periodic-tasks/src/config.rs:62-84`).
- 7 ignored `RUSTSEC-*` advisories caused by vendored `bip_metainfo` (`deny.toml`).
- Empty `frontend/src/i18n/fr.json` stub (3 bytes).
- `pg_trgm` extension not yet enabled.
