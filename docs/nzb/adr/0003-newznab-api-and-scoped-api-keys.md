# ADR-0003: Newznab API Endpoint and SHA-256 Scoped API Keys

- **Status:** Accepted (2026-12-28)
- **Context:** Prowlarr, Sonarr, Radarr, Lidarr, and NZBHydra2 expect a Newznab XML/RSS endpoint authenticated via `apikey` query parameter rather than Bearer JWT headers and JSON envelopes.
- **Problem:** Mounting Newznab inside Arcadia's `/api` scope would collide with `authenticate_user` (expects `Authorization: Bearer` or `api-key` header) and `side_effects_middleware` (JSON response envelope).
- **Alternatives:** (1) Modify `/api` middlewares with special-case bypasses; (2) Register `/api/newznab` as a dedicated scope (matching the existing `/api/oauth` pattern in `routes.rs:15-19`), reusing `api_keys.value_hash` (SHA-256) and `governor` rate limiting.
- **Decision:** Choose (2).
- **Justification:** Reuses the exact pattern Arcadia already uses for OAuth2 protocol endpoints and keeps REST API behavior untouched.
- **Consequences:** Requires strict log/tracing redaction for the `apikey` query parameter and IP pre-throttling to limit invalid-key DB lookups.
- **Risks:** Leaking query strings in reverse-proxy or access logs; document proxy redaction in `DEPLOYMENT.md` and `SECURITY.md`.
- **Rollback:** Unregister `/api/newznab` scope from `routes.rs`.
