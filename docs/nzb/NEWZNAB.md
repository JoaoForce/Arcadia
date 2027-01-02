# NEWZNAB — API Specification & Compatibility Plan

## Endpoint

- Registered outside the `/api` JWT/envelope middleware scope as `/api/newznab` (avoids breaking existing REST clients and `side_effects_middleware`), rate-limited by `governor`.
- Authentication via `apikey` query parameter matched by SHA-256 against `api_keys.value_hash` (never stored in plaintext, never logged).

## Supported Operations (Target — Phase 06)

| Operation | Parameters | Response |
| --- | --- | --- |
| `t=caps` | none | XML `<caps>` (server, limits, searching, categories, subcategories) |
| `t=search` | `q`, `cat`, `group`, `offset`, `limit`, `maxage`, `extended`, `o=xml` | RSS 2.0 XML with `<newznab:attr>` |
| `t=tvsearch` | `q`, `tvdbid`, `tmdbid`, `imdbid`, `season`, `ep`, `cat`, `offset`, `limit` | RSS 2.0 XML |
| `t=movie` | `q`, `imdbid`, `tmdbid`, `cat`, `offset`, `limit` | RSS 2.0 XML |
| `t=music` | `q`, `artist`, `album`, `year`, `cat`, `offset`, `limit` | RSS 2.0 XML |
| `t=book` | `q`, `author`, `title`, `cat`, `offset`, `limit` | RSS 2.0 XML |
| `t=get` | `id`, `apikey` | `application/x-nzb` attachment (sanitized filename) |

## Standard Error Codes

- `100` Incorrect user credentials
- `101` Account suspended
- `102` Insufficient privileges
- `200` Missing parameter
- `201` Incorrect parameter
- `202` No such function
- `300` No such item
- `429` / `500` Request limit reached (mapped according to Newznab spec)

## Compatibility Status

| Client | Status | Evidence |
| --- | --- | --- |
| Prowlarr | NOT RUN | Planned Phase 06/08 |
| Sonarr | NOT RUN | Planned Phase 06/08 |
| Radarr | NOT RUN | Planned Phase 06/08 |
| Lidarr | NOT RUN | Planned Phase 06/08 |
| NZBHydra2 | NOT RUN | Planned Phase 06/08 |
| SABnzbd / NZBGet | NOT RUN | Planned Phase 08 |
