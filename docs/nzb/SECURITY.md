# SECURITY — Threat Model & Controls

## Existing Controls (Verified)

- Passwords hashed with Argon2id (`backend/api/src/services/auth_service.rs`).
- Dummy Argon2 verification on unknown usernames to prevent timing enumeration (`auth_repository.rs`).
- API keys hashed with SHA-256; only `last_four` stored (`api_keys` table).
- TOTP 2FA with single-use recovery codes (`totp-rs`).
- Percent-decoded route matching (`routed_path`) to prevent `%2D` bypass in `api_key_scopes.rs`.
- Per-user / per-IPv6 `/64` rate limiting via `governor`.

## Preexisting Issues Identified in Phase 01 (See `AUDIT.md`)

1. `Cors::permissive()` in `backend/api/src/main.rs:189`.
2. Unsanitized `Content-Disposition` filename in `download_dottorrent_file.rs:58-65`.
3. Rate limiting runs after authentication middleware (`rate_limit.rs:248-252`).
4. Unsafe substring replacement & open identifiers in `formula_to_sql` (`backend/periodic-tasks/src/config.rs:62-84`).
5. 7 ignored `RUSTSEC-*` advisories from vendored `bip_metainfo` (`deny.toml`).

## Mandatory NZB Security Controls (Phases 04, 06, 07, 13)

- **NZB Parser:** Disable external DTD/entities and custom entity expansion (block XXE & Billion Laughs); accept standard NZB `<!DOCTYPE nzb ...>` declaration safely without external resolution; cap uncompressed size (`.nzb.gz` gzip bomb protection), XML nesting depth, file count, segment count, and string lengths; use `checked_add` for byte totals; sanitize derived filenames against path traversal.
- **Newznab API:** Never log `apikey`, `api-key`, or `Authorization` headers/query strings (configure `tracing-actix-web` redaction).
- **Integrations:** Outbound SSRF protection on all admin-configured URLs (block loopback/RFC1918/link-local/CGNAT/metadata IPs, verify after DNS resolution and on every redirect hop).
- **No secrets in Git:** Never commit tokens, passwords, or real API keys.
