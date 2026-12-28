# API — Native REST Endpoints (Planned)

Existing `/api/*` routes are documented via `utoipa` at `/api/swagger-ui/` (`/api/openapi.json`) and protected by JWT Bearer or scoped `api-key` headers mapped in `backend/api/src/middlewares/api_key_scopes.rs`.

## Planned `/api/nzb` Endpoints (Phase 05/06)

All endpoints below must be added to `SCOPE_OF_PATH_PREFIX` in `api_key_scopes.rs` and reflected in OpenAPI (`frontend/src/services/api-schema/`):

- `POST /api/nzb` — Upload single `.nzb` / `.nzb.gz` (multipart), validate, parse, deduplicate, attach to `edition_group_id`.
- `POST /api/nzb/import` — Batch import job submission (returns `job_id`).
- `GET /api/nzb/import/{job_id}` — Poll batch import progress and per-item errors.
- `GET /api/nzb` — Paginated search (FTS + `pg_trgm`, category, newsgroup, attributes, external IDs, anime filters).
- `GET /api/nzb/{id}` — Release details, file list, newsgroups, attributes, moderation status, duplicate flags.
- `GET /api/nzb/{id}/download` — Stream `.nzb` with sanitized `Content-Disposition` filename; records `nzb_download_history`.
- `PUT /api/nzb/{id}` — Edit metadata / link to `edition_group_id` / override parsed anime info.
- `DELETE /api/nzb/{id}` — Soft delete (`deleted_at`, `deleted_by_id`) with moderation event.
- `POST /api/nzb/{id}/moderation` — Approve / reject / flag duplicate / edit note.
- `GET /api/nzb/history/uploads` & `GET /api/nzb/history/downloads` — User activity history.
- `GET /api/nzb/stats` — Indexer counts and recent ingestion metrics.
- `GET/POST/PUT/DELETE /api/admin/integrations` — Manage integration adapters & health checks (admin-only, secrets masked).
