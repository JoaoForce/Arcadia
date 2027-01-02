# Phase 03 — Native Usenet/NZB Domain Architecture

- **Date:** 2026-12-28
- **Status:** DONE (`arcadia-common::nzb` implemented and verified; PostgreSQL schema applied on PG 16.15 disposable cluster)

## Deliverables

- `backend/common/src/nzb/mod.rs` — `NzbError` and module exports.
- `backend/common/src/nzb/model.rs` — `ParsedNzb`, `NzbFile`, `NzbSegment`, `NzbLimits`, `NzbDigest` (`binary_sha256` + `semantic_sha256`), `sanitize_download_filename`.
- `backend/common/src/nzb/release_name.rs` — Anime & general media release name parser preserving `original` and flagging `ambiguous`.
- `backend/common/src/nzb/newznab_xml.rs` — Newznab categories (including `5070` TV/Anime), error codes, escaped `<caps>` and RSS 2.0 XML builder.
- `backend/storage/migrations/20261228210000_nzb_native_schema.sql` — Additive PostgreSQL migration (`pg_trgm`, `api_key_scope_enum += 'nzb'`, 4 `nzb` permissions, 10 `nzb_*` tables, FTS GIN + `pg_trgm` GIN). Verified on disposable PostgreSQL 16.15 (`103` base tables total).
