# CONFIGURATION — Keys & Environment Overrides

Arcadia loads `config.yml` (or `ARCADIA_CONFIG`) and supports environment variable overrides via `ARCADIA_<SECTION>__<KEY>` (e.g., `ARCADIA_DATABASE__PASSWORD`).

## Existing Key Sections (Verified in `config.example.yml`)

- `database`: `max_connections`, `acquire_timeout_seconds`, `host`, `port`, `user`, `password`, `name`.
- `api`: `host`, `port`, `jwt_secret` (>= 32 chars), `log_level`, `frontend_url`, `max_page_size`, `max_torrent_size_bytes`, `demo_mode`, `tmdb_api_key`, `comic_vine_api_key`, `http_proxy`, `ip_check_providers`, `reverse_proxy_client_ip_header_name`.
- `tracker`: legacy BitTorrent tracker settings (`api_key`, `url`, `url_internal`, `allowed_torrent_clients`, etc.).
- `periodic_tasks`: intervals & `bonus_points_formula`.
- Optional: `smtp`, `image_host`, `ergo`, `telemetry`, `oidc`, `rate_limits`, `scrapers`.
- `frontend`: `api_base_url`, `site_name`, `enable_custom_front_page`, `referrer_allowed_domains`, `elysia_public_urls`.
- `content_types`: list of enabled title group content types.

## Planned NZB Configuration Section (Phases 04–07)

To be documented precisely when implemented:
- `nzb.max_file_bytes`, `nzb.max_uncompressed_bytes`, `nzb.max_files`, `nzb.max_segments`, `nzb.max_xml_depth`, `nzb.allow_gzip`.
- `newznab.enabled`, `newznab.default_limit`, `newznab.max_limit`, `newznab.daily_download_limit`.
- `integrations.*`: feature flags, base URLs, timeouts, retry/circuit-breaker settings (secrets via env vars).
