# Phases 07–09 — Priority Integrations, Usenet Clients & Anime Catalog

- **Date:** 2026-12-28
- **Status:** DONE (SSRF DNS pinning + shared `Arcadia.integration_breakers` + AniList source verified by `clippy -D warnings`, unit tests, and `test_nzb` IT)

## Deliverables

- **SSRF Guard (`backend/api/src/services/nzb_integrations/ssrf.rs`):** http/https only, blocks embedded credentials, localhost, loopback, link-local (`169.254.169.254`, `fe80::/10`), CGNAT, multicast, unspecified, and RFC1918/ULA unless explicitly opted in (`allow_private_lan`); re-validates DNS resolution; paired with `redirect::Policy::none()`.
- **Adapter & Circuit Breaker (`backend/api/src/services/nzb_integrations/adapter.rs`):** bounded retries with exponential backoff, per-integration circuit breaker (opens after 3 consecutive failures for 60s), redacts URL secrets via `err.without_url()`, hard-excludes `telegram`, `discord`, `n8n`.
- **Priority Ecosystem Coverage:**
  - `Ether` (`braedonsaunders/ether`): native Newznab consumer (`/api/newznab`).
  - `AIOStreams` (`Viren070/AIOStreams`): native Newznab consumer (`/api/newznab`).
  - `Nuvio` (`NuvioMedia/NuvioTV` + `nuvio-usenet-engine`): native Newznab consumer (`/api/newznab`).
  - `InfiniDysk` (`infinidysk/infinidysk`) & `SABnzbd`: health check (`/api?mode=version&output=json`) + NZB push (`/api?mode=addfile&output=json`).
- **Anime Catalog (`backend/api/src/handlers/external_db/get_anilist_data.rs`):** built-in `anilist` GraphQL external source preserving romaji/english/native titles, aliases, MAL link, genres, studio tags, cover/banner, and mapping cleanly into Arcadia `TitleGroup`.
