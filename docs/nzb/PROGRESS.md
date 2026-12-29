# PROGRESS — Arcadia NZB

Status legend: `DONE` | `IN PROGRESS` | `BLOCKED` | `PENDING` | `SKIPPED`

| Phase | Title | Status | Notes |
| --- | --- | --- | --- |
| 00 | Repo init, upstream remote, `feature/usenet-nzb` branch | DONE | Cloned, pushed `feature/usenet-nzb` (`exit 0`) |
| 01 | Audit & baseline | DONE | Static audit + `/ponytail-audit` + frontend baseline PASS |
| 02 | AI agent documentation (`AGENTS.md`, `docs/nzb/*`, ADRs) | DONE | Core suite and ADRs 0001–0005 (`9bf19701`) |
| 03 | Native Usenet/NZB domain architecture | DONE | `backend/common/src/nzb/` + schema (`b4411d48`) |
| 04 | Secure Rust NZB parser + fixtures/tests | DONE | `quick-xml 0.43.0` + `flate2 1.1`; 13/13 unit tests PASS (`0.05s` synthetic 500-file/5,000-seg test) |
| 05 | PostgreSQL/SQLx migrations & repositories | DONE | 8 migrations on PG 16.15; `nzb_repository.rs` verified live (`test_nzb` IT PASS) |
| 06 | Newznab API (`caps`, `search`, `tvsearch`, `movie`, `music`, `book`, `get`) | DONE | `/api/newznab` + `RedactingRootSpanBuilder` + `test_nzb` IT PASS |
| 07 | Priority integrations (Ether, AIOStreams, InfiniDysk, Nuvio) | DONE | Official repos verified; SSRF guard w/ DNS pinning + shared `CircuitBreakerRegistry` + SABnzbd/InfiniDysk push/health; no Telegram/Discord/n8n |
| 08 | Usenet clients & automation (SABnzbd, NZBGet, *arr, NZBHydra2) | DONE (contract) | Newznab RSS/XML contract & SABnzbd `addfile` implemented; live external client test `NOT RUN` |
| 09 | Anime catalog & release parser | DONE | `anilist` GraphQL external source + release parser (original name preserved, ambiguity flag) + `AnimeCatalogView` catalog & calendar |
| 10 | Frontend Vue 3 + PrimeVue + `pt-BR`/`en` | DONE | 6 views, `nzbService.ts`, `pt-BR.json`, `EN`/`PT-BR` toggle; 8/8 lint/type/format/test/build checks PASS |
| 11 | Community features preservation & reputation adaptation | DONE (partial) | Community tables/routes/tests preserved (`test_api_keys` 8/8 PASS); honest Usenet grab disclaimer shown; full reputation/bonus rework deferred |
| 12 | Gradual BitTorrent removal | IN PROGRESS | `tracker` moved to `profiles: [legacy-bittorrent, full]`; full tracker/`bip_metainfo` removal remains deferred until final cutover |
| 13 | Security audit & hardening | DONE | Fixed `Cors::permissive()`, `Content-Disposition` sanitization, strict `formula_to_sql` tokenizer, DNS-pinned SSRF guard, `apikey` span redaction |
| 14 | Performance & homelab benchmarks | PARTIAL | Synthetic parser bench PASS (`0.05s` debug for 500 files/5,000 segments); DB 100k+ load test `NOT RUN` |
| 15 | Docker Compose / TrueNAS / Caddy deployment | PARTIAL | `compose.yml` updated (`legacy-bittorrent` profile); `docker compose build` `BLOCKED` (no Docker locally) |
| 16 | Observability (optional OpenTelemetry) | PARTIAL | `RedactingRootSpanBuilder` protects OTEL spans; dedicated NZB OTEL counters deferred |
| 17 | Automated testing suite | DONE (local) | Full workspace clippy `-D warnings` PASS; unit tests + `test_nzb` IT + `test_api_keys` IT + full frontend suite PASS |
| 18 | GitHub Actions CI for `feature/usenet-nzb` | DONE (config) | `backend.yml` & `frontend.yml` updated; execution `BLOCKED` until Actions enabled on fork |
| 19 | Commits & Pull Requests | IN PROGRESS | Opening Draft PR on `JoaoForce/Arcadia` (`has_issues: false` on fork) |
| 20 | Upstream sync strategy | DONE | Documented in `UPSTREAM_SYNC.md` |
| 21 | Final validation & report | IN PROGRESS | Delivering final matrix + Draft PR link |
