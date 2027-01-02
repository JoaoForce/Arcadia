# NZB community UI review — 2026-12-29

Baseline b17c32db. The default Vue build serves NZB users. The presentation switch VITE_LEGACY_TRACKER=true is an explicit build-time opt-in for legacy controls. It does not start services or grant permissions. The API, its generated client, persisted identifiers, old records and database migrations remain unchanged.

## Routing and semantics

- Use /catalog for title and edition metadata, /anime for the anime grid, and /nzb for actual NZB searches. Title searches include groups without torrent rows. Tracker-specific sort and filter controls are excluded by default.
- Use /requests, /requests/new and /requests/:id. Bookmarks for /torrents, /torrent-requests, /new-torrent-request and /torrent-request/:id still resolve. /upload redirects to /nzb/upload, preserving the query and fragment. Legacy numeric file IDs must never be interpreted as NZB IDs.
- Since 2026-12-30, the NZB request form accepts a positive release ID or a local NZB detail URL. Uploading from the request returns to its detail page for explicit confirmation. See the protocol below.
- /notifications shows pending legacy events when relevant. Empty legacy tabs fall back to mentions. Old subscription management remains available by its direct query. Profile, search, shop, staff and artist pages separate transfer-only options from current NZB functionality. The stats index uses /api/nzb/stats, with extra community charts subject to view_stats_details.
- Community routes share page headings and panels, with links to the stats page. Auth forms use the site theme. Relative times follow the current locale. Informational notices expire after eight seconds, warning messages and unread state remain. On HTTP without Clipboard API, the integrations page offers manual copying.

## Verification

Edge with an ordinary preview account on 30ea8007 covered 70 Portuguese and 23 English route/query combinations, checking HTTP failures, console errors, rendered text, labels and 390px width. This included legacy aliases, all notification tabs, old stats and shop links, artist, request and collection detail. Public login, registration, application and password reset were separately opened without submitting. The follow-up CSS commit addresses the left edge of fixed notices, which page width alone could not detect.

Recheck on a populated isolated preview. Run npm run build, npm run test:unit -- --run, npm run lint:knip, npm run check-format from frontend. Check modified files with Oxlint, ESLint and Stylelint. At 320px and 390px verify toast bounds, menu access, and Newznab URL wrapping. With a standard account, check that /stats does not call protected tracker endpoints, /catalog shows NZB-only titles and /upload never asks for an announce URL. Verify the legacy opt-in and privileged settings separately before any tracker cutover.

Scope limits include staff-only interactions, old populated tracker records, account changes, real notification delivery, destructive actions and the financial or reward side effects of request and shop actions. Tests do not establish parity of the optional legacy build.

## 2026-12-30 — request and staff follow-up

POST /api/torrent-requests/fill uses the existing Requests scope. Send torrent_request_id with exactly one of nzb_id or the legacy torrent_id. The SQL migration 20261230130000 records the two types separately on both the request and its unfill history. The release must be active, approved, linked to the correct title and compatible with the specified criteria. Unknown metadata fails closed. Migration 20261230133000 adds verified_media, separate from untrusted XML metadata. PUT /api/nzb/{id} requires moderate_nzb. Omitting verified_media leaves the record untouched. Supplying the object replaces its fields. Only enter facts confirmed against a release. Staff may record source, audio codecs, audio channels, sampling, features, languages, subtitles, container, paired dimensions and log score. File extensions and parsed release metadata are used where applicable if no override exists. Existing requests and rewards are preserved.

The release is locked during the transaction. The request row serializes votes, fills and reversals. The uploader has the first hour. Later, a different filler splits the existing bounty with the uploader. POST /api/torrent-requests/unfill still requires the owner or manage_unfilled_requests, and reverses the payout while retaining the release ID and reason. Maintenance excludes non-deleted NZBs associated through a title or edition, even before approval.

The staff dashboard includes the NZB queue plus 15 permission-based modules. The standard build preserves hidden permission and configuration values during edits. Existing historical paths, raw changes, custom content and the optional legacy build may contain original terminology. Only the isolated test database was used for a real fill/reopen cycle.

Reproduce with cargo test -p arcadia-api --test it -- test_torrent_request test_nzb test_maintenance_tools and npm run test:unit -- --run in frontend. Open /staff-dashboard using a test account with all permissions in pt-BR and en. Check 1500, 390 and 320 px, the class and badge dialogs and the restricted state for a regular account. Test edits to live settings separately with explicit approval.

### Additional verification

On an isolated PostgreSQL database, submitting four simultaneous fills yielded one success and three conflicts. Saving the unchanged staff settings and permissions preserved their values. The release editor persisted verified 2.0 audio and Remux, then a matching request was filled and reopened in Edge. The integration suite also covers rejecting an unauthorized edit, invalid score, missing channels and a 5.1 mismatch before accepting 2.0. This is a moderator assertion, not an inspection of the media payload.
