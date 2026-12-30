pub mod model;
pub mod newznab_xml;
pub mod parser;
pub mod release_name;

pub use model::{
    NZB_NAMESPACE, NzbDigest, NzbFile, NzbLimits, NzbSegment, ParsedNzb, bytes_to_hex,
    sanitize_download_filename,
};
pub use newznab_xml::{
    CAT_AUDIO, CAT_AUDIO_LOSSLESS, CAT_BOOKS, CAT_BOOKS_COMICS, CAT_BOOKS_EBOOK, CAT_MOVIES,
    CAT_MOVIES_HD, CAT_MOVIES_UHD, CAT_OTHER, CAT_PC, CAT_TV, CAT_TV_ANIME, CAT_TV_HD, CAT_TV_UHD,
    ERR_ACCOUNT_SUSPENDED, ERR_INCORRECT_CREDENTIALS, ERR_INCORRECT_PARAMETER,
    ERR_INSUFFICIENT_PRIVILEGES, ERR_MISSING_PARAMETER, ERR_NO_SUCH_FUNCTION, ERR_NO_SUCH_ITEM,
    ERR_REQUEST_LIMIT_REACHED, NewznabItem, build_caps_xml, build_error_xml, build_rss_xml,
    category_name, newznab_language_label, xml_escape,
};
pub use parser::{compress_nzb_gzip, decompress_nzb_if_gzip, parse_nzb, parse_nzb_xml};
pub use release_name::{
    ParsedReleaseName, SpecialKind, fold_styled_unicode, is_valid_title_alias,
    nfo_indicates_ptbr_audio, normalize_anime_lookup_key, parse_release_name,
};

#[derive(Debug, thiserror::Error)]
pub enum NzbError {
    #[error("NZB input is empty")]
    EmptyInput,

    #[error("NZB raw input exceeds max_input_bytes ({limit})")]
    InputTooLarge { limit: usize },

    #[error("gzip-compressed NZB uploads are disabled")]
    GzipNotAllowed,

    #[error("NZB uncompressed payload exceeds max_uncompressed_bytes ({limit})")]
    UncompressedTooLarge { limit: usize },

    #[error("invalid gzip payload: {0}")]
    InvalidGzip(String),

    #[error("NZB is not valid UTF-8: {0}")]
    InvalidUtf8(String),

    #[error("unsafe XML declaration rejected: {0}")]
    UnsafeXmlDeclaration(String),

    #[error("malformed NZB XML: {0}")]
    MalformedXml(String),

    #[error("XML nesting depth exceeds limit ({limit})")]
    XmlDepthExceeded { limit: usize },

    #[error("missing required <nzb> root element")]
    MissingRootElement,

    #[error("NZB contains no <file> entries")]
    NoFiles,

    #[error("NZB <file> has no <segment> entries")]
    FileWithoutSegments,

    #[error("NZB file count exceeds limit ({limit})")]
    TooManyFiles { limit: usize },

    #[error("NZB segment count exceeds limit ({limit})")]
    TooManySegments { limit: usize },

    #[error("NZB group count per file exceeds limit ({limit})")]
    TooManyGroups { limit: usize },

    #[error("NZB metadata entry count exceeds limit ({limit})")]
    TooManyMetaEntries { limit: usize },

    #[error("NZB string field exceeds max_string_bytes ({limit})")]
    StringTooLong { limit: usize },

    #[error("integer overflow while summing NZB segment bytes")]
    ByteSizeOverflow,

    #[error("invalid numeric attribute '{name}': {value}")]
    InvalidNumber { name: &'static str, value: String },

    #[error("missing required attribute '{name}' on <{element}>")]
    MissingAttribute {
        element: &'static str,
        name: &'static str,
    },
}
