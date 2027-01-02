# ADR-0001: Native NZB Domain Alongside Existing `TitleGroup` / `EditionGroup`

- **Status:** Accepted (2026-12-28)
- **Context:** Arcadia already organizes media as `TitleGroup` -> `EditionGroup` -> `torrents`, with rich community metadata (`Series`, `Artist`, `Collage`, ratings, comments, tags).
- **Problem:** Simply renaming BitTorrent tables/types would leak infohash/peer/ratio semantics into Usenet, while rewriting from scratch would discard working community and catalog features.
- **Alternatives:** (1) Rename `torrents` to `nzbs`; (2) Start a new repo from scratch; (3) Add a native `nzb` module in `arcadia-common` and `nzb_*` tables attached optionally to `edition_groups`.
- **Decision:** Choose (3). Keep `TitleGroup` / `EditionGroup` and shared media enums, and model NZB releases natively (`nzb_releases`, files, newsgroups, attributes, import jobs, download history, moderation events) inside the existing workspace.
- **Justification:** Smallest complete change (Ponytail), zero loss of community features, clean separation of BitTorrent vs Usenet semantics.
- **Consequences:** Both schemas coexist temporarily until Phase 12.
- **Risks:** Temporary duplication of media metadata fields between legacy `torrents` and `nzb_releases`.
- **Rollback:** Drop additive `nzb_*` tables / revert commits without touching legacy tables.
