# AGENTS.md — Arcadia NZB

Operational guide for any AI coding agent (Gemini, Codex, Claude, Antigravity, Cursor, etc.) continuing development of **Arcadia NZB** without relying on prior chat history.

## 1. Mission & Repository Rules

- **Goal:** Transform Arcadia (originally a private BitTorrent site and tracker framework) into a modern, private, self-hosted **Usenet/NZB indexer**, preserving Arcadia's community features and catalog hierarchy (`TitleGroup` -> `EditionGroup` -> releases, `Series`, `Artist`, `Collage`, forums, wiki, PMs, badges, invites, RBAC).
- **Development repository:** `https://github.com/JoaoForce/Arcadia` (fork of `Arcadia-Solutions/Arcadia`).
- **Active branch:** `feature/usenet-nzb` (never develop directly on `main`, never force push, never auto-merge, never change repo visibility).
- **Do NOT target:** `GaTuchoHD/Arcadia-NZB` or upstream `Arcadia-Solutions/Arcadia` for pushes/PRs without explicit authorization.
- **License:** Preserve **AGPL-3.0** (`LICENSE`).
- **Hard exclusions:** Do **not** implement Telegram, Discord, or n8n integrations. Do **not** use the name "Felipe" in synthetic demo data (use fictional users like `Sulmar`).
- **Issues status:** `has_issues: false` on `JoaoForce/Arcadia`. Do not change repo admin settings. Track work in `docs/nzb/PROGRESS.md`, `docs/nzb/HANDOFF.md`, `docs/nzb/ROADMAP.md`, and Pull Requests.
- **Start here on resume:** Read [docs/nzb/HANDOFF.md](docs/nzb/HANDOFF.md), [docs/nzb/PROGRESS.md](docs/nzb/PROGRESS.md), and [docs/nzb/AUDIT.md](docs/nzb/AUDIT.md) first.

## 2. Verified Architecture

- **Backend (Rust, edition 2024, `rust-toolchain = 1.100.1`):**
  - `backend/api` (`arcadia-api`): Actix Web 4 REST API, OpenAPI (`utoipa` + Swagger UI), JWT HS256 + scoped SHA-256 hashed API keys, `governor` rate limiting, `argon2`, `totp-rs`, `reqwest`.
  - `backend/common` (`arcadia-common`): shared errors, metrics, helper services (target home for the native `nzb` domain/parser module).
  - `backend/storage` (`arcadia-storage`): PostgreSQL via SQLx 0.9, compile-time checked queries (`.sqlx/` offline cache with 683 entries), migrations in `backend/storage/migrations/`.
  - `backend/periodic-tasks` (`arcadia-periodic-tasks`): `tokio-cron-scheduler` background jobs.
  - `shared` (`arcadia-shared`): config loading, OpenTelemetry setup, shared tracker models.
  - `tracker/arcadia_tracker`: legacy BitTorrent tracker (keep isolated until NZB replaces it; phase out in Phase 12).
- **Frontend (SPA):**
  - `frontend/`: Vue 3.5, TypeScript 6, PrimeVue 4.5 (`@primeuix/themes` Aura), Pinia 3, Vue Router 4.5, Vite 6.2, Vitest 4.1, `vue-i18n` 11 (`en.json` full, `fr.json` stub; add `pt-BR.json`).
- **Deployment:** `compose.yml` (PostgreSQL 18, `backend`, `tracker`, `frontend` via Caddy; optional profiles: `telemetry`, `images`/Elysia, `irc`/Ergo, `backup`).
- **Submodule:** `elysia` -> `https://github.com/Arcadia-Solutions/Elysia` (`main`).

## 3. Coding Conventions & Strict CI Rules

### Rust workspace lints (enforced with `-D warnings`)
- Workspace inherits dependency versions: **always** declare versions in root `Cargo.toml` `[workspace.dependencies]` and reference with `workspace = true` in member crates (checked by `scripts/check_versions_non_root_toml.sh`).
- Compile-time SQLx only: **always** use `sqlx::query!`/`query_as!`/`query_scalar!` macros (checked by `scripts/check_sqlx_compile_time_only.sh`). Refresh `.sqlx/` with `cargo sqlx prepare --workspace`.
- Never modify existing migrations (`scripts/check_migrations.sh`); always add a new timestamped `.sql` file.
- Forbidden/warned lints: `unwrap_used`, `expect_used`, `indexing_slicing`, `print_stdout`, `print_stderr`, `dbg_macro`, `todo`, `unreachable_pub`, `allow_attributes` (prefer `#[expect(..., reason = "...")]`), `unused_async`, `unused_self`, `needless_pass_by_value`, `redundant_clone`, `manual_let_else`, `match_same_arms`.
- Keep changes minimal and reuse existing Arcadia helpers/models (e.g., `TitleGroup`, `EditionGroup`, `Language`, `VideoCodec`, `AudioCodec`, `api_key_scopes.rs`, `rate_limit.rs`).

### Security rules (non-negotiable)
- Never commit secrets, tokens, API keys, or `.env` files.
- Redact API keys (`apikey`, `api-key`, `Authorization`) from all logs and traces.
- Hash secrets at rest (SHA-256 for API keys/tokens, Argon2id for passwords).
- Harden NZB parsing against XXE, DTD/entity expansion, XML bombs, gzip bombs, integer overflow, path traversal, deep nesting, and unbounded allocations.
- Guard every configurable outbound integration URL against SSRF (private/loopback/link-local IPs, DNS rebinding, redirects).
- Map every new `/api/*` endpoint in `backend/api/src/middlewares/api_key_scopes.rs`.

## 4. Reference Build & Test Commands

### Backend (requires Rust 1.100.1 + linker + PostgreSQL for SQLx/IT)
```bash
scripts/check_versions_non_root_toml.sh
scripts/check_sqlx_compile_time_only.sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo sqlx prepare --workspace --check
```

### Frontend (on Windows PowerShell with restricted ExecutionPolicy, use `npm.cmd`)
```bash
cd frontend
npm ci
npm run type-check
npm run test:unit -- --run
npm run lint
npm run check-format
npm run build-only
```

### Docker
```bash
docker compose config
docker compose build
```

### OpenAPI client regeneration
```bash
cargo run -p arcadia-api -- openapi > /tmp/openapi.json
OPENAPI_SPEC=/tmp/openapi.json npm --prefix frontend run gen:api
```

## 5. Git & Commit Strategy

- Use Conventional Commits: `docs:`, `feat(nzb):`, `feat(database):`, `feat(newznab):`, `feat(integrations):`, `feat(anime):`, `feat(frontend):`, `fix(security):`, `test(nzb):`, `refactor(tracker):`, `ci:`, `docs(agents):`.
- Commit small, coherent, verifiable units and push to `origin feature/usenet-nzb`.
- Update `docs/nzb/HANDOFF.md`, `docs/nzb/PROGRESS.md`, and the active `docs/nzb/phases/phase-XX.md` after every material milestone.

## 6. Continuity Protocol & Completion Criteria

A feature is **done** only when:
1. Code is implemented.
2. Applicable build passes.
3. Relevant tests actually ran and passed (classify honestly as `PASS`, `FAIL`, `BLOCKED`, `NOT RUN`, or `SKIPPED`).
4. Docs (`HANDOFF.md`, `PROGRESS.md`, relevant phase/domain doc) are updated.
5. Changes are committed and pushed (or patches preserved if push fails).
6. Risks and limits are documented.

Before ending any session: check `git status`, commit clean changes, push `feature/usenet-nzb`, update `HANDOFF.md` with exact next step and reproduction commands.
