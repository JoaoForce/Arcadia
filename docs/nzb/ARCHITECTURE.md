# ARCHITECTURE — Native Usenet/NZB

Arcadia NZB extends the existing Arcadia workspace with native Usenet/NZB indexing rather than renaming BitTorrent entities.

## Reuse vs New Modules

- **Preserved spine:** `TitleGroup` -> `EditionGroup` -> releases, plus `Series`, `Artist`, `Collage`, `User`, `UserClass`, `api_keys`, `Forum`, `Wiki`, `Conversation`, `StaffPM`, `Notification`, `UserBadge`.
- **Shared media enums:** Reuse `Language`, `VideoCodec`, `AudioCodec`, `AudioChannels`, `VideoResolution`, `Source`, `Features` from `arcadia-storage`.
- **New native NZB core (`backend/common/src/nzb/`):**
  - `model.rs`: `ParsedNzb`, `NzbFile`, `NzbSegment`, `NzbMeta`, `NzbLimits`, `NzbDigest`.
  - `parser.rs`: streaming XML parser (`quick-xml`), DOCTYPE-safe (no external DTD/entity resolution), optional gzip cap, checked byte arithmetic, path traversal sanitization.
  - `release_name.rs`: anime/media release name parser (release group, resolution, codec, source, HDR/DV, audio/subtitles, dual/multi audio, season, episode, absolute episode, batch, revision) preserving the original name.
- **Storage (`backend/storage/`):** `nzb_*` tables and compile-time checked SQLx repositories (`.sqlx/` offline cache updated on schema changes).
- **API (`backend/api/`):**
  - REST endpoints under `/api/nzb/*` (OpenAPI documented, mapped in `api_key_scopes.rs`).
  - Newznab RSS/XML endpoint at `/api/newznab` (avoids colliding with `/api/*` JWT middleware and response envelope).
  - Integration adapters behind a single `NzbIntegrationAdapter` trait with SSRF protection, timeouts, retries/backoff, and circuit breaker.

## Identifiers & Deduplication

- **Binary digest (`sha256`):** Canonical SHA-256 of the raw uncompressed NZB bytes (enforced unique for active releases).
- **Semantic hash (`semantic_hash`):** SHA-256 over normalized sorted Usenet `message-id`s so re-exported/re-ordered NZBs for the exact same posting are flagged as semantic duplicates without rejecting distinct repacks.

## Non-Goals (Homelab Simplicity)

- No mandatory Redis, Elasticsearch, or OpenSearch.
- No Telegram, Discord, or n8n integrations.
- No fake "transfer ratio" or "seedtime" metrics for Usenet downloads.
