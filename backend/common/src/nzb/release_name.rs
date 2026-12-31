use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpecialKind {
    Ova,
    Ona,
    Special,
    Movie,
    NcOpening,
    NcEnding,
}

/// Structured attributes parsed from a Usenet/anime release name.
///
/// Always preserves `original` verbatim so manual moderation can override ambiguous matches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedReleaseName {
    pub original: String,
    pub clean_title: String,
    pub release_group: Option<String>,
    pub year: Option<u16>,
    pub resolution: Option<String>,
    pub video_codec: Option<String>,
    pub bit_depth: Option<String>,
    pub source: Option<String>,
    pub dynamic_range: Vec<String>,
    pub audio_codecs: Vec<String>,
    pub dual_audio: bool,
    pub multi_audio: bool,
    pub languages: Vec<String>,
    pub subtitle_languages: Vec<String>,
    pub season: Option<u16>,
    pub episode: Option<u16>,
    pub episode_end: Option<u16>,
    pub absolute_episode: Option<u16>,
    pub special_kind: Option<SpecialKind>,
    pub is_batch: bool,
    pub revision: Option<u8>,
    pub proper_or_repack: bool,
    /// Set when numbering or title matching is ambiguous and must NOT be auto-linked silently.
    pub ambiguous: bool,
    pub ambiguity_reasons: Vec<String>,
}

/// Parses an anime or general media release name without discarding the original string.
pub fn parse_release_name(raw: &str) -> ParsedReleaseName {
    let original = raw.trim().to_owned();
    let unwrapped = unwrap_usenet_subject(&original);
    let folded = fold_styled_unicode(&unwrapped);
    let lower = folded.to_ascii_lowercase();
    let mut ambiguity_reasons = Vec::new();

    // Strip known container extension for token parsing only.
    let without_ext = strip_media_extension(&folded);

    // Leading `[Group]` is the standard anime convention; fallback to trailing `-GROUP`.
    let (release_group, after_group) = extract_release_group(without_ext);

    let tokens = tokenize(after_group);
    let resolution = detect_resolution(&lower);
    let video_codec = detect_video_codec(&lower);
    let bit_depth = detect_bit_depth(&lower);
    let source = detect_source(&lower);
    let dynamic_range = detect_dynamic_range(&lower);
    let audio_codecs = detect_audio_codecs(&lower);
    let dual_audio = lower.contains("dual audio")
        || lower.contains("dual-audio")
        || lower.contains("dual.audio")
        || tokens.iter().any(|t| t == "dual");
    let multi_audio = lower.contains("multi audio")
        || lower.contains("multi-audio")
        || lower.contains("multi.audio")
        || lower.contains("multi-sub")
        || lower.contains("multisub");
    let (languages, subtitle_languages) = detect_languages(&lower, &tokens);
    let special_kind = detect_special_kind(&tokens);
    let proper_or_repack = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "proper" | "repack" | "rerip"));

    let numbering = detect_numbering(after_group, &lower, &tokens, &mut ambiguity_reasons);

    let year = detect_year(&tokens);
    let clean_title = build_clean_title(
        after_group,
        numbering.season,
        numbering.episode,
        numbering.absolute_episode,
        year,
    );

    if clean_title.is_empty() {
        ambiguity_reasons.push("empty_clean_title".to_owned());
    }
    if numbering.season.is_some() && numbering.absolute_episode.is_some() {
        ambiguity_reasons.push("both_season_and_absolute_episode".to_owned());
    }
    if numbering.is_batch && numbering.episode.is_some() && numbering.episode_end.is_none() {
        ambiguity_reasons.push("batch_flag_with_single_episode".to_owned());
    }
    // Single number like `86` or `2049` without season/episode marker or group can be part of title.
    if numbering.season.is_none()
        && numbering.episode.is_none()
        && numbering.absolute_episode.is_none()
        && !numbering.is_batch
        && special_kind.is_none()
        && year.is_none()
    {
        ambiguity_reasons.push("no_episode_or_year_marker".to_owned());
    }

    let ambiguous = !ambiguity_reasons.is_empty();

    ParsedReleaseName {
        original,
        clean_title,
        release_group,
        year,
        resolution,
        video_codec,
        bit_depth,
        source,
        dynamic_range,
        audio_codecs,
        dual_audio,
        multi_audio,
        languages,
        subtitle_languages,
        season: numbering.season,
        episode: numbering.episode,
        episode_end: numbering.episode_end,
        absolute_episode: numbering.absolute_episode,
        special_kind,
        is_batch: numbering.is_batch,
        revision: numbering.revision,
        proper_or_repack,
        ambiguous,
        ambiguity_reasons,
    }
}

fn strip_media_extension(s: &str) -> &str {
    for ext in [
        ".nzb.gz", ".nzb", ".mkv", ".mp4", ".avi", ".m2ts", ".iso", ".cbz", ".cbr", ".epub", ".pdf",
    ] {
        if s.len() > ext.len()
            && s.get(s.len().saturating_sub(ext.len())..)
                .is_some_and(|tail| tail.eq_ignore_ascii_case(ext))
        {
            return s.get(..s.len().saturating_sub(ext.len())).unwrap_or(s);
        }
    }
    s
}

/// Unwraps a quoted filename from a raw Usenet/yEnc subject (`[01/12] - "Show - 01.mkv" yEnc (1/50)`)
/// when `<meta type="title">` was absent in the NZB header.
fn unwrap_usenet_subject(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if (lower.contains(" yenc") || raw.starts_with('['))
        && let Some(first_q) = raw.find('"')
        && let Some(rest) = raw.get(first_q.saturating_add(1)..)
        && let Some(end_q) = rest.find('"')
        && let Some(inner) = rest.get(..end_q)
    {
        let candidate = inner.trim();
        if candidate.len() >= 4 {
            return candidate.to_owned();
        }
    }
    raw.to_owned()
}

/// Folds mathematical styled Unicode (`𝟐𝟎𝐭𝐡`), fullwidth ASCII, and Roman numeral glyphs into standard text.
pub fn fold_styled_unicode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let code = u32::from(ch);
        if (0xFF01..=0xFF5E).contains(&code)
            && let Some(ascii) = char::from_u32(code - 0xFEE0)
        {
            out.push(ascii);
            continue;
        }
        if let Some(digit) = fold_math_digit(code) {
            out.push(digit);
            continue;
        }
        if let Some(alpha) = fold_math_alpha(code) {
            out.push(alpha);
            continue;
        }
        match ch {
            'Ⅰ' => out.push('I'),
            'Ⅱ' => out.push_str("II"),
            'Ⅲ' => out.push_str("III"),
            'Ⅳ' => out.push_str("IV"),
            'Ⅴ' => out.push('V'),
            'Ⅵ' => out.push_str("VI"),
            'Ⅶ' => out.push_str("VII"),
            'Ⅷ' => out.push_str("VIII"),
            'Ⅸ' => out.push_str("IX"),
            'Ⅹ' => out.push('X'),
            'Ⅺ' => out.push_str("XI"),
            'Ⅻ' => out.push_str("XII"),
            '’' | '‘' | '´' | '`' => out.push('\''),
            '“' | '”' => out.push('"'),
            '\u{3000}' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

fn fold_math_digit(code: u32) -> Option<char> {
    for base in [0x1D7CEu32, 0x1D7D8, 0x1D7E2, 0x1D7EC, 0x1D7F6] {
        if (base..base + 10).contains(&code) {
            return char::from_u32(u32::from(b'0') + (code - base));
        }
    }
    None
}

fn fold_math_alpha(code: u32) -> Option<char> {
    for (upper_base, lower_base) in [
        (0x1D400u32, 0x1D41Au32), // Bold
        (0x1D434, 0x1D44E),       // Italic
        (0x1D468, 0x1D482),       // Bold Italic
        (0x1D5A0, 0x1D5BA),       // Sans-Serif
        (0x1D5D4, 0x1D5EE),       // Sans-Serif Bold
        (0x1D608, 0x1D622),       // Sans-Serif Italic
        (0x1D63C, 0x1D656),       // Sans-Serif Bold Italic
        (0x1D670, 0x1D68A),       // Monospace
    ] {
        if (upper_base..upper_base + 26).contains(&code) {
            return char::from_u32(u32::from(b'A') + (code - upper_base));
        }
        if (lower_base..lower_base + 26).contains(&code) {
            return char::from_u32(u32::from(b'a') + (code - lower_base));
        }
    }
    None
}

/// Canonical lookup key for matching broken/abbreviated Usenet anime names against AniDB/AniList/MAL titles.
pub fn normalize_anime_lookup_key(raw: &str) -> String {
    let folded = fold_styled_unicode(raw);
    let mut out = String::with_capacity(folded.len());
    let mut prev_space = true;
    for ch in folded.chars() {
        match ch {
            'Ψ' | 'ψ' => {
                out.push_str("psi");
                prev_space = false;
            }
            '×' => {
                if !prev_space {
                    out.push(' ');
                }
                out.push('x');
                out.push(' ');
                prev_space = true;
            }
            c if c.is_alphanumeric() => {
                for lc in c.to_lowercase() {
                    out.push(lc);
                }
                prev_space = false;
            }
            '\'' => {}
            _ => {
                if !prev_space {
                    out.push(' ');
                    prev_space = true;
                }
            }
        }
    }
    out.trim().to_owned()
}

/// Filters out corrupted synonyms (such as full-paragraph synopses mistakenly placed in external DB synonym lists).
pub fn is_valid_title_alias(candidate: &str) -> bool {
    let trimmed = candidate.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 95 {
        return false;
    }
    if trimmed.contains('\n')
        || trimmed.contains("<br")
        || trimmed.contains("http://")
        || trimmed.contains("https://")
    {
        return false;
    }
    let word_count = trimmed.split_whitespace().count();
    if word_count > 14 {
        return false;
    }
    !(word_count >= 9 && (trimmed.ends_with('.') || trimmed.contains(", and ")))
}

fn extract_release_group(s: &str) -> (Option<String>, &str) {
    let trimmed = s.trim();
    if let Some(rest) = trimmed.strip_prefix('[')
        && let Some(end) = rest.find(']')
        && let Some(group) = rest.get(..end)
    {
        let g = group.trim();
        let remainder = rest.get(end.saturating_add(1)..).unwrap_or("").trim();
        if !g.is_empty() && g.len() <= 40 && !g.chars().all(|c| c.is_ascii_hexdigit()) {
            return (Some(g.to_owned()), remainder);
        }
    }

    // Scene-style trailing `-GROUP` (excluding CRC32 brackets and common non-group tokens).
    let without_trailing_bracket = strip_trailing_crc(trimmed).trim();
    if let Some(idx) = without_trailing_bracket.rfind('-')
        && let Some(candidate) = without_trailing_bracket.get(idx.saturating_add(1)..)
    {
        let g = candidate.trim();
        let g_lower = g.to_ascii_lowercase();
        let looks_like_group = !g.is_empty()
            && g.len() <= 24
            && !g.contains([' ', '.', '[', ']'])
            && !g.chars().all(|c| c.is_ascii_digit())
            && !matches!(
                g_lower.as_str(),
                "dl" | "rip" | "audio" | "sub" | "subs" | "batch" | "remux" | "hdr" | "sdr"
            );
        if looks_like_group && idx > 0 {
            return (
                Some(g.to_owned()),
                without_trailing_bracket.get(..idx).unwrap_or(trimmed),
            );
        }
    }

    (None, trimmed)
}

fn strip_trailing_crc(s: &str) -> &str {
    let trimmed = s.trim_end();
    if let Some(no_end) = trimmed.strip_suffix(']')
        && let Some(start) = no_end.rfind('[')
        && let Some(inner) = no_end.get(start.saturating_add(1)..)
        && inner.len() == 8
        && inner.chars().all(|c| c.is_ascii_hexdigit())
    {
        return no_end.get(..start).unwrap_or(trimmed);
    }
    trimmed
}

fn tokenize(s: &str) -> Vec<String> {
    s.split(|c: char| {
        c.is_whitespace() || matches!(c, '.' | '_' | '[' | ']' | '(' | ')' | '{' | '}' | '+' | '/')
    })
    .filter(|t| !t.is_empty())
    .map(str::to_ascii_lowercase)
    .collect()
}

fn detect_resolution(lower: &str) -> Option<String> {
    for (needle, label) in [
        ("2160p", "2160p"),
        ("4k", "2160p"),
        ("uhd", "2160p"),
        ("1440p", "1440p"),
        ("1080p", "1080p"),
        ("1080i", "1080i"),
        ("720p", "720p"),
        ("576p", "576p"),
        ("480p", "480p"),
        ("360p", "360p"),
    ] {
        if has_word(lower, needle) {
            return Some(label.to_owned());
        }
    }
    None
}

fn detect_video_codec(lower: &str) -> Option<String> {
    for (needle, label) in [
        ("av1", "AV1"),
        ("x265", "H.265"),
        ("h265", "H.265"),
        ("h.265", "H.265"),
        ("hevc", "H.265"),
        ("x264", "H.264"),
        ("h264", "H.264"),
        ("h.264", "H.264"),
        ("avc", "H.264"),
        ("vp9", "VP9"),
    ] {
        if has_word(lower, needle) {
            return Some(label.to_owned());
        }
    }
    None
}

fn detect_bit_depth(lower: &str) -> Option<String> {
    if has_word(lower, "10bit") || has_word(lower, "10-bit") || has_word(lower, "hi10p") {
        Some("10bit".to_owned())
    } else if has_word(lower, "12bit") || has_word(lower, "12-bit") {
        Some("12bit".to_owned())
    } else if has_word(lower, "8bit") || has_word(lower, "8-bit") {
        Some("8bit".to_owned())
    } else {
        None
    }
}

fn detect_source(lower: &str) -> Option<String> {
    for (needle, label) in [
        ("remux", "Remux"),
        ("bluray", "BluRay"),
        ("blu-ray", "BluRay"),
        ("bdrip", "BluRay"),
        ("bdmv", "BluRay"),
        ("web-dl", "WEB-DL"),
        ("webdl", "WEB-DL"),
        ("webrip", "WEBRip"),
        ("hdtv", "HDTV"),
        ("dvdrip", "DVD"),
    ] {
        if has_word(lower, needle) {
            return Some(label.to_owned());
        }
    }
    None
}

fn detect_dynamic_range(lower: &str) -> Vec<String> {
    let mut out = Vec::new();
    if has_word(lower, "dv") || lower.contains("dolby vision") || lower.contains("dolby.vision") {
        out.push("DV".to_owned());
    }
    if lower.contains("hdr10+") || lower.contains("hdr10plus") {
        out.push("HDR10+".to_owned());
    } else if has_word(lower, "hdr10") {
        out.push("HDR10".to_owned());
    } else if has_word(lower, "hdr") {
        out.push("HDR".to_owned());
    }
    out
}

fn detect_audio_codecs(lower: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (needle, label) in [
        ("truehd", "TrueHD"),
        ("atmos", "Atmos"),
        ("flac", "FLAC"),
        ("eac3", "E-AC-3"),
        ("ddp", "E-AC-3"),
        ("ac3", "AC3"),
        ("dts-hd", "DTS-HD"),
        ("dts", "DTS"),
        ("opus", "Opus"),
        ("aac", "AAC"),
    ] {
        if has_word(lower, needle) && !out.iter().any(|existing| existing == label) {
            out.push(label.to_owned());
        }
    }
    out
}

fn detect_languages(lower: &str, tokens: &[String]) -> (Vec<String>, Vec<String>) {
    let mut langs = Vec::new();
    let mut subs = Vec::new();
    if [
        "pt-br",
        "pt_br",
        "pt br",
        "ptbr",
        "brazilian",
        "brasileiro",
        "dublado",
        "nacional",
        "portuguese (br)",
        "portuguese brazil",
        "brazilian portuguese",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
    {
        langs.push("pt-BR".to_owned());
    }
    if tokens.iter().any(|t| matches!(t.as_str(), "jpn" | "jap")) {
        langs.push("ja".to_owned());
    }
    if tokens
        .iter()
        .any(|t| matches!(t.as_str(), "eng" | "english"))
    {
        langs.push("en".to_owned());
    }
    if tokens
        .iter()
        .any(|t| matches!(t.as_str(), "por" | "portuguese"))
        && !langs.iter().any(|l| l == "pt-BR")
    {
        langs.push("pt".to_owned());
    }
    if tokens
        .iter()
        .any(|t| matches!(t.as_str(), "sub" | "subs" | "subbed"))
    {
        if lower.contains("pt-br") || lower.contains("ptbr") || lower.contains("pt_br") {
            subs.push("pt-BR".to_owned());
        } else if lower.contains("eng") || lower.contains("english") {
            subs.push("en".to_owned());
        }
    }
    (langs, subs)
}

/// Detects Brazilian Portuguese audio indicators inside MediaInfo/NFO text.
pub fn nfo_indicates_ptbr_audio(nfo_text: &str) -> bool {
    let lower = nfo_text.to_ascii_lowercase();
    [
        "portuguese (br)",
        "portuguese (brazil)",
        "portuguese brazil",
        "brazilian portuguese",
        "portugues (br)",
        "portugues (brasil)",
        "portugues brasil",
        "pt-br",
        "pt_br",
        "pt br",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn detect_special_kind(tokens: &[String]) -> Option<SpecialKind> {
    for t in tokens {
        match t.as_str() {
            "ova" | "oad" => return Some(SpecialKind::Ova),
            "ona" => return Some(SpecialKind::Ona),
            "sp" | "special" | "specials" => return Some(SpecialKind::Special),
            "movie" => return Some(SpecialKind::Movie),
            "ncop" => return Some(SpecialKind::NcOpening),
            "nced" => return Some(SpecialKind::NcEnding),
            _ => {}
        }
    }
    None
}

struct ReleaseNumbering {
    season: Option<u16>,
    episode: Option<u16>,
    episode_end: Option<u16>,
    absolute_episode: Option<u16>,
    revision: Option<u8>,
    is_batch: bool,
}

fn detect_numbering(
    after_group: &str,
    lower: &str,
    tokens: &[String],
    ambiguity_reasons: &mut Vec<String>,
) -> ReleaseNumbering {
    let mut season = None;
    let mut episode = None;
    let mut episode_end = None;
    let mut absolute_episode = None;
    let mut revision = None;
    let mut is_batch = tokens
        .iter()
        .any(|t| matches!(t.as_str(), "batch" | "complete"));

    // Match SxxEyy(-Ezz), NxM, and `Season N` / `Temporada N` packs.
    for (idx, token) in tokens.iter().enumerate() {
        if let Some((s, e, end, rev)) = parse_sxe(token) {
            season = Some(s);
            episode = Some(e);
            episode_end = end;
            revision = revision.or(rev);
            break;
        }
        if let Some((s, e)) = parse_nxm(token) {
            season = Some(s);
            episode = Some(e);
            break;
        }
        if season.is_none()
            && matches!(token.as_str(), "season" | "temporada")
            && let Some(next) = tokens.get(idx + 1)
            && let Ok(s) = next.parse::<u16>()
            && (1..=99).contains(&s)
        {
            season = Some(s);
            if episode.is_none() && absolute_episode.is_none() {
                is_batch = true;
            }
            continue;
        }
        // Anime ordinal season markers: `2nd Season`, `3rd Season`, `4th Season`.
        if season.is_none()
            && let Some(ord) = parse_ordinal_season(token)
            && tokens
                .get(idx + 1)
                .is_some_and(|next| matches!(next.as_str(), "season" | "temporada" | "cour"))
        {
            season = Some(ord);
            continue;
        }
        // Standalone season pack e.g. `S01` or `S02`
        if season.is_none()
            && let Some(rest) = token.strip_prefix('s')
            && (rest.len() == 1 || rest.len() == 2)
            && rest.chars().all(|c| c.is_ascii_digit())
            && let Ok(s) = rest.parse::<u16>()
            && s > 0
        {
            season = Some(s);
        }
    }

    // Check anime dash-separated episode: `Title - 01`, `Title - 12v2`, `Title - 01-12`
    if episode.is_none() {
        for part in after_group.split(" - ").skip(1) {
            let first = part.split_whitespace().next().unwrap_or("");
            let first = first.trim_matches(['[', ']', '(', ')']);
            if let Some((ep, end, rev)) = parse_episode_or_range(first) {
                if end.is_some() {
                    is_batch = true;
                    episode = Some(ep);
                    episode_end = end;
                } else if season.is_some() {
                    episode = Some(ep);
                    is_batch = false;
                } else {
                    absolute_episode = Some(ep);
                }
                revision = revision.or(rev);
                break;
            }
        }
    }

    // Check special/OVA numbered tokens (`OVA 01`, `SP 02`, `Special 1`, `OVA01`, `SP01`).
    if episode.is_none() && absolute_episode.is_none() {
        for (idx, token) in tokens.iter().enumerate() {
            if matches!(token.as_str(), "ova" | "oad" | "ona" | "sp" | "special")
                && let Some(next) = tokens.get(idx + 1)
                && let Some((ep, rev)) = parse_ep_and_rev(next)
                && ep <= 99
            {
                episode = Some(ep);
                revision = revision.or(rev);
                break;
            }
            for prefix in ["ova", "oad", "ona", "sp"] {
                if let Some(rest) = token.strip_prefix(prefix)
                    && !rest.is_empty()
                    && let Some((ep, rev)) = parse_ep_and_rev(rest)
                    && ep <= 99
                {
                    episode = Some(ep);
                    revision = revision.or(rev);
                    break;
                }
            }
        }
    }

    // Check `01-12` range token when `season` is present without `E`.
    if season.is_some() && episode.is_none() {
        for token in tokens {
            if let Some((start, Some(end), _)) = parse_episode_or_range(token)
                && start < end
                && end <= 2000
            {
                episode = Some(start);
                episode_end = Some(end);
                is_batch = true;
                break;
            }
        }
    }

    // Detect standalone version marker like `v2` / `v3` when not attached to episode.
    if revision.is_none() {
        for token in tokens {
            if let Some(rest) = token.strip_prefix('v')
                && rest.len() == 1
                && let Ok(rev) = rest.parse::<u8>()
                && rev >= 2
            {
                revision = Some(rev);
                break;
            }
        }
    }

    // Multiple season tokens signal multi-season pack (mark for manual review).
    let season_hits = tokens
        .iter()
        .filter(|t| {
            t.strip_prefix('s').is_some_and(|rest| {
                (rest.len() == 1 || rest.len() == 2) && rest.chars().all(|c| c.is_ascii_digit())
            })
        })
        .count();
    if season_hits > 1 || lower.contains("season pack") {
        is_batch = true;
        if season_hits > 1 {
            ambiguity_reasons.push("multiple_season_markers".to_owned());
        }
    }

    ReleaseNumbering {
        season,
        episode,
        episode_end,
        absolute_episode,
        revision,
        is_batch,
    }
}

fn parse_nxm(token: &str) -> Option<(u16, u16)> {
    let (s_str, e_str) = token.split_once('x')?;
    if s_str.is_empty()
        || e_str.is_empty()
        || s_str.len() > 2
        || e_str.len() > 4
        || !s_str.chars().all(|c| c.is_ascii_digit())
        || !e_str.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let season = s_str.parse::<u16>().ok()?;
    let ep = e_str.parse::<u16>().ok()?;
    if season == 0 || ep == 0 {
        return None;
    }
    Some((season, ep))
}

fn parse_sxe(token: &str) -> Option<(u16, u16, Option<u16>, Option<u8>)> {
    let rest = token.strip_prefix('s')?;
    let e_pos = rest.find('e')?;
    let s_str = rest.get(..e_pos)?;
    if s_str.is_empty() || !s_str.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let season = s_str.parse::<u16>().ok()?;
    let after_e = rest.get(e_pos.saturating_add(1)..)?;
    let (ep, end, rev) = parse_episode_or_range(after_e)?;
    Some((season, ep, end, rev))
}

fn parse_episode_or_range(s: &str) -> Option<(u16, Option<u16>, Option<u8>)> {
    if let Some((left, right)) = s.split_once('-') {
        let (start, _) = parse_ep_and_rev(left)?;
        let (end, rev) = parse_ep_and_rev(right.strip_prefix('e').unwrap_or(right))?;
        if start <= end && end <= 5000 {
            return Some((start, Some(end), rev));
        }
        return None;
    }
    let (ep, rev) = parse_ep_and_rev(s)?;
    Some((ep, None, rev))
}

fn parse_ep_and_rev(s: &str) -> Option<(u16, Option<u8>)> {
    let (num_str, rev) = if let Some((n, r)) = s.split_once('v') {
        if r.len() == 1 && r.chars().all(|c| c.is_ascii_digit()) {
            (n, r.parse::<u8>().ok().filter(|v| *v >= 2))
        } else {
            return None;
        }
    } else {
        (s, None)
    };

    if num_str.is_empty() || num_str.len() > 4 || !num_str.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let num = num_str.parse::<u16>().ok()?;
    if num == 0 {
        return None;
    }
    Some((num, rev))
}

fn detect_year(tokens: &[String]) -> Option<u16> {
    tokens
        .iter()
        .filter(|t| t.len() == 4 && t.chars().all(|c| c.is_ascii_digit()))
        .filter_map(|t| t.parse::<u16>().ok())
        .find(|&y| (1950..=2035).contains(&y))
}

fn parse_ordinal_season(token: &str) -> Option<u16> {
    for suffix in ["st", "nd", "rd", "th"] {
        if let Some(num) = token.strip_suffix(suffix)
            && (1..=2).contains(&num.len())
            && num.chars().all(|c| c.is_ascii_digit())
            && let Ok(s) = num.parse::<u16>()
            && (1..=99).contains(&s)
        {
            return Some(s);
        }
    }
    match token {
        "second" => Some(2),
        "third" => Some(3),
        "fourth" => Some(4),
        _ => None,
    }
}

fn build_clean_title(
    after_group: &str,
    season: Option<u16>,
    episode: Option<u16>,
    absolute_episode: Option<u16>,
    year: Option<u16>,
) -> String {
    let normalized = strip_trailing_crc(after_group).replace(['.', '_'], " ");
    let words: Vec<&str> = normalized.split_whitespace().collect();
    let mut parts = Vec::new();
    for (idx, &word) in words.iter().enumerate() {
        let lower = word.to_ascii_lowercase();
        let trimmed = lower.trim_matches(['[', ']', '(', ')', '-']);
        if trimmed.is_empty() {
            if !parts.is_empty() && (absolute_episode.is_some() || episode.is_some()) {
                break;
            }
            continue;
        }
        if (season.is_some() || episode.is_some())
            && (parse_sxe(trimmed).is_some() || parse_nxm(trimmed).is_some())
        {
            break;
        }
        if season.is_some() && matches!(trimmed, "season" | "temporada") {
            break;
        }
        if season.is_some()
            && parse_ordinal_season(trimmed).is_some()
            && words.get(idx + 1).is_some_and(|next| {
                matches!(
                    next.to_ascii_lowercase()
                        .trim_matches(['[', ']', '(', ')', '-', ':']),
                    "season" | "temporada" | "cour"
                )
            })
        {
            break;
        }
        if season.is_some()
            && trimmed.strip_prefix('s').is_some_and(|r| {
                (1..=2).contains(&r.len()) && r.chars().all(|c| c.is_ascii_digit())
            })
        {
            break;
        }
        if year.is_some_and(|y| trimmed == y.to_string()) && !parts.is_empty() {
            break;
        }
        if !parts.is_empty() && is_clean_title_stop_token(trimmed) {
            break;
        }
        parts.push(word.trim_matches(['[', ']']));
    }
    parts.join(" ").trim_matches(['-', ':', ' ']).to_owned()
}

fn is_clean_title_stop_token(trimmed: &str) -> bool {
    if matches!(
        trimmed,
        "1080p"
            | "1080i"
            | "720p"
            | "2160p"
            | "1440p"
            | "576p"
            | "480p"
            | "360p"
            | "4k"
            | "8k"
            | "uhd"
            | "web-dl"
            | "webdl"
            | "webrip"
            | "bluray"
            | "blu-ray"
            | "bdrip"
            | "bdremux"
            | "bdmv"
            | "dvdrip"
            | "hdtv"
            | "remux"
            | "x264"
            | "x265"
            | "h264"
            | "h265"
            | "h.264"
            | "h.265"
            | "hevc"
            | "avc"
            | "av1"
            | "vp9"
            | "10bit"
            | "10-bit"
            | "12bit"
            | "8bit"
            | "hi10p"
            | "hdr"
            | "hdr10"
            | "hdr10+"
            | "dv"
            | "flac"
            | "aac"
            | "opus"
            | "eac3"
            | "e-ac-3"
            | "ddp"
            | "ac3"
            | "truehd"
            | "atmos"
            | "dts"
            | "dts-hd"
            | "dual"
            | "dual-audio"
            | "multi"
            | "multi-audio"
            | "multisub"
            | "multi-sub"
            | "subbed"
            | "dublado"
            | "nacional"
            | "pt-br"
            | "ptbr"
            | "pt_br"
            | "jpn"
            | "jap"
            | "eng"
            | "batch"
            | "complete"
            | "completo"
            | "proper"
            | "repack"
            | "rerip"
            | "special"
            | "specials"
            | "sp"
            | "ova"
            | "oad"
            | "ona"
            | "ncop"
            | "nced"
            | "vol"
            | "cbz"
            | "cbr"
            | "epub"
            | "pdf"
    ) {
        return true;
    }
    for prefix in ["ova", "oad", "ona", "sp"] {
        if let Some(rest) = trimmed.strip_prefix(prefix)
            && (1..=2).contains(&rest.len())
            && rest.chars().all(|c| c.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

fn has_word(haystack: &str, needle: &str) -> bool {
    let mut offset = 0;
    while let Some(pos) = haystack.get(offset..).and_then(|s| s.find(needle)) {
        let start = offset.saturating_add(pos);
        let end = start.saturating_add(needle.len());
        let before_ok = start == 0
            || haystack
                .get(..start)
                .and_then(|s| s.chars().next_back())
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        let after_ok = end >= haystack.len()
            || haystack
                .get(end..)
                .and_then(|s| s.chars().next())
                .is_none_or(|c| !c.is_ascii_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        offset = start.saturating_add(1);
    }
    false
}
