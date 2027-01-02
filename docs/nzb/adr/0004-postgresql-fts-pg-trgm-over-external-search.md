# ADR-0004: PostgreSQL FTS + `pg_trgm` Over External Search Engines

- **Status:** Accepted (2026-12-28)
- **Context:** Arcadia already uses PostgreSQL with `unaccent` enabled. The target deployment environment is self-hosted homelabs (Docker Compose, TrueNAS SCALE, Proxmox).
- **Problem:** Introducing Elasticsearch or OpenSearch adds heavy RAM/CPU/operational overhead for a private indexer.
- **Alternatives:** (1) Elasticsearch/OpenSearch; (2) Meilisearch; (3) PostgreSQL `tsvector` GIN + `pg_trgm` trigram GIN.
- **Decision:** Choose (3) in Phase 05 migrations.
- **Justification:** Zero extra containers, transactional consistency with `nzb_releases`, fast full-text and fuzzy release-name matching at private-indexer scale.
- **Consequences:** Re-evaluate only if benchmarks in Phase 14 show PostgreSQL cannot meet target latency on realistic synthetic datasets.
- **Risks:** Very broad leading-wildcard queries on huge tables require careful index/query design and pagination limits.
- **Rollback:** Drop search indexes/columns in a follow-up migration if ever replaced.
