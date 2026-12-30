use std::fmt::Write as _;

/// Standard Newznab category identifiers relevant to Arcadia NZB.
pub const CAT_MOVIES: i32 = 2000;
pub const CAT_MOVIES_HD: i32 = 2040;
pub const CAT_MOVIES_UHD: i32 = 2045;
pub const CAT_AUDIO: i32 = 3000;
pub const CAT_AUDIO_LOSSLESS: i32 = 3040;
pub const CAT_PC: i32 = 4000;
pub const CAT_TV: i32 = 5000;
pub const CAT_TV_HD: i32 = 5040;
pub const CAT_TV_UHD: i32 = 5045;
pub const CAT_TV_ANIME: i32 = 5070;
pub const CAT_BOOKS: i32 = 7000;
pub const CAT_BOOKS_EBOOK: i32 = 7020;
pub const CAT_BOOKS_COMICS: i32 = 7030;
pub const CAT_OTHER: i32 = 8000;

/// Newznab specification error codes.
pub const ERR_INCORRECT_CREDENTIALS: i32 = 100;
pub const ERR_ACCOUNT_SUSPENDED: i32 = 101;
pub const ERR_INSUFFICIENT_PRIVILEGES: i32 = 102;
pub const ERR_MISSING_PARAMETER: i32 = 200;
pub const ERR_INCORRECT_PARAMETER: i32 = 201;
pub const ERR_NO_SUCH_FUNCTION: i32 = 202;
pub const ERR_NO_SUCH_ITEM: i32 = 300;
pub const ERR_REQUEST_LIMIT_REACHED: i32 = 500;

#[derive(Debug, Clone)]
pub struct NewznabItem {
    pub guid: String,
    pub title: String,
    pub download_url: String,
    pub details_url: String,
    pub pub_date_rfc2822: String,
    pub category_id: i32,
    pub category_name: String,
    pub size_bytes: u64,
    pub group: Option<String>,
    pub poster: Option<String>,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub anidb_id: Option<String>,
    pub mal_id: Option<String>,
    pub anilist_id: Option<String>,
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub languages: Vec<String>,
    pub password_present: bool,
    pub grabs: i64,
    pub files: i32,
}

pub fn newznab_language_label(code: &str) -> &str {
    match code.trim().to_ascii_lowercase().as_str() {
        "pt-br" | "pt_br" | "ptbr" => "Portuguese (Brazil)",
        "pt" | "por" => "Portuguese",
        "en" | "eng" => "English",
        "ja" | "jpn" => "Japanese",
        "es" | "spa" => "Spanish",
        "fr" | "fre" | "fra" => "French",
        "de" | "ger" | "deu" => "German",
        "it" | "ita" => "Italian",
        "ko" | "kor" => "Korean",
        "zh" | "chi" | "zho" => "Chinese",
        _ => code.trim(),
    }
}

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

pub fn category_name(cat_id: i32) -> &'static str {
    match cat_id {
        CAT_MOVIES => "Movies",
        CAT_MOVIES_HD => "Movies > HD",
        CAT_MOVIES_UHD => "Movies > UHD",
        CAT_AUDIO => "Audio",
        CAT_AUDIO_LOSSLESS => "Audio > Lossless",
        CAT_PC => "PC",
        CAT_TV => "TV",
        CAT_TV_HD => "TV > HD",
        CAT_TV_UHD => "TV > UHD",
        CAT_TV_ANIME => "TV > Anime",
        CAT_BOOKS => "Books",
        CAT_BOOKS_EBOOK => "Books > EBook",
        CAT_BOOKS_COMICS => "Books > Comics",
        _ => "Other",
    }
}

pub fn build_error_xml(code: i32, description: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><error code="{code}" description="{}"/>"#,
        xml_escape(description)
    )
}

pub fn build_caps_xml(
    server_title: &str,
    server_url: &str,
    default_limit: u32,
    max_limit: u32,
) -> String {
    let title = xml_escape(server_title);
    let url = xml_escape(server_url);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<caps>
  <server version="1.0" title="{title}" strapline="Arcadia NZB Indexer" url="{url}" />
  <limits max="{max_limit}" default="{default_limit}" />
  <registration available="no" open="no" />
  <searching>
    <search available="yes" supportedParams="q,cat" />
    <tv-search available="yes" supportedParams="q,cat,tvdbid,tmdbid,imdbid,anidbid,season,ep" />
    <movie-search available="yes" supportedParams="q,cat,imdbid,tmdbid" />
    <audio-search available="yes" supportedParams="q,cat" />
    <book-search available="yes" supportedParams="q,cat" />
  </searching>
  <categories>
    <category id="2000" name="Movies">
      <subcat id="2040" name="HD" />
      <subcat id="2045" name="UHD" />
    </category>
    <category id="3000" name="Audio">
      <subcat id="3040" name="Lossless" />
    </category>
    <category id="4000" name="PC" />
    <category id="5000" name="TV">
      <subcat id="5040" name="HD" />
      <subcat id="5045" name="UHD" />
      <subcat id="5070" name="Anime" />
    </category>
    <category id="7000" name="Books">
      <subcat id="7020" name="EBook" />
      <subcat id="7030" name="Comics" />
    </category>
    <category id="8000" name="Other" />
  </categories>
</caps>"#
    )
}

pub fn build_rss_xml(
    server_title: &str,
    server_url: &str,
    offset: i64,
    total: i64,
    items: &[NewznabItem],
) -> String {
    let mut xml = String::with_capacity(512 + items.len().saturating_mul(640));
    let _ = write!(
        xml,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:newznab="http://www.newznab.com/DTD/2010/feeds/attributes/">
  <channel>
    <title>{title}</title>
    <description>{title} Newznab Feed</description>
    <link>{url}</link>
    <newznab:response offset="{offset}" total="{total}" />
"#,
        title = xml_escape(server_title),
        url = xml_escape(server_url),
    );

    for item in items {
        let _ = write!(
            xml,
            r#"    <item>
      <title>{title}</title>
      <guid isPermaLink="false">{guid}</guid>
      <link>{download_url}</link>
      <comments>{details_url}</comments>
      <pubDate>{pub_date}</pubDate>
      <category>{cat_name}</category>
      <description>{title}</description>
      <enclosure url="{download_url}" length="{size}" type="application/x-nzb" />
      <newznab:attr name="category" value="{cat_id}" />
      <newznab:attr name="size" value="{size}" />
      <newznab:attr name="files" value="{files}" />
      <newznab:attr name="grabs" value="{grabs}" />
"#,
            title = xml_escape(&item.title),
            guid = xml_escape(&item.guid),
            download_url = xml_escape(&item.download_url),
            details_url = xml_escape(&item.details_url),
            pub_date = xml_escape(&item.pub_date_rfc2822),
            cat_name = xml_escape(&item.category_name),
            cat_id = item.category_id,
            size = item.size_bytes,
            files = item.files,
            grabs = item.grabs,
        );

        push_optional_attr(&mut xml, "guid", Some(item.guid.as_str()));
        push_optional_attr(&mut xml, "group", item.group.as_deref());
        push_optional_attr(&mut xml, "poster", item.poster.as_deref());
        push_optional_attr(&mut xml, "imdb", item.imdb_id.as_deref());
        push_optional_attr(&mut xml, "tmdbid", item.tmdb_id.as_deref());
        push_optional_attr(&mut xml, "tvdbid", item.tvdb_id.as_deref());
        push_optional_attr(&mut xml, "anidb", item.anidb_id.as_deref());
        push_optional_attr(&mut xml, "mal", item.mal_id.as_deref());
        push_optional_attr(&mut xml, "anilist", item.anilist_id.as_deref());
        let mut seen_langs = Vec::with_capacity(item.languages.len());
        for lang in &item.languages {
            let label = newznab_language_label(lang);
            if !label.is_empty() && !seen_langs.contains(&label) {
                seen_langs.push(label);
                push_optional_attr(&mut xml, "language", Some(label));
            }
        }
        let _ = writeln!(
            xml,
            r#"      <newznab:attr name="password" value="{}" />"#,
            u8::from(item.password_present)
        );
        if let Some(season) = item.season {
            let _ = writeln!(
                xml,
                r#"      <newznab:attr name="season" value="{season}" />"#
            );
        }
        if let Some(episode) = item.episode {
            let _ = writeln!(
                xml,
                r#"      <newznab:attr name="episode" value="{episode}" />"#
            );
        }
        xml.push_str("    </item>\n");
    }

    xml.push_str("  </channel>\n</rss>");
    xml
}

fn push_optional_attr(xml: &mut String, name: &str, value: Option<&str>) {
    if let Some(v) = value
        && !v.trim().is_empty()
    {
        let _ = writeln!(
            xml,
            r#"      <newznab:attr name="{name}" value="{}" />"#,
            xml_escape(v.trim())
        );
    }
}
