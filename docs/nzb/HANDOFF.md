# HANDOFF — Arcadia NZB

- **Date:** 2026-12-28
- **Agent:** Antigravity (Execution Mode)
- **Repository:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`)
- **Branch:** `feature/usenet-nzb` (created from `main` @ `aa581e686bca3e3d5a92419846b78a8334c9067b`, pushed to `origin`)
- **Current Phase:** Phases 01–04 DONE — starting Wave 2 (Phases 05–06: SQLx storage, REST `/api/nzb`, Newznab `/api/newznab`)
- **Issues / PRs:** `has_issues: false` on fork (disabled administratively; not modified). No PR opened yet.

## Summary of Work Done

1. Cloned `JoaoForce/Arcadia`, added `upstream` remote (`Arcadia-Solutions/Arcadia`), verified fork `main` is identical to upstream `main` (`aa581e68`, v1.0.0, 2,275 repo entries, 1 submodule `elysia`).
2. Created and pushed `feature/usenet-nzb` to `origin` (`exit 0`, confirming push permission for `GaTuchoHD`).
3. Completed Phase 01 read-only codebase audit and `/ponytail-audit` quality/security scan across backend, storage migrations, periodic tasks, tracker, frontend, config, and CI workflows.
4. Established Phase 02 self-contained AI agent documentation (`AGENTS.md` and full `docs/nzb/` suite + 5 initial ADRs + `phases/phase-01.md`, `phases/phase-02.md`).
5. Executed full frontend baseline with `config.yml` copied from `config.ci.yml`: `npm.cmd ci` PASS, `type-check` PASS, `check-format` PASS, `test:unit -- --run` PASS (13 files, 366/366 tests), `build-only` PASS (31.43s).
6. Researched and identified all 4 priority integrations (`Ether` = `braedonsaunders/ether`, `AIO` = `Viren070/AIOStreams`, `InfiniDysk` = `infinidysk/infinidysk`, `Nuvio` = `NuvioMedia/NuvioTV` + `nuvio-usenet-engine`) in `docs/nzb/INTEGRATIONS.md`.
7. Installed user-space Rust `1.100.1-x86_64-pc-windows-gnu` (`rustfmt`, `clippy`) + portable WinLibs `gcc 16.2.0` and initialized disposable PostgreSQL 16.15 cluster on `127.0.0.1:5439`.
8. Implemented native NZB core in `backend/common/src/nzb/` (`mod.rs`, `model.rs`, `parser.rs`, `release_name.rs`, `newznab_xml.rs`) using `quick-xml 0.43.0` and `flate2 1.1` (workspace-inherited). Verified `clippy -D warnings` (exit 0) and 12/12 unit tests in `arcadia-common`.
9. Created additive migration `backend/storage/migrations/20261228210000_nzb_native_schema.sql` (`pg_trgm`, `api_key_scope_enum += 'nzb'`, 4 `nzb` permissions, 10 `nzb_*` tables, FTS GIN + `pg_trgm` GIN, `gen_random_uuid()` default for `guid`). Applied all 8 migrations cleanly on PG 16.15 (103 base tables).

## Decisions Taken

- Reuse `arcadia-common` for the native `nzb` domain/parser module instead of creating an extra crate (ADR-0001).
- Reuse `TitleGroup` / `EditionGroup` / `Series` / `Artist` / `Collage` and existing media enums (`Language`, `VideoCodec`, `AudioCodec`, etc.) as the catalog spine (ADR-0001).
- Use bounded streaming XML parsing (`quick-xml`) with strict entity/DTD/gzip/overflow limits (ADR-0002).
- Reuse SHA-256 hashed `api_keys` table pattern and `governor` rate limiting for Newznab (ADR-0003).
- Use PostgreSQL FTS + `pg_trgm` instead of Elasticsearch/OpenSearch (ADR-0004).
- Keep BitTorrent tables/tracker untouched until NZB substitutes are implemented and validated (ADR-0005).

## Known Blockers

1. **No Docker locally:** `docker` / `docker compose` are not installed on this Windows machine.
2. **GitHub Actions status unknown/unconfigured on fork:** `GET /repos/JoaoForce/Arcadia/actions/workflows` returned `total_count: 0`; `GET /repos/JoaoForce/Arcadia/actions/permissions` returned `HTTP 403` (requires admin permissions).
3. **Host PostgreSQL 16 (port 5432) requires password:** Use the isolated disposable PG 16.15 cluster at `scratch/pg_arcadia_test` on `127.0.0.1:5439` (user `arcadia`, `trust` auth).
4. **PowerShell script policy:** `npm.ps1` is blocked; use `npm.cmd`.

## Next Exact Task

1. Restart disposable PG 16.15 daemon on `127.0.0.1:5439`, re-apply all 8 migrations (to pick up `DEFAULT gen_random_uuid()`), export `DATABASE_URL=postgres://arcadia@127.0.0.1:5439/arcadia`, and verify `cargo check --workspace`.
2. Implement `backend/storage/src/models/nzb.rs`, `backend/storage/src/repositories/nzb_repository.rs`, REST `/api/nzb/*`, and Newznab `/api/newznab` with strict `apikey` redaction.

## Reproduction Commands

```powershell
Set-Location "C:\Users\felip\.gemini\antigravity\scratch\Arcadia"
git status --short
git branch -vv
git log -5 --oneline
```
