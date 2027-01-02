# Phase 06 — Newznab API & Native REST `/api/nzb`

- **Date:** 2026-12-28
- **Status:** DONE (`clippy -D warnings` exit 0, OpenAPI dump 37,017 bytes w/ 13 `/api/nzb` lines, `test_nzb` IT PASS on PG 16.15)

## Deliverables

- `backend/api/src/middlewares/redact_span.rs` — `RedactingRootSpanBuilder` omitting query strings containing `apikey` / `api_key` from tracing logs and OpenTelemetry spans.
- `backend/api/src/handlers/newznab/mod.rs` — mounted at `/api/newznab` outside JWT middleware scope (`t=caps|search|tvsearch|movie|music|book|get`), SHA-256 `api_keys` auth, `governor` rate limit, sanitized `Content-Disposition`, Newznab XML error codes (`100`, `102`, `200`, `201`, `202`, `300`, `500`).
- `backend/api/src/handlers/nzb/mod.rs` — REST endpoints for upload, batch import, import job status, search, detail, download, metadata update, moderation, soft delete, upload/download history, stats, integrations CRUD, health check, and SABnzbd/InfiniDysk push.
- Mapped `/api/nzb` to `APIKeyScope::Nzb` in `api_key_scopes.rs` and registered paths/schemas in `api_doc.rs`.
