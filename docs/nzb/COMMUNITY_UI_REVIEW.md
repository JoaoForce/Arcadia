# NZB community UI review — 2026-12-29

Baseline b17c32db. The default Vue build serves NZB users. The presentation switch VITE_LEGACY_TRACKER=true is an explicit build-time opt-in for legacy controls. It does not start services or grant permissions. The API, its generated client, persisted identifiers, old records and database migrations remain unchanged.

## Routing and semantics

- Use /catalog for title and edition metadata, /anime for the anime grid, and /nzb for actual NZB searches. Title searches include groups without torrent rows. Tracker-specific sort and filter controls are excluded by default.
- Use /requests, /requests/new and /requests/:id. Bookmarks for /torrents, /torrent-requests, /new-torrent-request and /torrent-request/:id still resolve. /upload redirects to /nzb/upload, preserving the query and fragment. Legacy numeric file IDs must never be interpreted as NZB IDs.
- NZB uploads do not satisfy the database foreign key for an old request fill. The request detail explains how to share the link in comments. A native fill transaction remains a separate backend task. Historical fill records are kept.
- /notifications shows pending legacy events when relevant. Empty legacy tabs fall back to mentions. Old subscription management remains available by its direct query. Profile, search, shop, staff and artist pages separate transfer-only options from current NZB functionality. The stats index uses /api/nzb/stats, with extra community charts subject to view_stats_details.
- Community routes share page headings and panels, with links to the stats page. Auth forms use the site theme. Relative times follow the current locale. Informational notices expire after eight seconds, warning messages and unread state remain. On HTTP without Clipboard API, the integrations page offers manual copying.

## Verification

Edge with an ordinary preview account on 30ea8007 covered 70 Portuguese and 23 English route/query combinations, checking HTTP failures, console errors, rendered text, labels and 390px width. This included legacy aliases, all notification tabs, old stats and shop links, artist, request and collection detail. Public login, registration, application and password reset were separately opened without submitting. The follow-up CSS commit addresses the left edge of fixed notices, which page width alone could not detect.

Recheck on a populated isolated preview. Run npm run build, npm run test:unit -- --run, npm run lint:knip, npm run check-format from frontend. Check modified files with Oxlint, ESLint and Stylelint. At 320px and 390px verify toast bounds, menu access, and Newznab URL wrapping. With a standard account, check that /stats does not call protected tracker endpoints, /catalog shows NZB-only titles and /upload never asks for an announce URL. Verify the legacy opt-in and privileged settings separately before any tracker cutover.

Scope limits include staff-only interactions, old populated tracker records, account changes, real notification delivery, destructive actions and the financial or reward side effects of request and shop actions. Tests do not establish parity of the optional legacy build.
