# PROGRESS — Arcadia NZB

Status legend: `DONE` | `IN PROGRESS` | `BLOCKED` | `PENDING` | `SKIPPED`

| Phase | Title | Status | Notes |
| --- | --- | --- | --- |
| 00 | Repo init, upstream remote, `feature/usenet-nzb` branch | DONE | Cloned, pushed `feature/usenet-nzb` (`exit 0`) |
| 01 | Audit & baseline | DONE | Static audit + `/ponytail-audit` done; frontend baseline 100% PASS (366/366 tests, build, type-check, format); Rust/Docker/PG blocked locally |
| 02 | AI agent documentation (`AGENTS.md`, `docs/nzb/*`, ADRs) | DONE | Core suite and ADRs 0001–0005 created |
| 03 | Native Usenet/NZB domain architecture | PENDING | Blocked on Rust compilation checkpoint |
| 04 | Secure Rust NZB parser + fixtures/tests | PENDING | Blocked on Rust compilation checkpoint |
| 05 | PostgreSQL/SQLx migrations & repositories | PENDING | Preserve community tables; enable `pg_trgm` |
| 06 | Newznab API (`caps`, `search`, `tvsearch`, `movie`, `music`, `book`, `get`) | PENDING | Scoped hashed API keys + redaction |
| 07 | Priority integrations (Ether, AIO, InfiniDisk, Nuvio) | PENDING | Research official repos/APIs before coding; no Telegram/Discord/n8n |
| 08 | Usenet clients & automation (SABnzbd, NZBGet, *arr, NZBHydra2) | PENDING | Prefer Newznab where sufficient |
| 09 | Anime catalog & release parser | PENDING | AniList/MAL/Kitsu/TMDB/TVDB evaluation |
| 10 | Frontend Vue 3 + PrimeVue + `pt-BR`/`en` | PENDING | Functional views, no mockups, screenshots with `Sulmar` |
| 11 | Community features preservation & reputation adaptation | PENDING | Remove meaningless ratio/seedtime claims |
| 12 | Gradual BitTorrent removal | PENDING | Only after NZB replacement is validated |
| 13 | Security audit & hardening | PENDING | OWASP, SSRF, XXE, gzip bomb, CORS, header sanitization |
| 14 | Performance & homelab benchmarks | PENDING | Synthetic fixtures, no mandatory Redis/ES |
| 15 | Docker Compose / TrueNAS / Caddy deployment | PENDING | Non-root, healthchecks, PG private by default |
| 16 | Observability (optional OpenTelemetry) | PENDING | Structured logs + correlation IDs + redaction |
| 17 | Automated testing suite | PENDING | Backend + Frontend + Docker |
| 18 | GitHub Actions CI for `feature/usenet-nzb` | PENDING | Disable upstream deploy workflows in fork |
| 19 | Commits & Pull Requests | PENDING | Conventional Commits; `has_issues: false` on fork |
| 20 | Upstream sync strategy | PENDING | Documented in `UPSTREAM_SYNC.md` |
| 21 | Final validation & report | PENDING | Full evidence matrix |
