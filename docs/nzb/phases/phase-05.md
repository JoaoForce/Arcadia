# Phase 05 — PostgreSQL & SQLx Storage

- **Date:** 2026-12-28
- **Status:** DONE (8 migrations on PG 16.15; `nzb_repository.rs` verified live via `test_nzb` IT and `clippy -D warnings`)

## Deliverables

- `backend/storage/migrations/20261228210000_nzb_native_schema.sql` — additive migration (`pg_trgm`, `api_key_scope_enum += 'nzb'`, 4 `nzb` permissions, 10 `nzb_*` tables, FTS GIN + `pg_trgm` GIN, `gen_random_uuid()` default).
- `backend/storage/src/models/nzb.rs` — strongly typed row/request/response structs (`utoipa` schemas included).
- `backend/storage/src/repositories/nzb_repository.rs` — compile-time checked `sqlx::query!` / `sqlx::query_as!` repository (binary & semantic dedup, FTS + `pg_trgm` search, download history + grab increment, moderation log, soft delete, import jobs, integrations, Newznab API key lookup).
