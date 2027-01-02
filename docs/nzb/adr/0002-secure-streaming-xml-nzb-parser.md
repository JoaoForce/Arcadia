# ADR-0002: Secure Streaming XML NZB Parser in Rust

- **Status:** Accepted (2026-12-28)
- **Context:** Uploaded `.nzb` / `.nzb.gz` files are untrusted user input that can contain XML bombs, XXE payloads, external DTDs, gzip bombs, huge segment counts, or path traversal in subject names.
- **Problem:** DOM parsers buffer the whole tree and risk OOM or entity-expansion DoS; naive `<!DOCTYPE>` rejection breaks legitimate real-world NZBs.
- **Alternatives:** (1) DOM parser (`roxmltree`); (2) Regex parsing; (3) Bounded streaming XML parser (`quick-xml`) with explicit entity/depth/size/count/overflow limits and capped gzip decompression (`flate2`).
- **Decision:** Choose (3) in `backend/common/src/nzb/parser.rs`.
- **Justification:** Constant/bounded memory per file, explicit handling of standard NZB DOCTYPE without external resolution or custom entity expansion, strong unit testability with synthetic malicious fixtures.
- **Consequences:** Requires adding `quick-xml` (and `flate2` if gzip supported) to root `Cargo.toml` `[workspace.dependencies]` after verifying license compliance with `deny.toml`.
- **Risks:** Edge cases in malformed real-world NZB subjects/encodings; mitigate with fixtures and strict error reporting.
- **Rollback:** Remove `backend/common/src/nzb/` and unused workspace dependencies.
