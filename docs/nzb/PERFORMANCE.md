# PERFORMANCE — Homelab Targets & Benchmarks

## Design Principles

- Optimize for self-hosted homelab deployments (Docker Compose, TrueNAS SCALE, Proxmox).
- Keep PostgreSQL as the single required datastore — do **not** mandate Redis, Elasticsearch, or OpenSearch.
- Stream XML parsing (`quick-xml`) and bound gzip decompression (`flate2::take`) to keep memory bounded regardless of input size.
- Use PostgreSQL `tsvector` GIN + `pg_trgm` GIN indexes for fast release search.

## Verified Benchmarks (2026-12-28)

Environment: Windows host, Rust `1.100.1-x86_64-pc-windows-gnu` (**debug unoptimized** profile — release `--opt-level=3` will be substantially faster).

| Benchmark | Command / Dataset | Result | Notes |
| --- | --- | --- | --- |
| NZB streaming parser (500 files / 5,000 segments) | `cargo test -p arcadia-common --lib parses_synthetic_500_files_5000_segments_within_budget` | **PASS — `0.05s` (~50 ms)** | Includes streaming XML parse, `binary_sha256`, sorted/deduped `semantic_sha256`, `checked_add`, and path traversal sanitization |
| End-to-end NZB + Newznab + PG 16.15 IT | `cargo test -p arcadia-api --test it test_nzb_end_to_end_and_newznab_contract` | **PASS — `3.69s`** | Includes DB setup/migrations, upload, gzip, binary/semantic dedup, FTS/`pg_trgm`, download, Newznab RSS/XML, moderation, soft delete |
| PostgreSQL large-dataset (100k+ releases) load test | N/A | NOT RUN | Planned on Linux/Docker homelab environment |
| Concurrent Newznab polling benchmark | N/A | NOT RUN | Planned on Linux/Docker homelab environment |
