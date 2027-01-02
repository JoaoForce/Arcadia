use std::collections::BTreeMap;
use std::io::{Read, Write};

use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};

use crate::nzb::{
    NzbDigest, NzbError, NzbFile, NzbLimits, NzbSegment, ParsedNzb,
    model::{compute_binary_sha256, compute_semantic_sha256, extract_filename_from_subject},
};

const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];

/// Decompresses gzip-compressed NZB input with a strict uncompressed byte cap.
pub fn decompress_nzb_if_gzip(raw: &[u8], limits: &NzbLimits) -> Result<(Vec<u8>, bool), NzbError> {
    if raw.is_empty() {
        return Err(NzbError::EmptyInput);
    }
    if raw.len() > limits.max_input_bytes {
        return Err(NzbError::InputTooLarge {
            limit: limits.max_input_bytes,
        });
    }

    let is_gzip = raw.get(..2).is_some_and(|prefix| prefix == GZIP_MAGIC);
    if !is_gzip {
        if raw.len() > limits.max_uncompressed_bytes {
            return Err(NzbError::UncompressedTooLarge {
                limit: limits.max_uncompressed_bytes,
            });
        }
        return Ok((raw.to_vec(), false));
    }

    if !limits.allow_gzip {
        return Err(NzbError::GzipNotAllowed);
    }

    let cap = limits.max_uncompressed_bytes.saturating_add(1) as u64;
    let decoder = GzDecoder::new(raw);
    let mut out = Vec::new();
    decoder
        .take(cap)
        .read_to_end(&mut out)
        .map_err(|err| NzbError::InvalidGzip(err.to_string()))?;

    if out.len() > limits.max_uncompressed_bytes {
        return Err(NzbError::UncompressedTooLarge {
            limit: limits.max_uncompressed_bytes,
        });
    }
    if out.is_empty() {
        return Err(NzbError::EmptyInput);
    }

    Ok((out, true))
}

/// Compresses canonical NZB XML bytes for compact storage in PostgreSQL.
pub fn compress_nzb_gzip(xml_bytes: &[u8]) -> Result<Vec<u8>, NzbError> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(xml_bytes)
        .map_err(|err| NzbError::InvalidGzip(err.to_string()))?;
    encoder
        .finish()
        .map_err(|err| NzbError::InvalidGzip(err.to_string()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextTarget {
    Meta,
    Group,
    Segment,
}

#[derive(Default)]
struct FileBuilder {
    poster: String,
    posted_at_unix: i64,
    subject: String,
    groups: Vec<String>,
    segments: Vec<NzbSegment>,
    total_bytes: u64,
}

struct SegmentBuilder {
    number: u32,
    bytes: u64,
    message_id: String,
}

/// Parses an untrusted `.nzb` or `.nzb.gz` payload using bounded streaming XML parsing.
///
/// Security guarantees:
/// - Rejects any DTD internal subset (`[...]`), `<!ENTITY`, or `<!ELEMENT` (blocks XXE & Billion Laughs).
/// - Accepts standard external NZB `<!DOCTYPE nzb ...>` declaration without ever fetching external resources.
/// - Rejects custom named entity references (only allows XML predefined entities and numeric character refs).
/// - Enforces configurable limits on input size, uncompressed size, nesting depth, file count, segment count, and string length.
/// - Uses checked integer arithmetic when summing segment byte sizes.
pub fn parse_nzb(raw: &[u8], limits: &NzbLimits) -> Result<ParsedNzb, NzbError> {
    let (xml_bytes, was_gzip) = decompress_nzb_if_gzip(raw, limits)?;
    parse_nzb_xml(&xml_bytes, was_gzip, limits)
}

/// Parses already-decompressed NZB XML bytes so callers can avoid double gzip decompression.
pub fn parse_nzb_xml(
    xml_bytes: &[u8],
    was_gzip: bool,
    limits: &NzbLimits,
) -> Result<ParsedNzb, NzbError> {
    let xml =
        std::str::from_utf8(xml_bytes).map_err(|err| NzbError::InvalidUtf8(err.to_string()))?;

    let binary_sha256 = compute_binary_sha256(xml_bytes);

    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);
    reader.config_mut().check_end_names = true;

    let mut depth: usize = 0;
    let mut saw_root = false;
    let mut namespace: Option<String> = None;
    let mut meta: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut meta_count: usize = 0;
    let mut files: Vec<NzbFile> = Vec::new();
    let mut total_bytes: u64 = 0;
    let mut total_segments: usize = 0;
    let mut earliest_posted: Option<i64> = None;
    let mut latest_posted: Option<i64> = None;

    let mut in_head = false;
    let mut in_groups = false;
    let mut in_segments = false;
    let mut current_meta_type: Option<String> = None;
    let mut current_file: Option<FileBuilder> = None;
    let mut current_segment: Option<SegmentBuilder> = None;
    let mut current_text = String::new();
    let mut text_target: Option<TextTarget> = None;

    let mut buf = Vec::new();
    loop {
        let event = reader
            .read_event_into(&mut buf)
            .map_err(|err| NzbError::MalformedXml(err.to_string()))?;

        match event {
            Event::Eof => break,
            Event::DocType(dt) => {
                validate_doctype(dt.as_ref(), limits.max_string_bytes)?;
            }
            Event::Start(start) => {
                depth = depth.saturating_add(1);
                if depth > limits.max_xml_depth {
                    return Err(NzbError::XmlDepthExceeded {
                        limit: limits.max_xml_depth,
                    });
                }

                let qname = start.name();
                let local = local_name(qname.as_ref());
                match local {
                    "nzb" if depth == 1 => {
                        saw_root = true;
                        namespace = read_optional_attr(&start, "xmlns", limits)?;
                    }
                    "head" if saw_root && depth == 2 => {
                        in_head = true;
                    }
                    "meta" if in_head && depth == 3 => {
                        meta_count = meta_count.saturating_add(1);
                        if meta_count > limits.max_meta_entries {
                            return Err(NzbError::TooManyMetaEntries {
                                limit: limits.max_meta_entries,
                            });
                        }
                        current_meta_type =
                            Some(read_required_attr(&start, "type", "meta", limits)?);
                        current_text.clear();
                        text_target = Some(TextTarget::Meta);
                    }
                    "file" if saw_root && depth == 2 => {
                        if files.len() >= limits.max_files {
                            return Err(NzbError::TooManyFiles {
                                limit: limits.max_files,
                            });
                        }
                        let poster = read_required_attr(&start, "poster", "file", limits)?;
                        let date_str = read_required_attr(&start, "date", "file", limits)?;
                        let posted_at_unix = date_str.trim().parse::<i64>().map_err(|_| {
                            NzbError::InvalidNumber {
                                name: "date",
                                value: date_str,
                            }
                        })?;
                        let subject = read_required_attr(&start, "subject", "file", limits)?;
                        current_file = Some(FileBuilder {
                            poster,
                            posted_at_unix,
                            subject,
                            ..FileBuilder::default()
                        });
                    }
                    "groups" if current_file.is_some() && depth == 3 => {
                        in_groups = true;
                    }
                    "group" if in_groups && depth == 4 => {
                        if current_file
                            .as_ref()
                            .is_some_and(|f| f.groups.len() >= limits.max_groups_per_file)
                        {
                            return Err(NzbError::TooManyGroups {
                                limit: limits.max_groups_per_file,
                            });
                        }
                        current_text.clear();
                        text_target = Some(TextTarget::Group);
                    }
                    "segments" if current_file.is_some() && depth == 3 => {
                        in_segments = true;
                    }
                    "segment" if in_segments && depth == 4 => {
                        total_segments = total_segments.saturating_add(1);
                        if total_segments > limits.max_segments {
                            return Err(NzbError::TooManySegments {
                                limit: limits.max_segments,
                            });
                        }
                        let bytes_str = read_required_attr(&start, "bytes", "segment", limits)?;
                        let bytes = bytes_str.trim().parse::<u64>().map_err(|_| {
                            NzbError::InvalidNumber {
                                name: "bytes",
                                value: bytes_str,
                            }
                        })?;
                        let number_str = read_required_attr(&start, "number", "segment", limits)?;
                        let number = number_str.trim().parse::<u32>().map_err(|_| {
                            NzbError::InvalidNumber {
                                name: "number",
                                value: number_str,
                            }
                        })?;
                        current_segment = Some(SegmentBuilder {
                            number,
                            bytes,
                            message_id: String::new(),
                        });
                        current_text.clear();
                        text_target = Some(TextTarget::Segment);
                    }
                    _ => {}
                }
            }
            Event::Empty(empty) => {
                // Validate depth for self-closing elements too.
                if depth.saturating_add(1) > limits.max_xml_depth {
                    return Err(NzbError::XmlDepthExceeded {
                        limit: limits.max_xml_depth,
                    });
                }
                let qname = empty.name();
                let local = local_name(qname.as_ref());
                if local == "meta" && in_head && depth == 2 {
                    meta_count = meta_count.saturating_add(1);
                    if meta_count > limits.max_meta_entries {
                        return Err(NzbError::TooManyMetaEntries {
                            limit: limits.max_meta_entries,
                        });
                    }
                    let key = read_required_attr(&empty, "type", "meta", limits)?;
                    meta.entry(key).or_default().push(String::new());
                }
            }
            Event::Text(text) => {
                if text_target.is_some() {
                    append_bounded(&mut current_text, text.as_ref(), limits.max_string_bytes)?;
                }
            }
            Event::GeneralRef(entity_ref) => {
                let resolved = resolve_safe_entity(entity_ref.as_ref())?;
                if text_target.is_some() {
                    let mut tmp = [0u8; 4];
                    append_bounded(
                        &mut current_text,
                        resolved.encode_utf8(&mut tmp),
                        limits.max_string_bytes,
                    )?;
                }
            }
            Event::End(end) => {
                let qname = end.name();
                let local = local_name(qname.as_ref());
                match local {
                    "meta" if text_target == Some(TextTarget::Meta) => {
                        if let Some(key) = current_meta_type.take() {
                            meta.entry(key)
                                .or_default()
                                .push(current_text.trim().to_owned());
                        }
                        current_text.clear();
                        text_target = None;
                    }
                    "group" if text_target == Some(TextTarget::Group) => {
                        let grp = current_text.trim().to_ascii_lowercase();
                        if !grp.is_empty()
                            && let Some(file) = current_file.as_mut()
                            && !file.groups.iter().any(|g| g == &grp)
                        {
                            file.groups.push(grp);
                        }
                        current_text.clear();
                        text_target = None;
                    }
                    "segment" if text_target == Some(TextTarget::Segment) => {
                        if let (Some(mut seg), Some(file)) =
                            (current_segment.take(), current_file.as_mut())
                        {
                            seg.message_id = current_text
                                .trim()
                                .trim_start_matches('<')
                                .trim_end_matches('>')
                                .to_owned();
                            if seg.message_id.is_empty() {
                                return Err(NzbError::MalformedXml(
                                    "segment is missing message-id".to_owned(),
                                ));
                            }
                            file.total_bytes = file
                                .total_bytes
                                .checked_add(seg.bytes)
                                .ok_or(NzbError::ByteSizeOverflow)?;
                            total_bytes = total_bytes
                                .checked_add(seg.bytes)
                                .ok_or(NzbError::ByteSizeOverflow)?;
                            file.segments.push(NzbSegment {
                                number: seg.number,
                                bytes: seg.bytes,
                                message_id: seg.message_id,
                            });
                        }
                        current_text.clear();
                        text_target = None;
                    }
                    "groups" => in_groups = false,
                    "segments" => in_segments = false,
                    "head" => in_head = false,
                    "file" => {
                        if let Some(builder) = current_file.take() {
                            if builder.segments.is_empty() {
                                return Err(NzbError::FileWithoutSegments);
                            }
                            earliest_posted =
                                Some(earliest_posted.map_or(builder.posted_at_unix, |v| {
                                    v.min(builder.posted_at_unix)
                                }));
                            latest_posted =
                                Some(latest_posted.map_or(builder.posted_at_unix, |v| {
                                    v.max(builder.posted_at_unix)
                                }));
                            let filename = extract_filename_from_subject(&builder.subject);
                            files.push(NzbFile {
                                poster: builder.poster,
                                posted_at_unix: builder.posted_at_unix,
                                subject: builder.subject,
                                filename,
                                groups: builder.groups,
                                segments: builder.segments,
                                total_bytes: builder.total_bytes,
                            });
                        }
                    }
                    _ => {}
                }
                depth = depth.saturating_sub(1);
            }
            Event::Decl(_) | Event::Comment(_) | Event::PI(_) | Event::CData(_) => {}
        }
        buf.clear();
    }

    if !saw_root {
        return Err(NzbError::MissingRootElement);
    }
    if files.is_empty() {
        return Err(NzbError::NoFiles);
    }

    let semantic_sha256 = compute_semantic_sha256(&files);
    let primary_group = files.first().and_then(|f| f.groups.first()).cloned();
    let primary_poster = files
        .first()
        .map(|f| f.poster.clone())
        .filter(|p| !p.is_empty());
    let release_name = meta
        .get("title")
        .and_then(|v| v.first())
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .or_else(|| files.first().and_then(|f| f.filename.clone()))
        .or_else(|| files.first().map(|f| f.subject.clone()));

    Ok(ParsedNzb {
        namespace,
        meta,
        files,
        primary_group,
        primary_poster,
        release_name,
        total_bytes,
        segment_count: total_segments,
        earliest_posted_at_unix: earliest_posted,
        latest_posted_at_unix: latest_posted,
        was_gzip,
        digest: NzbDigest {
            binary_sha256,
            semantic_sha256,
        },
    })
}

fn validate_doctype(content: &str, max_len: usize) -> Result<(), NzbError> {
    if content.len() > max_len {
        return Err(NzbError::UnsafeXmlDeclaration(
            "DOCTYPE exceeds maximum allowed length".to_owned(),
        ));
    }
    let upper = content.to_ascii_uppercase();
    // Reject any internal DTD subset (`[...]`), ENTITY, or ELEMENT declarations.
    if content.contains('[')
        || content.contains(']')
        || upper.contains("ENTITY")
        || upper.contains("ELEMENT")
        || upper.contains("ATTLIST")
        || upper.contains("NOTATION")
    {
        return Err(NzbError::UnsafeXmlDeclaration(
            "DTD internal subset or entity declarations are forbidden".to_owned(),
        ));
    }
    let root_token = content.split_whitespace().next().unwrap_or("");
    if !root_token.eq_ignore_ascii_case("nzb") {
        return Err(NzbError::UnsafeXmlDeclaration(format!(
            "unexpected DOCTYPE root '{root_token}'"
        )));
    }
    Ok(())
}

fn resolve_safe_entity(name: &str) -> Result<char, NzbError> {
    match name {
        "amp" => Ok('&'),
        "lt" => Ok('<'),
        "gt" => Ok('>'),
        "quot" => Ok('"'),
        "apos" => Ok('\''),
        other => {
            if let Some(hex) = other
                .strip_prefix("#x")
                .or_else(|| other.strip_prefix("#X"))
            {
                let code = u32::from_str_radix(hex, 16).map_err(|_| {
                    NzbError::UnsafeXmlDeclaration(format!("invalid ref '&{other};'"))
                })?;
                char::from_u32(code).ok_or_else(|| {
                    NzbError::UnsafeXmlDeclaration(format!("invalid codepoint '&{other};'"))
                })
            } else if let Some(dec) = other.strip_prefix('#') {
                let code = dec.parse::<u32>().map_err(|_| {
                    NzbError::UnsafeXmlDeclaration(format!("invalid ref '&{other};'"))
                })?;
                char::from_u32(code).ok_or_else(|| {
                    NzbError::UnsafeXmlDeclaration(format!("invalid codepoint '&{other};'"))
                })
            } else {
                Err(NzbError::UnsafeXmlDeclaration(format!(
                    "custom entity '&{other};' is forbidden"
                )))
            }
        }
    }
}

fn local_name(raw: &str) -> &str {
    raw.rsplit(':').next().unwrap_or(raw)
}

fn read_optional_attr(
    start: &BytesStart<'_>,
    name: &str,
    limits: &NzbLimits,
) -> Result<Option<String>, NzbError> {
    for attr in start.attributes() {
        let attr = attr.map_err(|err| NzbError::MalformedXml(err.to_string()))?;
        if attr.key.as_ref() == name {
            let value = attr
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map_err(|err| NzbError::UnsafeXmlDeclaration(err.to_string()))?;
            if value.len() > limits.max_string_bytes {
                return Err(NzbError::StringTooLong {
                    limit: limits.max_string_bytes,
                });
            }
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

fn read_required_attr(
    start: &BytesStart<'_>,
    name: &'static str,
    element: &'static str,
    limits: &NzbLimits,
) -> Result<String, NzbError> {
    let value = read_optional_attr(start, name, limits)?;
    value.ok_or(NzbError::MissingAttribute { element, name })
}

fn append_bounded(target: &mut String, chunk: &str, max_bytes: usize) -> Result<(), NzbError> {
    if target.len().saturating_add(chunk.len()) > max_bytes {
        return Err(NzbError::StringTooLong { limit: max_bytes });
    }
    target.push_str(chunk);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nzb::{
        NewznabItem, SpecialKind, build_caps_xml, build_error_xml, build_rss_xml,
        parse_release_name, sanitize_download_filename,
    };

    const VALID_NZB: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE nzb PUBLIC "-//newzBin//DTD NZB 1.1//EN" "http://www.newzbin.com/DTD/nzb/nzb-1.1.dtd">
<nzb xmlns="http://www.newzbin.com/DTD/2003/nzb">
  <head>
    <meta type="title">Sulmar.Anime.Show.S01E01.1080p.WEB-DL.x265-ARC</meta>
    <meta type="category">TV &gt; Anime</meta>
    <meta type="password">secret123</meta>
  </head>
  <file poster="sulmar@example.invalid" date="1735400000" subject='[SubsPlease] Show - 01 (1080p) "show_ep01.mkv" yEnc (1/2)'>
    <groups>
      <group>alt.binaries.multimedia.anime</group>
      <group>alt.binaries.teevee</group>
    </groups>
    <segments>
      <segment bytes="512000" number="1">msg-001@example.invalid</segment>
      <segment bytes="256000" number="2">&lt;msg-002@example.invalid&gt;</segment>
    </segments>
  </file>
</nzb>"#;

    #[test]
    fn parses_valid_nzb_with_standard_doctype_and_meta() {
        let parsed = parse_nzb(VALID_NZB.as_bytes(), &NzbLimits::default());
        assert!(parsed.is_ok(), "expected valid NZB: {parsed:?}");
        if let Ok(nzb) = parsed {
            assert_eq!(nzb.namespace.as_deref(), Some(crate::nzb::NZB_NAMESPACE));
            assert_eq!(
                nzb.title(),
                Some("Sulmar.Anime.Show.S01E01.1080p.WEB-DL.x265-ARC")
            );
            assert_eq!(nzb.password(), Some("secret123"));
            assert_eq!(
                nzb.meta
                    .get("category")
                    .and_then(|v| v.first())
                    .map(String::as_str),
                Some("TV > Anime")
            );
            assert_eq!(nzb.files.len(), 1);
            assert_eq!(nzb.segment_count, 2);
            assert_eq!(nzb.total_bytes, 768_000);
            assert_eq!(
                nzb.primary_group.as_deref(),
                Some("alt.binaries.multimedia.anime")
            );
            assert_eq!(
                nzb.files.first().and_then(|f| f.filename.as_deref()),
                Some("show_ep01.mkv")
            );
            assert!(!nzb.was_gzip);
        }
    }

    #[test]
    fn parses_gzipped_nzb_and_preserves_binary_digest() {
        let plain = parse_nzb(VALID_NZB.as_bytes(), &NzbLimits::default());
        let gz = compress_nzb_gzip(VALID_NZB.as_bytes());
        assert!(plain.is_ok() && gz.is_ok());
        if let (Ok(p), Ok(gz_bytes)) = (plain, gz) {
            let from_gz = parse_nzb(&gz_bytes, &NzbLimits::default());
            assert!(from_gz.is_ok());
            if let Ok(g) = from_gz {
                assert!(g.was_gzip);
                assert_eq!(p.digest.binary_sha256, g.digest.binary_sha256);
                assert_eq!(p.digest.semantic_sha256, g.digest.semantic_sha256);
            }
        }
    }

    #[test]
    fn distinguishes_binary_vs_semantic_duplicates() {
        let reordered = VALID_NZB
            .replace("secret123", "different_meta")
            .replace(
                "<segment bytes=\"512000\" number=\"1\">msg-001@example.invalid</segment>\n      <segment bytes=\"256000\" number=\"2\">&lt;msg-002@example.invalid&gt;</segment>",
                "<segment bytes=\"256000\" number=\"2\">msg-002@example.invalid</segment>\n      <segment bytes=\"512000\" number=\"1\">msg-001@example.invalid</segment>",
            );
        let a = parse_nzb(VALID_NZB.as_bytes(), &NzbLimits::default());
        let b = parse_nzb(reordered.as_bytes(), &NzbLimits::default());
        assert!(a.is_ok() && b.is_ok());
        if let (Ok(a), Ok(b)) = (a, b) {
            assert_ne!(a.digest.binary_sha256, b.digest.binary_sha256);
            assert_eq!(a.digest.semantic_sha256, b.digest.semantic_sha256);
        }
    }

    #[test]
    fn rejects_xxe_and_billion_laughs() {
        let xxe = r#"<?xml version="1.0"?>
<!DOCTYPE nzb [ <!ENTITY secret SYSTEM "file:///etc/passwd"> ]>
<nzb><file poster="p" date="1" subject="&secret;"><groups><group>alt.a</group></groups><segments><segment bytes="1" number="1">m@x</segment></segments></file></nzb>"#;
        assert!(matches!(
            parse_nzb(xxe.as_bytes(), &NzbLimits::default()),
            Err(NzbError::UnsafeXmlDeclaration(_))
        ));

        let custom_entity = r#"<?xml version="1.0"?>
<nzb><head><meta type="title">&lol9;</meta></head><file poster="p" date="1" subject="s"><groups><group>alt.a</group></groups><segments><segment bytes="1" number="1">m@x</segment></segments></file></nzb>"#;
        assert!(matches!(
            parse_nzb(custom_entity.as_bytes(), &NzbLimits::default()),
            Err(NzbError::UnsafeXmlDeclaration(_))
        ));
    }

    #[test]
    fn rejects_gzip_bomb() {
        let big = vec![b' '; 200_000];
        let gz = compress_nzb_gzip(&big);
        assert!(gz.is_ok());
        if let Ok(gz_bytes) = gz {
            let limits = NzbLimits {
                max_uncompressed_bytes: 16_384,
                ..NzbLimits::default()
            };
            assert!(matches!(
                parse_nzb(&gz_bytes, &limits),
                Err(NzbError::UncompressedTooLarge { .. })
            ));
        }
    }

    #[test]
    fn rejects_byte_overflow_depth_segments_and_malformed() {
        let overflow = r#"<nzb><file poster="p" date="1" subject="s"><groups><group>alt.a</group></groups><segments>
<segment bytes="18446744073709551615" number="1">a@x</segment>
<segment bytes="1" number="2">b@x</segment>
</segments></file></nzb>"#;
        assert!(matches!(
            parse_nzb(overflow.as_bytes(), &NzbLimits::default()),
            Err(NzbError::ByteSizeOverflow)
        ));

        let deep = "<a><a><a><a><a><a><a><a><a><a><a><a><a><a><a><a><a><nzb/></a></a></a></a></a></a></a></a></a></a></a></a></a></a></a></a></a>";
        assert!(matches!(
            parse_nzb(deep.as_bytes(), &NzbLimits::default()),
            Err(NzbError::XmlDepthExceeded { .. })
        ));

        let seg_limit = NzbLimits {
            max_segments: 1,
            ..NzbLimits::default()
        };
        assert!(matches!(
            parse_nzb(VALID_NZB.as_bytes(), &seg_limit),
            Err(NzbError::TooManySegments { limit: 1 })
        ));

        let no_segments = r#"<nzb><file poster="p" date="1" subject="s"><groups><group>alt.a</group></groups><segments/></file></nzb>"#;
        assert!(matches!(
            parse_nzb(no_segments.as_bytes(), &NzbLimits::default()),
            Err(NzbError::FileWithoutSegments)
        ));

        let malformed = r#"<nzb><file poster="p" date="1" subject="s"></nzb>"#;
        assert!(matches!(
            parse_nzb(malformed.as_bytes(), &NzbLimits::default()),
            Err(NzbError::MalformedXml(_))
        ));

        let missing_attr = "<nzb><file></nzb>";
        assert!(matches!(
            parse_nzb(missing_attr.as_bytes(), &NzbLimits::default()),
            Err(NzbError::MissingAttribute {
                element: "file",
                name: "poster"
            })
        ));
    }

    #[test]
    fn sanitizes_path_traversal_in_subject_and_download_filename() {
        assert_eq!(
            sanitize_download_filename("../../etc/passwd\r\nX-Injected:1", "fallback", "nzb"),
            "passwd__X-Injected_1.nzb"
        );
        let traversal = VALID_NZB.replace("show_ep01.mkv", r"..\..\evil:name.mkv");
        let parsed = parse_nzb(traversal.as_bytes(), &NzbLimits::default());
        assert!(parsed.is_ok());
        if let Ok(nzb) = parsed {
            assert_eq!(
                nzb.files.first().and_then(|f| f.filename.as_deref()),
                Some("evil_name.mkv")
            );
        }
    }

    #[test]
    fn parses_anime_and_ambiguous_release_names() {
        let ep = parse_release_name("[SubsPlease] Sousou no Frieren - 12v2 (1080p) [DEADBEEF].mkv");
        assert_eq!(ep.release_group.as_deref(), Some("SubsPlease"));
        assert_eq!(ep.absolute_episode, Some(12));
        assert_eq!(ep.revision, Some(2));
        assert_eq!(ep.resolution.as_deref(), Some("1080p"));
        assert!(!ep.ambiguous);

        let batch = parse_release_name(
            "Sample.Show.S01.1080p.BluRay.x265.10bit.HDR10.Dual.Audio.FLAC.PT-BR.BATCH-ARC",
        );
        assert_eq!(batch.season, Some(1));
        assert!(batch.is_batch);
        assert!(batch.dual_audio);
        assert_eq!(batch.bit_depth.as_deref(), Some("10bit"));
        assert_eq!(batch.video_codec.as_deref(), Some("H.265"));
        assert_eq!(batch.source.as_deref(), Some("BluRay"));
        assert!(batch.dynamic_range.iter().any(|d| d == "HDR10"));
        assert!(batch.audio_codecs.iter().any(|a| a == "FLAC"));
        assert!(batch.languages.iter().any(|l| l == "pt-BR"));
        assert_eq!(batch.release_group.as_deref(), Some("ARC"));

        let ova = parse_release_name("[Group] Show OVA 2024 2160p DV AV1");
        assert_eq!(ova.special_kind, Some(SpecialKind::Ova));
        assert_eq!(ova.year, Some(2024));
        assert_eq!(ova.video_codec.as_deref(), Some("AV1"));
        assert!(ova.dynamic_range.iter().any(|d| d == "DV"));

        let ambiguous = parse_release_name("Untitled Random Release");
        assert!(ambiguous.ambiguous);

        let nxm = parse_release_name("My.Show.1x05.1080p.Dublado.WEB-DL-ARC");
        assert_eq!(nxm.season, Some(1));
        assert_eq!(nxm.episode, Some(5));
        assert!(nxm.languages.iter().any(|l| l == "pt-BR"));

        let temp_pack = parse_release_name("Anime.Exemplo.Temporada.2.1080p.WEB-DL");
        assert_eq!(temp_pack.season, Some(2));
        assert!(temp_pack.is_batch);

        let special = parse_release_name(
            "One.Piece.Fan.Letter.SPECIAL.1080p.BluRay.HEVC.Dual-Audio.PT-BR-Arcadia",
        );
        assert_eq!(special.clean_title, "One Piece Fan Letter");
        assert_eq!(special.special_kind, Some(SpecialKind::Special));

        let ova_ep = parse_release_name("Frieren.OVA.01.1080p.BluRay.H265-Sulmar");
        assert_eq!(ova_ep.clean_title, "Frieren");
        assert_eq!(ova_ep.special_kind, Some(SpecialKind::Ova));
        assert_eq!(ova_ep.episode, Some(1));

        let ord_season = parse_release_name(
            "[SubsPlease] Kusuriya no Hitorigoto 2nd Season - 03 (1080p) [ABCD1234].mkv",
        );
        assert_eq!(ord_season.clean_title, "Kusuriya no Hitorigoto");
        assert_eq!(ord_season.season, Some(2));
        assert_eq!(ord_season.episode, Some(3));

        let yenc_subj = parse_release_name(
            r#"[03/15] - "[SubsPlease] Sousou no Frieren - 28 (1080p) [DEADBEEF].mkv" yEnc (1/85)"#,
        );
        assert_eq!(yenc_subj.clean_title, "Sousou no Frieren");
        assert_eq!(yenc_subj.absolute_episode, Some(28));

        assert_eq!(
            crate::nzb::normalize_anime_lookup_key("BLEACH 𝟐𝟎𝐭𝐡 𝐀𝐧𝐧𝐢𝐯𝐞𝐫𝐬𝐚𝐫𝐲 Ⅳ"),
            "bleach 20th anniversary iv"
        );
        assert!(crate::nzb::is_valid_title_alias(
            "Frieren: Beyond Journey's End"
        ));
        assert!(!crate::nzb::is_valid_title_alias(
            "At once stylish and surreal, URAHARA depicts the daily lives of three girls defending Harajuku from aliens in Tokyo."
        ));

        assert!(crate::nzb::nfo_indicates_ptbr_audio(
            "Audio\nLanguage : Portuguese (Brazil)\n"
        ));
        assert!(!crate::nzb::nfo_indicates_ptbr_audio(
            "Audio\nLanguage : Japanese\n"
        ));
    }

    #[test]
    fn builds_escaped_newznab_xml() {
        let caps = build_caps_xml("Arcadia <Test>", "https://nzb.example.invalid", 50, 100);
        assert!(caps.contains("Arcadia &lt;Test&gt;"));
        assert!(caps.contains(r#"id="5070" name="Anime""#));

        let err = build_error_xml(100, r#"Bad "key" & user"#);
        assert!(err.contains(r#"code="100""#));
        assert!(err.contains("&quot;key&quot; &amp; user"));

        let rss = build_rss_xml(
            "Arcadia",
            "https://nzb.example.invalid",
            0,
            1,
            &[NewznabItem {
                guid: "abc-123".to_owned(),
                title: "Show <S01E01>".to_owned(),
                download_url: "https://nzb.example.invalid/api/newznab?t=get&id=1".to_owned(),
                details_url: "https://nzb.example.invalid/nzb/1".to_owned(),
                pub_date_rfc2822: "Mon, 28 Dec 2026 20:00:00 +0000".to_owned(),
                category_id: 5070,
                category_name: "TV > Anime".to_owned(),
                size_bytes: 123_456,
                group: Some("alt.binaries.multimedia.anime".to_owned()),
                poster: Some("sulmar@example.invalid".to_owned()),
                imdb_id: None,
                tmdb_id: Some("12345".to_owned()),
                tvdb_id: Some("67890".to_owned()),
                anidb_id: Some("18846".to_owned()),
                mal_id: Some("52991".to_owned()),
                anilist_id: Some("154587".to_owned()),
                season: Some(1),
                episode: Some(1),
                languages: vec!["pt-BR".to_owned(), "ja".to_owned()],
                password_present: false,
                grabs: 3,
                files: 1,
            }],
        );
        assert!(rss.contains("Show &lt;S01E01&gt;"));
        assert!(rss.contains(r#"name="category" value="5070""#));
        assert!(rss.contains(r#"name="tmdbid" value="12345""#));
        assert!(rss.contains(r#"name="tvdbid" value="67890""#));
        assert!(rss.contains(r#"name="anidb" value="18846""#));
        assert!(rss.contains(r#"name="guid" value="abc-123""#));
        assert!(rss.contains(r#"name="password" value="0""#));
        assert!(rss.contains(r#"name="language" value="Portuguese (Brazil)""#));
        assert!(rss.contains(r#"name="language" value="Japanese""#));
    }

    #[test]
    fn parses_synthetic_500_files_5000_segments_within_budget() {
        let mut xml = String::with_capacity(600_000);
        xml.push_str(r#"<?xml version="1.0" encoding="UTF-8"?><nzb>"#);
        for f in 0..500u32 {
            xml.push_str(&format!(
                r#"<file poster="sulmar@example.invalid" date="1735400000" subject='[ARC] Show - {f:03} "file_{f:03}.rar"'><groups><group>alt.binaries.multimedia.anime</group></groups><segments>"#
            ));
            for s in 1..=10u32 {
                xml.push_str(&format!(
                    r#"<segment bytes="768000" number="{s}">f{f}-s{s}@example.invalid</segment>"#
                ));
            }
            xml.push_str("</segments></file>");
        }
        xml.push_str("</nzb>");

        let start = std::time::Instant::now();
        let parsed = parse_nzb(xml.as_bytes(), &NzbLimits::default());
        let elapsed = start.elapsed();
        assert!(parsed.is_ok(), "synthetic parse failed: {parsed:?}");
        if let Ok(nzb) = parsed {
            assert_eq!(nzb.files.len(), 500);
            assert_eq!(nzb.segment_count, 5_000);
            assert_eq!(nzb.total_bytes, 500 * 10 * 768_000);
        }
        assert!(elapsed.as_secs() < 5, "parse too slow: {elapsed:?}");
    }
}
