use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Default XML namespace defined by the NZB 1.0/1.1 specification.
pub const NZB_NAMESPACE: &str = "http://www.newzbin.com/DTD/2003/nzb";

/// Configurable resource and safety limits enforced while parsing untrusted NZB payloads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NzbLimits {
    /// Maximum accepted raw input size (compressed or plain XML) in bytes.
    pub max_input_bytes: usize,
    /// Maximum accepted uncompressed XML size in bytes (gzip bomb guard).
    pub max_uncompressed_bytes: usize,
    /// Maximum `<file>` elements allowed in one NZB.
    pub max_files: usize,
    /// Maximum total `<segment>` elements across all files in one NZB.
    pub max_segments: usize,
    /// Maximum `<group>` elements per `<file>`.
    pub max_groups_per_file: usize,
    /// Maximum `<meta>` elements in `<head>`.
    pub max_meta_entries: usize,
    /// Maximum XML element nesting depth.
    pub max_xml_depth: usize,
    /// Maximum length in bytes of any single attribute value, subject, meta value, or message-id.
    pub max_string_bytes: usize,
    /// Whether gzip-compressed `.nzb.gz` input is accepted.
    pub allow_gzip: bool,
}

impl Default for NzbLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 16 * 1024 * 1024,        // 16 MiB
            max_uncompressed_bytes: 64 * 1024 * 1024, // 64 MiB
            max_files: 10_000,
            max_segments: 250_000,
            max_groups_per_file: 32,
            max_meta_entries: 128,
            max_xml_depth: 16,
            max_string_bytes: 4096,
            allow_gzip: true,
        }
    }
}

/// Binary and semantic digests used to distinguish identical files from reposted/reordered NZBs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NzbDigest {
    /// SHA-256 of the canonical uncompressed NZB XML bytes.
    pub binary_sha256: [u8; 32],
    /// SHA-256 of normalized, sorted, deduplicated Usenet `message-id`s.
    pub semantic_sha256: [u8; 32],
}

impl NzbDigest {
    pub fn binary_sha256_hex(&self) -> String {
        bytes_to_hex(&self.binary_sha256)
    }

    pub fn semantic_sha256_hex(&self) -> String {
        bytes_to_hex(&self.semantic_sha256)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NzbSegment {
    pub number: u32,
    pub bytes: u64,
    pub message_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NzbFile {
    pub poster: String,
    pub posted_at_unix: i64,
    pub subject: String,
    /// Best-effort filename extracted from `subject` and sanitized against path traversal.
    pub filename: Option<String>,
    pub groups: Vec<String>,
    pub segments: Vec<NzbSegment>,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedNzb {
    pub namespace: Option<String>,
    pub meta: BTreeMap<String, Vec<String>>,
    pub files: Vec<NzbFile>,
    pub primary_group: Option<String>,
    pub primary_poster: Option<String>,
    pub release_name: Option<String>,
    pub total_bytes: u64,
    pub segment_count: usize,
    pub earliest_posted_at_unix: Option<i64>,
    pub latest_posted_at_unix: Option<i64>,
    pub was_gzip: bool,
    pub digest: NzbDigest,
}

impl ParsedNzb {
    pub fn password(&self) -> Option<&str> {
        self.meta
            .get("password")
            .and_then(|values| values.first())
            .map(String::as_str)
            .filter(|pw| !pw.is_empty())
    }

    pub fn title(&self) -> Option<&str> {
        self.meta
            .get("title")
            .and_then(|values| values.first())
            .map(String::as_str)
            .filter(|t| !t.is_empty())
    }

    /// Returns all unique newsgroup names across all files in sorted order.
    pub fn all_groups(&self) -> Vec<String> {
        let mut groups: Vec<String> = self
            .files
            .iter()
            .flat_map(|file| file.groups.iter().cloned())
            .collect();
        groups.sort();
        groups.dedup();
        groups
    }
}

pub(crate) fn compute_binary_sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub(crate) fn compute_semantic_sha256(files: &[NzbFile]) -> [u8; 32] {
    let mut ids: Vec<&str> = files
        .iter()
        .flat_map(|file| file.segments.iter().map(|seg| seg.message_id.as_str()))
        .map(|id| id.trim().trim_start_matches('<').trim_end_matches('>'))
        .filter(|id| !id.is_empty())
        .collect();
    ids.sort_unstable();
    ids.dedup();

    let mut hasher = Sha256::new();
    for id in ids {
        hasher.update(id.as_bytes());
        hasher.update(b"\n");
    }
    hasher.finalize().into()
}

pub fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        let hi = usize::from(byte >> 4);
        let lo = usize::from(byte & 0x0f);
        if let (Some(&h), Some(&l)) = (HEX.get(hi), HEX.get(lo)) {
            out.push(char::from(h));
            out.push(char::from(l));
        }
    }
    out
}

/// Sanitizes an untrusted filename for safe storage and HTTP `Content-Disposition` headers.
///
/// Strips directory components, null bytes, control chars, quotes, and path traversal sequences.
/// Returns `fallback` when nothing safe remains.
pub fn sanitize_download_filename(raw: &str, fallback: &str, extension: &str) -> String {
    let last_segment = raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(raw)
        .trim()
        .trim_matches('.');

    let mut cleaned = String::with_capacity(last_segment.len().min(180));
    for ch in last_segment.chars() {
        if cleaned.len() >= 180 {
            break;
        }
        if ch.is_control() || matches!(ch, '"' | '\'' | '<' | '>' | ':' | '|' | '?' | '*') {
            cleaned.push('_');
        } else {
            cleaned.push(ch);
        }
    }

    let cleaned = cleaned.trim().trim_matches('.').replace("..", "_");
    let base = if cleaned.is_empty() {
        fallback.to_owned()
    } else {
        cleaned
    };

    let ext = extension.trim_start_matches('.');
    if ext.is_empty() {
        return base;
    }

    let suffix = format!(".{ext}");
    if base.len() >= suffix.len()
        && base
            .get(base.len().saturating_sub(suffix.len())..)
            .is_some_and(|tail| tail.eq_ignore_ascii_case(&suffix))
    {
        base
    } else {
        format!("{base}{suffix}")
    }
}

/// Extracts and sanitizes a quoted filename from a Usenet `subject` line if present.
pub(crate) fn extract_filename_from_subject(subject: &str) -> Option<String> {
    let first_quote = subject.find('"')?;
    let rest = subject.get(first_quote.saturating_add(1)..)?;
    let end_quote = rest.find('"')?;
    let candidate = rest.get(..end_quote)?.trim();
    if candidate.is_empty() {
        return None;
    }
    let sanitized = sanitize_download_filename(candidate, "", "");
    if sanitized.is_empty() {
        None
    } else {
        Some(sanitized)
    }
}
