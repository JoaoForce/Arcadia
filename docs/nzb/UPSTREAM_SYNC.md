# UPSTREAM_SYNC

## Remotes

- `origin`: `https://github.com/JoaoForce/Arcadia.git` (development target)
- `upstream`: `https://github.com/Arcadia-Solutions/Arcadia.git` (original reference)

## Sync Policy

1. Fetch upstream regularly: `git fetch upstream --prune`.
2. Inspect new commits touching preserved modules: `auth`, `users`, `api_key_scopes`, `rate_limit`, `forum`, `wiki`, `frontend/src/components`, `deny.toml`.
3. Cherry-pick or selectively merge security, auth, DB, performance, and dependency fixes onto a sync branch branched from `feature/usenet-nzb`.
4. Do **not** blindly merge BitTorrent tracker changes (`tracker/`, `bip_metainfo`, `hit_and_runs`, `announce_errors`) that conflict with NZB decoupling.
5. Run backend + frontend + migration checks before merging any upstream sync into `feature/usenet-nzb`.

## Expected Divergence Areas

- **Low conflict (preserve):** `auth`, `users`, `user_classes`, `invitations`, `forum`, `wiki`, `conversations`, `staff_pms`, `user_badges`, `collages`, `artists`, `series`, `title_groups`.
- **Medium conflict (adapt):** `routes.rs`, `api_key_scopes.rs`, `api_doc.rs`, `periodic-tasks/scheduler.rs`, `frontend/src/router/index.ts`, `frontend/src/i18n/*`, `compose.yml`, `.github/workflows/*`.
- **High divergence (replace/remove in Phase 12):** `tracker/`, `shared/src/tracker/`, `backend/api/vendored/bip_metainfo/`, `handlers/torrents/`, `torrent_repository.rs`.
