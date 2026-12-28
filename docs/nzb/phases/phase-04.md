# Phase 04 — Secure Rust NZB Parser

- **Date:** 2026-12-28
- **Status:** DONE (`clippy -D warnings` exit 0; unit tests passing)

## Security Defenses Verified

- Streaming XML parser (`quick-xml 0.43.0`) with zero external DTD resolution.
- Accepts legitimate `<!DOCTYPE nzb ...>` while rejecting internal subsets (`[...]`), `<!ENTITY`, `<!ELEMENT`, `<!ATTLIST`, `<!NOTATION` (blocks XXE & Billion Laughs).
- Rejects custom named entity references (permits only 5 XML predefined entities and numeric character references).
- Bounded gzip decompression (`flate2`) using `.take(max_uncompressed_bytes + 1)` (blocks gzip bombs).
- Configurable caps: `max_input_bytes`, `max_uncompressed_bytes`, `max_files`, `max_segments`, `max_groups_per_file`, `max_meta_entries`, `max_xml_depth`, `max_string_bytes`.
- Checked byte summation (`checked_add`) rejecting integer overflow.
- Path traversal and header control-char sanitization in subject filenames and `sanitize_download_filename`.
- Canonical `binary_sha256` vs normalized sorted message-id `semantic_sha256`.
