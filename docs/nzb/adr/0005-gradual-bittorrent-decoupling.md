# ADR-0005: Gradual BitTorrent Decoupling After NZB Validation

- **Status:** Accepted (2026-12-28)
- **Context:** 313 source files reference `torrent`, 62 reference `announce`, 37 reference `passkey`, and core community tables currently reference `torrents(id)` (e.g., `hit_and_runs`, `torrent_requests`, `torrent_reports`).
- **Problem:** Deleting BitTorrent code/tables upfront would break compilation, tests, and community workflows before NZB replacements exist.
- **Alternatives:** (1) Immediate deletion; (2) Coexistence followed by phased disabling and removal in Phase 12.
- **Decision:** Choose (2).
- **Justification:** Safe, reversible, preserves baseline tests and community features while delivering working NZB features incrementally.
- **Consequences:** Larger intermediate codebase until Phase 12 removes `tracker/`, `bip_metainfo`, and obsolete jobs/tables.
- **Risks:** Confusion between legacy torrent routes and new NZB routes; mitigate by clear labeling in docs and UI.
- **Rollback:** Keep `feature/usenet-nzb` clean with atomic commits; revert individual removal commits if a regression appears.
