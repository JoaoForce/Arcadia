# ROADMAP — Arcadia NZB

1. **Phase 01 — Audit & Baseline:** Map BitTorrent footprint, classify components, run `/ponytail-audit`, establish baseline test status.
2. **Phase 02 — AI Agent Documentation:** `AGENTS.md`, `docs/nzb/*`, ADRs, phase notes.
3. **Phase 03 — Native Usenet/NZB Architecture:** Domain model (`nzb_releases`, files, segments, newsgroups, attributes, jobs, moderation, download/upload history).
4. **Phase 04 — Secure NZB Parser (Rust):** Streaming XML parser (`quick-xml`), DOCTYPE-safe, XXE/entity-bomb/gzip-bomb/overflow/traversal defense, SHA-256 + semantic hash, synthetic fixtures & unit tests.
5. **Phase 05 — PostgreSQL & SQLx:** Incremental migrations preserving community tables, `pg_trgm` + FTS, repositories, `.sqlx/` offline cache.
6. **Phase 06 — Newznab API:** `t=caps`, `search`, `tvsearch`, `movie`, `music`, `book`, `get`, scoped hashed API keys, rate limiting, RSS 2.0 XML, redaction.
7. **Phase 07 — Priority Integrations:** Verify official repos/APIs for **Ether**, **AIO**, **InfiniDisk**, **Nuvio**; build SSRF-safe adapters with timeouts, retries, circuit breaker, health checks. (No Telegram, Discord, or n8n.)
8. **Phase 08 — Usenet Clients & Automation:** Validate compatibility with SABnzbd, NZBGet, Prowlarr, Sonarr, Radarr, Lidarr, NZBHydra2; batch import & generic webhooks.
9. **Phase 09 — Anime Catalog:** AniList/MAL/Kitsu/TMDB/TVDB evaluation, series/movies/OVAs/ONAs/specials, episodes, airing calendar, release-name parser preserving original name.
10. **Phase 10 — Frontend UX/UI:** Vue 3 + PrimeVue + TypeScript functional views, `pt-BR` & `en`, dark/light mode, responsive, accessible, screenshots with fictional user `Sulmar`.
11. **Phase 11 — Community Preservation & Reputation:** Keep users, invites, RBAC, forums, wiki, PMs, badges; adapt points/reputation to real NZB contributions.
12. **Phase 12 — Gradual BitTorrent Removal:** Disable and remove tracker/announce/scrape/peers/hit-and-run/ratio/`bip_metainfo` only after NZB substitutes are verified.
13. **Phase 13 — Security Hardening:** Threat model, CORS fix, `Content-Disposition` sanitization, SSRF guard, `cargo deny`, `npm audit`, secret scanning.
14. **Phase 14 — Performance:** Synthetic benchmarks (parser + PostgreSQL FTS/`pg_trgm`), homelab resource tuning, no mandatory Redis/ES.
15. **Phase 15 — Docker & Deployment:** Compose, TrueNAS SCALE, Proxmox, Caddy, non-root containers, healthchecks, PG private by default.
16. **Phase 16 — Observability:** Optional OpenTelemetry metrics, structured logs with correlation IDs and API key redaction.
17. **Phase 17 — Automated Testing:** Backend unit/IT/security, frontend type/unit/e2e/a11y, Docker smoke tests.
18. **Phase 18 — GitHub Actions CI:** Validate `feature/usenet-nzb`, protect/disable upstream deploy workflows.
19. **Phase 19 — Commits & Pull Requests:** Conventional Commits, PRs to `JoaoForce/Arcadia` (no auto-merge).
20. **Phase 20 — Upstream Sync:** Maintain documented cherry-pick workflow from `Arcadia-Solutions/Arcadia`.
21. **Phase 21 — Final Validation & Report:** Full evidence matrix and operational handoff.
