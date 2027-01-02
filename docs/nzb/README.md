# Arcadia NZB Documentation Index

Documentation hub for migrating **Arcadia** into a native private **Usenet/NZB indexer**. All facts here must match the verified repository state.

| Document | Purpose |
| --- | --- |
| [HANDOFF.md](HANDOFF.md) | Latest session state, commit, blockers, and exact next task |
| [PROGRESS.md](PROGRESS.md) | Phase-by-phase status matrix (`PASS` / `FAIL` / `BLOCKED` / `NOT RUN` / `IN PROGRESS`) |
| [ROADMAP.md](ROADMAP.md) | Ordered 21-phase migration plan |
| [AUDIT.md](AUDIT.md) | Phase 01 BitTorrent component classification, dependency map, and `/ponytail-audit` findings |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Target native Usenet/NZB architecture |
| [DATABASE.md](DATABASE.md) | PostgreSQL/SQLx schema, Mermaid ER diagram, FTS/`pg_trgm`, migration strategy |
| [API.md](API.md) | Native REST endpoints (`/api/nzb` / OpenAPI) |
| [NEWZNAB.md](NEWZNAB.md) | Newznab XML/RSS specification and compatibility targets |
| [INTEGRATIONS.md](INTEGRATIONS.md) | Priority integrations (Ether, AIO, InfiniDisk, Nuvio) and Usenet client ecosystem |
| [ANIME.md](ANIME.md) | Anime catalog, external metadata sources, release name parser |
| [FRONTEND.md](FRONTEND.md) | Vue 3 + PrimeVue views, UX, accessibility, i18n (`pt-BR`, `en`) |
| [SECURITY.md](SECURITY.md) | Threat model, parser hardening, SSRF, API key redaction |
| [PERFORMANCE.md](PERFORMANCE.md) | Homelab performance targets, benchmarks, limits |
| [TESTING.md](TESTING.md) | Test strategy, baseline results, command log |
| [DEPLOYMENT.md](DEPLOYMENT.md) | Docker Compose, TrueNAS SCALE, Proxmox, Caddy deployment guide |
| [CONFIGURATION.md](CONFIGURATION.md) | Configuration keys and environment variable overrides |
| [TROUBLESHOOTING.md](TROUBLESHOOTING.md) | Common failure modes and fixes |
| [KNOWN_ISSUES.md](KNOWN_ISSUES.md) | Preexisting vs introduced issues and environment blockers |
| [ROLLBACK.md](ROLLBACK.md) | Backup, restore, and rollback procedures |
| [UPSTREAM_SYNC.md](UPSTREAM_SYNC.md) | Strategy to cherry-pick/merge improvements from `Arcadia-Solutions/Arcadia` |
| [adr/README.md](adr/README.md) | Architecture Decision Records index |
| `phases/` | Per-phase execution notes (`phase-01.md`, `phase-02.md`, ...) |
