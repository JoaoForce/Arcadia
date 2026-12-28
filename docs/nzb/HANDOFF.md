# HANDOFF — Arcadia NZB

- **Date:** 2026-12-28
- **Agent:** Antigravity (Execution Mode)
- **Repository:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`)
- **Branch:** `feature/usenet-nzb` (created from `main` @ `aa581e686bca3e3d5a92419846b78a8334c9067b`, pushed to `origin`)
- **Current Phase:** Phase 01 & 02 completed — checkpoint before Phase 03/04 Rust implementation
- **Issues / PRs:** `has_issues: false` on fork (disabled administratively; not modified). No PR opened yet.

## Summary of Work Done

1. Cloned `JoaoForce/Arcadia`, added `upstream` remote (`Arcadia-Solutions/Arcadia`), verified fork `main` is identical to upstream `main` (`aa581e68`, v1.0.0, 2,275 repo entries, 1 submodule `elysia`).
2. Created and pushed `feature/usenet-nzb` to `origin` (`exit 0`, confirming push permission for `GaTuchoHD`).
3. Completed Phase 01 read-only codebase audit and `/ponytail-audit` quality/security scan across backend, storage migrations, periodic tasks, tracker, frontend, config, and CI workflows.
4. Established Phase 02 self-contained AI agent documentation (`AGENTS.md` and full `docs/nzb/` suite + 5 initial ADRs + `phases/phase-01.md`, `phases/phase-02.md`).
5. Executed full frontend baseline with `config.yml` copied from `config.ci.yml`: `npm.cmd ci` PASS, `type-check` PASS, `check-format` PASS, `test:unit -- --run` PASS (13 files, 366/366 tests), `build-only` PASS (31.43s).
6. Researched and identified all 4 priority integrations (`Ether` = `braedonsaunders/ether`, `AIO` = `Viren070/AIOStreams`, `InfiniDysk` = `infinidysk/infinidysk`, `Nuvio` = `NuvioMedia/NuvioTV` + `nuvio-usenet-engine`) in `docs/nzb/INTEGRATIONS.md`.

## Decisions Taken

- Reuse `arcadia-common` for the native `nzb` domain/parser module instead of creating an extra crate (ADR-0001).
- Reuse `TitleGroup` / `EditionGroup` / `Series` / `Artist` / `Collage` and existing media enums (`Language`, `VideoCodec`, `AudioCodec`, etc.) as the catalog spine (ADR-0001).
- Use bounded streaming XML parsing (`quick-xml`) with strict entity/DTD/gzip/overflow limits (ADR-0002).
- Reuse SHA-256 hashed `api_keys` table pattern and `governor` rate limiting for Newznab (ADR-0003).
- Use PostgreSQL FTS + `pg_trgm` instead of Elasticsearch/OpenSearch (ADR-0004).
- Keep BitTorrent tables/tracker untouched until NZB substitutes are implemented and validated (ADR-0005).

## Known Blockers

1. **No Rust toolchain or C linker locally on Windows:** `rustc`, `cargo`, `rustup`, `sqlx-cli`, `msvc`/`vswhere.exe`, `gcc`/`clang`/`lld`, `docker`, and WSL distros are all absent.
2. **GitHub Actions status unknown/unconfigured on fork:** `GET /repos/JoaoForce/Arcadia/actions/workflows` returned `total_count: 0`; `GET /repos/JoaoForce/Arcadia/actions/permissions` returned `HTTP 403` (requires admin permissions).
3. **Local PostgreSQL 16 requires password:** Service `postgresql-x64-16` is running, but passwordless `psql -U postgres -w` failed (`fe_sendauth: no password supplied`). Also `compose.yml` targets PostgreSQL 18.
4. **PowerShell script policy:** `npm.ps1` is blocked; use `npm.cmd`.

## Next Exact Task

1. Establish verified Rust compilation path (`rustup` 1.100.1 + portable WinLibs `x86_64-pc-windows-gnu` linker in user-space, OR GitHub Actions CI on `feature/usenet-nzb`).
2. Start Phase 03 & Phase 04 (`backend/common/src/nzb/` streaming XML parser + fixtures + unit tests).

## Reproduction Commands

```powershell
Set-Location "C:\Users\felip\.gemini\antigravity\scratch\Arcadia"
git status --short
git branch -vv
git log -5 --oneline
```
