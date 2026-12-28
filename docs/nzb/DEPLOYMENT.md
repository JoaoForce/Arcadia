# DEPLOYMENT — Docker Compose, TrueNAS SCALE & Homelab

## Existing Stack (`compose.yml`, Verified)

- Core services: `db` (`postgres:18`, internal only — no published host port), `backend` (port 8080 internal), `tracker` (127.0.0.1:8081), `frontend` (Caddy, port 5173:80).
- Optional profiles:
  - `telemetry`: `otel-lgtm` (Grafana 3000), `hostmetrics`.
  - `images`: `elysia_database`, `elysia_backend` (requires `elysia` submodule).
  - `irc`: `ergo_database`, `ergo`.
  - `backup`: `backup_cron` (restic).

## Target NZB Deployment Changes (Phase 15)

- Keep PostgreSQL unexposed externally by default.
- Make `tracker` optional under a legacy profile once NZB replaces it (Phase 12/15).
- Verify AMD64 and ARM64 multi-stage builds, non-root runtime users, health checks, restart policies, resource limits, and graceful shutdown.
- Document TrueNAS SCALE custom app / Dockge / Compose + Caddy reverse proxy setup.
- Never deploy directly to production without explicit user authorization.
