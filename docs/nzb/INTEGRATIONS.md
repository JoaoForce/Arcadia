# INTEGRATIONS — Priority Ecosystem & Usenet Clients

## Priority Integrations (Researched 2026-12-28)

All four target projects were identified from official sources. Verify exact API schemas and license terms from each repo before writing adapters in Phase 07.

| Integration | Official Repository | Role & Verified Mechanism | Arcadia Integration Path |
| --- | --- | --- | --- |
| **Ether** | `https://github.com/braedonsaunders/ether` | Self-hosted media server that streams directly from Usenet/debrid to Plex, Jellyfin, Emby, Infuse, Swiftfin, Silo, and Stremio. Checks article health before playback and supports password-protected RAR4/RAR5/7z via NZB metadata. | Confirm Newznab indexer API support & optional push/health metadata in Phase 07. |
| **AIOStreams** | `https://github.com/Viren070/AIOStreams` | Aggregates Stremio addons, debrid, and Usenet/NZB streams (`packages/docs/content/docs/guides/usenet.mdx`, companion Rust `engine`). Queries Newznab/Prowlarr/NZBHydra2 and plays via NNTP/Easynews/NzbDAV/AltMount/TorBox/StremThru Newz. | Native **Newznab API** (`t=caps`, `search`, `tvsearch`, `movie`, `get`) — zero redundant protocol needed! |
| **InfiniDysk** (formerly NzbDAV) | `https://github.com/infinidysk/infinidysk` (`www.infinidysk.com`) | Rust v2+ virtual filesystem (FUSE/WebDAV) streaming Usenet NZBs without full download. Exposes a **SABnzbd-compatible API**. | Optional **SABnzbd-compatible push adapter** to send `.nzb` releases directly to InfiniDysk/SABnzbd. |
| **Nuvio** | `https://github.com/NuvioMedia/NuvioTV` (+ `NuvioMobile`, `NuvioTVSmart`, `nuvio-usenet-engine`) | Streaming app with built-in Usenet streaming (`BUILT_IN_USENET.md`). Configured with NNTP provider credentials + a **Newznab-compatible indexer** directly in `Settings -> Integrations -> Usenet streaming`. | Native **Newznab API** (`t=caps`, `search`, `tvsearch`, `movie`, `get`). |

## Hard Exclusions

- **Do NOT implement Telegram, Discord, or n8n integrations.**

## Adapter Architecture (Phase 07)

- Prefer **Newznab** whenever the consumer already speaks Newznab (AIOStreams, Nuvio, Prowlarr, Sonarr, Radarr, Lidarr, NZBHydra2).
- Implement a single minimal `NzbIntegrationAdapter` trait only for outbound push/health checks (e.g., SABnzbd-compatible push for SABnzbd/InfiniDysk, plus verified Ether endpoint if applicable).
- Per-integration feature flags and admin config (secrets via env or encrypted at rest, never returned in GET responses).
- Strict outbound SSRF guard (block loopback, RFC1918/ULA private ranges, link-local, metadata IPs; validate after DNS resolution and on every redirect hop).
- Bounded timeouts, exponential backoff retries, simple circuit breaker, structured logs without secrets.
- Failure isolation: one down integration never blocks search, upload, or download.
