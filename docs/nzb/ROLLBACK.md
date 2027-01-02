# ROLLBACK

## Git / Branch Safety

- `main` in `JoaoForce/Arcadia` is kept untouched at upstream `aa581e686bca3e3d5a92419846b78a8334c9067b`.
- All NZB work lives on `feature/usenet-nzb` with small Conventional Commits.
- To revert a bad commit safely without rewriting pushed history: `git revert <sha>`.

## Database Safety

- Never edit existing migrations (`scripts/check_migrations.sh`).
- New NZB tables are additive until Phase 12, so reverting application code leaves legacy Arcadia tables intact.
- Always back up PostgreSQL (`pg_dump`) before running new migrations against any non-disposable environment.

## Deployment Rollback (Phase 15)

- Keep previous container image tags and database backup snapshot before upgrading.
- Restore procedure: stop services, restore `pg_dump` (if schema changed incompatibly), start previous image tags, verify `/health`, search, and NZB download.
