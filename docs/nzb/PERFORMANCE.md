# PERFORMANCE — Homelab Targets & Benchmarks

## Design Principles

- Optimize for self-hosted homelab deployments (Docker Compose, TrueNAS SCALE, Proxmox).
- Keep PostgreSQL as the single required datastore — do **not** mandate Redis, Elasticsearch, or OpenSearch.
- Stream XML parsing (`quick-xml`) and archive exports (`async_zip` + bounded `tokio::io::duplex`) to keep memory bounded regardless of input size.
- Use PostgreSQL `tsvector` + GIN + `pg_trgm` indexes for fast release search.

## Benchmark Status

| Benchmark | Result | Notes |
| --- | --- | --- |
| NZB streaming parser throughput & peak RSS | NOT RUN | Planned Phase 04/14 (requires Rust toolchain) |
| PostgreSQL FTS + `pg_trgm` search latency | NOT RUN | Planned Phase 05/14 |
| Concurrent Newznab `t=search` / `t=get` | NOT RUN | Planned Phase 06/14 |
