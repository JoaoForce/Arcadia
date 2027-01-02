# KNOWN_ISSUES

## Environment Blockers (Not Code Bugs)

- `docker` / `docker compose` and `java` are not installed on the local Windows machine; Linux CI, OpenAPI client regeneration (`npm run gen:api`), and live Docker Compose smoke tests were executed instead inside isolated containers on TrueNAS (`192.168.3.33`) and cleaned up afterward.
- `JoaoForce/Arcadia` has `has_issues: false` and `admin: false` for `GaTuchoHD`.
- GitHub Actions API reports 0 workflows and HTTP 403 on `/actions/permissions` (unverified whether Actions are enabled on the fork).
- `cargo-deny 0.18.2` cannot parse `CVSS:4.0` in newer advisory database entries (`RUSTSEC-2026-0485.md`); needs a newer `cargo-deny` release in CI.
- `compose.yml` references `additional_contexts: elysia: ./elysia/frontend`; on a fresh clone without submodules initialized, run `git submodule update --init` or `mkdir -p elysia/frontend` before `docker compose build frontend`.
- Host PostgreSQL 16 service on port `5432` requires password; local tests used isolated disposable PG 16.15 cluster at `scratch/pg_arcadia_test` on `127.0.0.1:5439`.
- Windows `cmd.exe` does not strip single quotes in `frontend/package.json` `lint:stylelint` (`stylelint '**/*.{css,vue}'`); running `npx.cmd stylelint "**/*.{css,vue}"` passes with exit 0 (and `npm run lint:stylelint` passes natively on Linux).

## Preexisting Upstream Issues

- **Windows CRLF test failure (8 tests):** `backend/api/src/services/ip_check/documented_providers_tests.rs` splits `docs/src/ip-check-providers.md` literally on ````"```yaml\n"````, causing 8 failures on Windows CRLF checkouts (**59/59 PASS** with LF line endings on Linux).
- **7 ignored `RUSTSEC-*` advisories (`deny.toml`):** pulled by legacy vendored `bip_metainfo` (eliminated once Phase 12 removes `bip_metainfo`).
- **Empty `frontend/src/i18n/fr.json` stub (3 bytes):** preexisting stub kept untouched (`pt-BR.json` added with full NZB/Anime translations).
- **Chunk size warning on `vite build`:** preexisting `index-*.js` (~1,204 kB minified / ~314 kB gzip).
- **Single-process in-memory circuit breakers & rate-limit auth block map:** suitable for single-instance homelab deployment; resets on API restart.
- **`backend/api/Cargo.toml` build-dependency unused warnings:** `serde_ignored`, `serde_path_to_error`, `yaml_serde` flagged by Rust `1.100` during Docker build (`cargo::unused_dependencies`).
- **`cargo-deny 0.22.3` legacy advisory (`RUSTSEC-2026-0715`):** `serde_bencode 0.2.4` (legacy BitTorrent crate used by `arcadia_tracker` and dev `arcadia-api`) has a stack overflow vulnerability on deeply nested bencode (fixed in `>=0.2.5`). **0 advisories** in any NZB/Usenet code.
- **`npm audit` dev/lint warning:** `3 high severity vulnerabilities` in `postcss-html -> htmlparser2 -> domutils <= 4.0.2` (no fix available; dev/lint-only transitive dependency).
- **TrueNAS `AllowTcpForwarding no`:** SSH local port forwarding (`ssh -L`) is rejected by TrueNAS `sshd` (`administratively prohibited`); the isolated preview stack was bound directly to private LAN `192.168.3.33:15173:80`.
- **Plain HTTP LAN `navigator.clipboard` & `custom_unauth.js`:** `navigator.locks` is now guarded (`890c554e`). Upstream `ApiKeysDialog.vue` and other copy buttons still use `navigator.clipboard` (requires HTTPS/`localhost` in browsers). Upstream `App.vue` loads optional `/custom_unauth.js`, which hits the Caddy SPA fallback when absent (harmless `Unexpected token '<'` console message on `/login`).
- **Dual-stack Docker `resolve_to_addrs` fix (`cd8bb233`):** fixed locally & verified via `clippy` + unit tests (`5/5`); the already-built `arcadia-nzb-verify` backend image (`ebd736bd`) exercised IPv4 `MOCK_IP` directly during the 19/19 live E2E run (rebuilding the release image takes ~15 min with LTO).
- **API Keys dialog table width at `1096x800`:** minor column-header overlap in `ApiKeysDialog.vue` when `api_key_limits` is displayed inside the dialog at compact desktop width.
- **Note on `compose.yml` `backend` host binding:** fixed in this wave (`ARCADIA_API__HOST: ${ARCADIA_API__HOST:-0.0.0.0}`); upstream `config.ci.yml` leaves `api.host` at default `127.0.0.1`, which caused Caddy reverse proxy HTTP `502` inside Docker Compose before this fix.
