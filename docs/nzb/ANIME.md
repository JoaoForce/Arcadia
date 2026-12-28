# ANIME — Catalog & Release Parser Plan

## Reuse of Existing Arcadia Catalog

Arcadia already provides `TitleGroup`, `EditionGroup`, `MasterGroup`, `Series`, `Artist`, `Collage`, `tags`, `external_links`, `covers`, `public_ratings`, and `ContentType` (`movie`, `tv_show`, etc.). Anime support will extend this model without splitting the catalog or losing support for movies, TV, music, books, and software.

## External Metadata Sources (Phase 09 — To Evaluate)

- **TMDB** (already wired in `backend/api/src/handlers/external_db/get_tmdb_data.rs` when `api.tmdb_api_key` is set)
- **AniList** (GraphQL API — evaluate terms and rate limits)
- **MyAnimeList** (API v2 — evaluate OAuth/Client ID terms)
- **Kitsu** (JSON:API — evaluate availability)
- **TVDB** (v4 — evaluate API key terms)

## Release Name Parser Requirements

Parse while **always preserving the original `release_name`**:
- Release group (e.g., `[SubsPlease]`, `-GROUP`)
- Resolution (`480p`, `720p`, `1080p`, `2160p`/`4K`)
- Video codec (`x264`/`H.264`, `x265`/`HEVC`, `AV1`, `VP9`)
- Source (`WEB-DL`, `WEBRip`, `BluRay`/`BD`, `HDTV`, `Remux`)
- Dynamic range (`HDR`, `HDR10`, `HDR10+`, `DV`/Dolby Vision, `10bit`)
- Audio/subtitles (`FLAC`, `AAC`, `Opus`, `AC3`, `DTS`, `Dual Audio`, `Multi Audio`, languages/sub tags)
- Numbering (`S01E02`, `01 - 12`, absolute episode, OVA/ONA/Special, batch, `v2`/`v3`/PROPER/REPACK)

Ambiguous matches must **never** auto-link silently; require manual association/confirmation in the UI.
