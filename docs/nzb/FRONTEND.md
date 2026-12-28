# FRONTEND — Vue 3 + TypeScript + PrimeVue Plan

## Existing Stack (Verified)

- Vue `^3.5.13`, TypeScript `~6.0.3`, PrimeVue `^4.5.5` (`@primeuix/themes` Aura preset with `.dark-theme` selector), Pinia `^3.0.1`, Vue Router `^4.5.0`, Vite `^6.2.1`, Vitest `^4.1.12`, `vue-i18n` `^11.0.0`.
- Existing i18n files: `frontend/src/i18n/en.json` (84,692 bytes), `frontend/src/i18n/fr.json` (3 bytes stub).

## Planned Additions (Phase 10)

- Add `frontend/src/i18n/pt-BR.json` and keep `en.json` complete; wire language switcher.
- Keep existing community views (login, invite register, dashboard, forum, wiki, requests, profile, staff dashboard, stats).
- Build functional NZB & Anime views backed by real endpoints:
  - NZB search & advanced filters
  - NZB release detail & file/newsgroup summary
  - Single NZB upload & batch import job monitor
  - Upload/download history (without fake Usenet transfer ratio)
  - Anime catalog, series/movies/OVAs, seasons/episodes, airing calendar, favorites/personal lists
  - Scoped Newznab API key management (create/copy-once/rotate/revoke)
  - Admin integrations & health panel + moderation queue + audit logs
- UX rules: dark/light mode, responsive layouts, skeleton loading, empty/error states, keyboard navigation & ARIA labels.
- Demo data rules: use fictional users such as `Sulmar`. **Never** use the name `Felipe`.
