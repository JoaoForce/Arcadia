# Phases 10–13 — Frontend (`pt-BR`/`en`), Gradual Decoupling & Security Hardening

- **Date:** 2026-12-28
- **Status:** DONE (frontend 8/8 checks PASS; backend hardening verified by `clippy -D warnings` + `formula_to_sql` unit test + `test_api_keys` IT 8/8 PASS)

## Deliverables

- **Frontend (`frontend/src/`):**
  - `services/api/nzbService.ts` + Vitest unit test `services/api/__tests__/nzbService.test.ts`.
  - Complete `i18n/pt-BR.json` + matching `nzb` / `nav` keys in `i18n/en.json`.
  - Functional PrimeVue views: `NzbSearchView.vue`, `NzbDetailView.vue`, `NzbUploadView.vue` (single + batch import), `NzbHistoryView.vue` (with honest Usenet disclaimer — no fake transfer ratio), `AnimeCatalogView.vue` (catalog + release calendar), `NzbIntegrationsView.vue` (admin CRUD + health check + Newznab URL).
  - Routes wired in `router/index.ts` and nav links in `components/nav_menu/navItems.ts`.
- **Hardening (Phase 13, fixing `/ponytail-audit` items):**
  - Restricted CORS in `backend/api/src/main.rs` to `api.frontend_url` origin instead of `Cors::permissive()`.
  - Sanitized `Content-Disposition` filename in `download_dottorrent_file.rs` via `sanitize_download_filename`.
  - Replaced substring `replace()` in `backend/periodic-tasks/src/config.rs::formula_to_sql` with strict token allowlisting (+ unit test).
- **Gradual BitTorrent Decoupling (Phase 12):**
  - Moved `tracker` in `compose.yml` under `profiles: [legacy-bittorrent, full]`.
- **CI (Phase 18):**
  - Added `feature/usenet-nzb` branch trigger to `.github/workflows/backend.yml` and `.github/workflows/frontend.yml`.


2026-12-29 — Notifications: grouped navigation with mobile selector and localized mentions empty state. Verify /notifications?tab=mentions at 390px and desktop, switch to forum replies, then use browser Back. Check unread links with a browser fixture before exercising read actions.

2026-12-29 — [NZB community UI audit](../COMMUNITY_UI_REVIEW.md). Next check the privileged settings and historical events with dedicated fixtures. Keep legacy IDs distinct from NZB release IDs.

## 2026-12-30 — NZB request completion and staff UI

Backend fd6542ce adds native request fill, reversal, history and NZB safeguards for empty-title cleanup. The default UI accepts a release link or ID and asks for confirmation after upload. Staff screens separate legacy controls and keep stored permissions intact. Local verification covered 32 Rust integration tests and the 16 dashboard modules in Portuguese and English. See docs/nzb/COMMUNITY_UI_REVIEW.md for reproduction steps and metadata limits. Backend 7bcd1daf adds moderator-verified metadata for channels, sampling, features, language and other technical requirements. Next, open the metadata editor for an approved NZB on a test database, confirm its media facts, then verify the request match and reversal as described in the review. Never infer missing data to award a bounty.

## 2026-12-30 — Preview QA for staff and requests

All 16 staff sections opened under an administrator on the isolated preview. Historical denied paths were preserved as audit evidence. A synthetic request paid 50 BP to the NZB uploader and 50 BP to the member who filled it. The request actions now support keyboard use, reopening has a visible label, and the client refreshes balances after reversal. Verify the history link, counter and both balances after reopening, then refund the test vote during cleanup.

## 2026-12-30 — Staff dashboard visual review

Inspected the 16 preview sections with an administrator in Edge. Fixed compressed table headers and subjects at desktop widths, wrapping of NZB release names and maintenance actions, unlabeled creation controls, empty states and missing translations. Check both empty and populated tables when reviewing these screens. Historical API paths must remain accurate.

### Follow-up on the deployed dashboard

Reviewed all 16 staff sections in Edge on the isolated preview. The file picker needs a nonempty localized fallback because an empty slot restores the PrimeVue English default. Keep the period visible in the tag filters and the approved host hint separate from its field label.

### Administrative conversation list

Display localized titles for the exact request notices sent by the system account. Preserve stored subjects, search terms and all user-authored content. The dashboard regression test checks the sender and exact match.

### Shared palette and contrast review

Align dark surfaces, link colors, muted text, status indicators, and form borders with the charcoal reference. Respect the active light/dark scheme across the catalog, forum, dashboard, profile, and NZB forms. Run npm run test:unit -- --run src/palette.test.ts in frontend. Next, visually compare both themes in the internal browser on /staff-dashboard?tab=allConversations, /notifications?tab=mentions and the catalog. The browser was unavailable during this change. Verify alias discovery separately. On the isolated fixture the REST query for Frieren matched 20 releases, while Sousou no Frieren matched none.

### Discovery, release quality and observability
Migration 20261230181500 adds staff availability observations and a recent index. REST and Newznab share ranked title/alias matching and codec equivalents. GET /api/nzb adds is_batch, release_group and needs_review. GET /api/nzb/integration-events requires ManageNzbIntegrations and omits raw errors. Run cargo test -p arcadia-api --test it test_nzb. The frontend health check uses the internal HTTP listener.

### Anime identification and review
Season-aware matching guards against mismatched formats, years and IDs. Staff with moderate_nzb can preview, confirm and reverse release changes through /api/nzb/anime/quality. Keep the original filename and linked edition. Treat distinct seasons as review candidates. Check stale previews and audit history before retrying.

Preview verification on 2026-12-30: moderator 5 reviewed release 1 (E04 to E05, undo, reapply) and 6 (S02 AniDB 17196, AniList 145064, MAL 51009). Release 71 remains incomplete without a verified AniDB match. The spelling suggestion Friren requires manual selection. Use Staff dashboard > Metadata quality for subsequent review.

### Gap review
Use local numbering for overlapping seasons unless absolute numbering is explicit. Recover partial ranges and inspect batch files before assuming full coverage. Retry missing provider data independently. Catalog gaps use offset and limit with title ID as the final sort key.

### Catalog load and provider resilience
A per-instance snapshot shares sorted catalog gaps for up to five seconds. Search, filtering and paging run against this snapshot. Matrix backfill uses at most eight concurrent titles, skips duplicates and falls back to local data after 2.5 seconds. A subsequent request can retry.
