# PERFORMANCE — Homelab Targets & Benchmarks

## Design Principles

- Optimize for self-hosted homelab deployments (Docker Compose, TrueNAS SCALE, Proxmox).
- Keep PostgreSQL as the single required datastore — do **not** mandate Redis, Elasticsearch, or OpenSearch.
- Stream XML parsing (`quick-xml`) and bound gzip decompression (`flate2::take`) to keep memory bounded regardless of input size.
- Use PostgreSQL `tsvector` GIN + `pg_trgm` GIN indexes for fast release search.

## Verified Benchmarks (2026-12-28/29)

### Parser & Integration (Windows debug unoptimized)

Environment: Windows host, Rust `1.100.1-x86_64-pc-windows-gnu` (**debug unoptimized** profile — release `--opt-level=3` will be substantially faster).

| Benchmark | Command / Dataset | Result | Notes |
| --- | --- | --- | --- |
| NZB streaming parser (500 files / 5,000 segments) | `cargo test -p arcadia-common --lib parses_synthetic_500_files_5000_segments_within_budget` | **PASS — `0.04s`–`0.05s`** | Includes streaming XML parse, `binary_sha256`, sorted/deduped `semantic_sha256`, `checked_add`, and path traversal sanitization |
| End-to-end NZB + Newznab + PG 16.15 IT | `cargo test -p arcadia-api --test it test_nzb_end_to_end_and_newznab_contract` | **PASS — `1.51s`** | Includes DB setup/migrations, upload, NFO/PT-BR, gzip, binary/semantic dedup, FTS/`pg_trgm`, download, Newznab RSS/XML, quotas, rotation, watchlist, moderation, soft delete |

### 100,000-Row PostgreSQL 18 Benchmark (TrueNAS isolated `postgres:18` tmpfs)

Dataset: `100,000` synthetic `nzb_releases` rows (`generate_series`), user `Sulmar`, `ANALYZE nzb_releases`, **`119 MB`** total table + indexes size (`shared_buffers=512MB`).

| Query | Plan | Planning Time | Execution Time | Buffers |
| --- | --- | --- | --- | --- |
| FTS + category `5070` (`Frieren`) | `Index Scan using nzb_releases_category_created_idx` | `0.294 ms` | **`0.714 ms`** | `shared hit=104` |
| `pg_trgm` `ILIKE '%Frieren%'` (5,000 rows) | `Bitmap Index Scan on nzb_releases_release_name_trgm_idx` | `0.355 ms` | **`20.129 ms`** | `shared hit=5294` |
| `tvsearch` (`tmdb_id='209867'` + `season=1` + ep/pack) | `Bitmap Index Scan on nzb_releases_tmdb_idx` | `0.283 ms` | **`9.696 ms`** | `shared hit=5005` |
| Paginated latest (`ORDER BY created_at DESC LIMIT 25`) | `Gather Merge` + `Parallel Seq Scan` (2 workers) | `0.160 ms` | **`39.301 ms`** | `shared hit=7053` |

**Optimization note:** Bench 4 uses a `Parallel Seq Scan` because no partial index covers `(created_at DESC) WHERE deleted_at IS NULL AND status = 'approved'`. Adding that index in a future migration is expected to cut latest-listing latency below `1 ms`. Concurrent multi-client Newznab polling benchmark remains `NOT RUN`.
