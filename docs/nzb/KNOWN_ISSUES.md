# KNOWN_ISSUES

## Environment Blockers (Not Code Bugs)

- `docker` / `docker compose` not installed locally (`compose.yml` build/smoke test `BLOCKED`).
- `java` not installed locally (`npm run gen:api` / `openapi-generator-cli` `BLOCKED`).
- `JoaoForce/Arcadia` has `has_issues: false` and `admin: false` for `GaTuchoHD`.
- GitHub Actions API reports 0 workflows and HTTP 403 on `/actions/permissions` (unverified whether Actions are enabled on the fork).
- Host PostgreSQL 16 service on port `5432` requires password; tests used isolated disposable PG 16.15 cluster at `scratch/pg_arcadia_test` on `127.0.0.1:5439`.
- Windows `cmd.exe` does not strip single quotes in `frontend/package.json` `lint:stylelint` (`stylelint '**/*.{css,vue}'`); running `npx.cmd stylelint "**/*.{css,vue}"` passes with exit 0.

## Preexisting Upstream Issues

- **Windows CRLF test failure (8 tests):** `backend/api/src/services/ip_check/documented_providers_tests.rs` splits `docs/src/ip-check-providers.md` literally on ````"```yaml\n"````, causing 8 failures on Windows CRLF checkouts (not touched by NZB work; passes with LF line endings on Linux/CI).
- **7 ignored `RUSTSEC-*` advisories (`deny.toml`):** pulled by legacy vendored `bip_metainfo` (eliminated once Phase 12 removes `bip_metainfo`).
- **Empty `frontend/src/i18n/fr.json` stub (3 bytes):** preexisting stub kept untouched (`pt-BR.json` added with full NZB/Anime translations).
- **Chunk size warning on `vite build`:** preexisting `index-*.js` (~1,203 kB minified / ~313 kB gzip).
- **Single-process in-memory circuit breakers & rate-limit auth block map:** suitable for single-instance homelab deployment; resets on API restart.
