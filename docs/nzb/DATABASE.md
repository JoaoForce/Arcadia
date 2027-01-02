# DATABASE — PostgreSQL & SQLx

## Existing Foundation (Verified)

- Engine in `compose.yml`: `postgres:18` (local Windows machine currently runs PostgreSQL 16 without passwordless access).
- Existing migrations (`backend/storage/migrations/`): 7 `.sql` files (`20250312215600_initdb.sql` + 6 incremental migrations). Never modify existing migrations (`scripts/check_migrations.sh`).
- Offline query cache: 683 files in `.sqlx/`.
- Extensions currently enabled: `unaccent`. Planned addition in Phase 05: `pg_trgm`.

## Planned NZB Schema (Phase 05 — Incremental Migration)

Community tables (`users`, `user_classes`, `invitations`, `api_keys`, `title_groups`, `edition_groups`, `series`, `artists`, `collages`, `forum_*`, `wiki_articles`, `conversations`, `staff_pms`, `user_badges`, etc.) are preserved untouched. Legacy BitTorrent tables (`torrents`, `peers`, `hit_and_runs`, `announce_errors`) stay intact until Phase 12.

```mermaid
erDiagram
    users ||--o{ nzb_releases : uploads
    edition_groups ||--o{ nzb_releases : groups
    nzb_releases ||--o{ nzb_release_files : contains
    nzb_release_files ||--o{ nzb_release_segments : splits_into
    nzb_releases ||--o{ nzb_release_attributes : describes
    nzb_newsgroups ||--o{ nzb_release_newsgroups : hosts
    nzb_releases ||--o{ nzb_release_newsgroups : posted_to
    nzb_releases ||--o{ nzb_download_history : downloaded_as
    users ||--o{ nzb_download_history : downloads
    nzb_releases ||--o{ nzb_moderation_events : moderated_by
    users ||--o{ nzb_import_jobs : triggers
    nzb_integrations ||--o{ nzb_integration_events : logs
    api_keys ||--o{ nzb_download_history : authenticates
```

## Search Strategy

- Use PostgreSQL `tsvector` + GIN index (with `unaccent` immutable wrapper) for full-text search.
- Use `pg_trgm` GIN index on `release_name` for substring/fuzzy release matching.
- No Elasticsearch or OpenSearch required for homelab scale.

## Segment Storage Trade-off

Large multi-gigabyte NZBs can hold tens of thousands of segments. Phase 05 will store normalized `nzb_releases` + `nzb_release_files` + compressed raw NZB blob (`BYTEA` or configured blob store) alongside summary segment counts/byte totals, adding per-segment rows only where needed for inspection/dedup (final decision captured in ADR when implementing Phase 05).
