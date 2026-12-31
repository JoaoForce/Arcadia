use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, types::Json};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[sqlx(type_name = "nzb_release_status_enum", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum NzbReleaseStatus {
    Pending,
    Approved,
    Rejected,
    FlaggedDuplicate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type, ToSchema)]
#[sqlx(type_name = "nzb_import_job_status_enum", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum NzbImportJobStatus {
    Queued,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbReleaseSummary {
    pub availability: Option<String>,
    #[schema(value_type = Option<String>, format = DateTime)]
    pub availability_checked_at: Option<DateTime<Utc>>,
    pub title_aliases: Vec<String>,
    pub id: i64,
    pub guid: String,
    pub title_group_id: Option<i32>,
    pub edition_group_id: Option<i32>,
    pub title_group_name: Option<String>,
    pub cover_url: Option<String>,
    pub uploaded_by_id: i32,
    pub uploaded_by_username: String,
    pub uploaded_as_anonymous: bool,
    pub status: NzbReleaseStatus,
    pub newznab_category_id: i32,
    pub release_name: String,
    pub clean_title: Option<String>,
    pub release_group: Option<String>,
    pub poster: Option<String>,
    pub primary_group: Option<String>,
    pub password_present: bool,
    pub binary_sha256_hex: String,
    pub semantic_sha256_hex: String,
    pub is_semantic_duplicate: bool,
    pub total_size_bytes: i64,
    pub file_count: i32,
    pub segment_count: i32,
    pub grab_count: i64,
    #[schema(value_type = Option<String>, format = DateTime)]
    pub earliest_posted_at: Option<DateTime<Utc>>,
    pub year: Option<i16>,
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
    pub season: Option<i16>,
    pub episode: Option<i16>,
    pub episode_end: Option<i16>,
    pub absolute_episode: Option<i16>,
    pub special_kind: Option<String>,
    pub is_batch: bool,
    pub revision: Option<i16>,
    pub proper_or_repack: bool,
    pub parse_ambiguous: bool,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub kitsu_id: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbReleaseFileRow {
    pub id: i64,
    pub position: i32,
    pub poster: String,
    #[schema(value_type = String, format = DateTime)]
    pub posted_at: DateTime<Utc>,
    pub subject: String,
    pub filename: Option<String>,
    pub segment_count: i32,
    pub total_size_bytes: i64,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbReleaseAttributeRow {
    pub id: i64,
    pub attr_name: String,
    pub attr_value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbModerationEventRow {
    pub id: i64,
    pub nzb_release_id: i64,
    pub actor_id: i32,
    pub actor_username: String,
    pub action: String,
    pub previous_status: Option<NzbReleaseStatus>,
    pub new_status: Option<NzbReleaseStatus>,
    pub reason: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NzbReleaseDetail {
    pub verified_media: NzbVerifiedMedia,
    pub release: NzbReleaseSummary,
    #[schema(value_type = serde_json::Value)]
    pub meta: Value,
    pub nfo_content: Option<String>,
    pub files: Vec<NzbReleaseFileRow>,
    pub attributes: Vec<NzbReleaseAttributeRow>,
    pub moderation_events: Vec<NzbModerationEventRow>,
}

pub struct NewNzbReleaseFile {
    pub position: i32,
    pub poster: String,
    pub posted_at: DateTime<Utc>,
    pub subject: String,
    pub filename: Option<String>,
    pub segment_count: i32,
    pub total_size_bytes: i64,
    pub groups: Vec<String>,
}

pub struct NewNzbRelease {
    pub title_group_id: Option<i32>,
    pub edition_group_id: Option<i32>,
    pub uploaded_by_id: i32,
    pub uploaded_as_anonymous: bool,
    pub upload_method: String,
    pub status: NzbReleaseStatus,
    pub newznab_category_id: i32,
    pub release_name: String,
    pub clean_title: Option<String>,
    pub release_group: Option<String>,
    pub poster: Option<String>,
    pub primary_group: Option<String>,
    pub password_present: bool,
    pub binary_sha256: [u8; 32],
    pub semantic_sha256: [u8; 32],
    pub nzb_payload_gz: Vec<u8>,
    pub total_size_bytes: i64,
    pub file_count: i32,
    pub segment_count: i32,
    pub earliest_posted_at: Option<DateTime<Utc>>,
    pub latest_posted_at: Option<DateTime<Utc>>,
    pub year: Option<i16>,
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
    pub season: Option<i16>,
    pub episode: Option<i16>,
    pub episode_end: Option<i16>,
    pub absolute_episode: Option<i16>,
    pub special_kind: Option<String>,
    pub is_batch: bool,
    pub revision: Option<i16>,
    pub proper_or_repack: bool,
    pub parse_ambiguous: bool,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub kitsu_id: Option<String>,
    pub meta: Value,
    pub nfo_content: Option<String>,
    pub files: Vec<NewNzbReleaseFile>,
    pub groups: Vec<String>,
    pub attributes: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams, ToSchema)]
pub struct SearchNzbQuery {
    pub is_batch: Option<bool>,
    pub release_group: Option<String>,
    pub needs_review: Option<bool>,
    pub q: Option<String>,
    pub category_id: Option<i32>,
    /// Optional comma-separated list of Newznab category IDs (e.g. `5040,5070`).
    pub categories: Option<String>,
    pub group: Option<String>,
    pub resolution: Option<String>,
    pub video_codec: Option<String>,
    pub dual_audio: Option<bool>,
    pub language: Option<String>,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub season: Option<i16>,
    pub episode: Option<i16>,
    pub status: Option<NzbReleaseStatus>,
    pub max_age_days: Option<i32>,
    pub title_group_id: Option<i32>,
    /// Optional comma-separated list of TitleGroup IDs (e.g. `1,2,3`).
    pub title_group_ids: Option<String>,
    pub offset: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NzbSearchResponse {
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
    pub items: Vec<NzbReleaseSummary>,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema, strum::AsRefStr)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum AvailabilityObservation {
    Available,
    Partial,
    Unavailable,
    Unknown,
}

/// Technical facts recorded by moderators, independently from imported NZB XML.
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema)]
#[serde(default, deny_unknown_fields)]
pub struct NzbVerifiedMedia {
    pub source: Option<super::edition_group::Source>,
    pub audio_codec: Vec<super::torrent::AudioCodec>,
    pub audio_channels: Vec<super::torrent::AudioChannels>,
    pub audio_bitrate_sampling: Vec<super::torrent::AudioBitrateSampling>,
    pub features: Vec<super::torrent::Features>,
    pub languages: Vec<super::torrent::Language>,
    pub subtitle_languages: Vec<super::torrent::Language>,
    pub container: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub log_score: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateNzbReleaseRequest {
    pub availability: Option<AvailabilityObservation>,
    /// When supplied, replaces the verified technical facts as a unit.
    pub verified_media: Option<NzbVerifiedMedia>,
    pub clean_title: Option<String>,
    pub newznab_category_id: Option<i32>,
    pub title_group_id: Option<i32>,
    pub edition_group_id: Option<i32>,
    pub season: Option<i16>,
    pub episode: Option<i16>,
    pub absolute_episode: Option<i16>,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub kitsu_id: Option<String>,
    pub parse_ambiguous: Option<bool>,
    #[serde(default)]
    pub clear_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ModerateNzbReleaseRequest {
    pub status: NzbReleaseStatus,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbDownloadHistoryRow {
    pub id: i64,
    pub nzb_release_id: i64,
    pub release_name: String,
    pub newznab_category_id: i32,
    pub source: String,
    #[schema(value_type = String, format = DateTime)]
    pub downloaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbImportJobRow {
    pub id: i64,
    pub created_by_id: i32,
    pub status: NzbImportJobStatus,
    pub total_items: i32,
    pub succeeded_items: i32,
    pub duplicate_items: i32,
    pub failed_items: i32,
    #[schema(value_type = serde_json::Value)]
    pub errors: Json<Value>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    #[schema(value_type = Option<String>, format = DateTime)]
    pub finished_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NzbStatsResponse {
    pub total_releases: i64,
    pub approved_releases: i64,
    pub pending_releases: i64,
    pub anime_releases: i64,
    pub total_grabs: i64,
    pub total_indexed_bytes: i64,
    pub total_files: i64,
    pub total_segments: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbIntegrationRow {
    pub id: i64,
    pub slug: String,
    pub display_name: String,
    pub kind: String,
    pub base_url: String,
    pub enabled: bool,
    pub allow_private_lan: bool,
    pub timeout_seconds: i32,
    pub max_retries: i16,
    pub secret_env_key: Option<String>,
    #[schema(value_type = serde_json::Value)]
    pub options: Json<Value>,
    pub last_health_status: Option<String>,
    pub last_health_error: Option<String>,
    #[schema(value_type = Option<String>, format = DateTime)]
    pub last_health_checked_at: Option<DateTime<Utc>>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpsertNzbIntegrationRequest {
    pub slug: String,
    pub display_name: String,
    pub kind: String,
    pub base_url: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub allow_private_lan: bool,
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: i32,
    #[serde(default = "default_max_retries")]
    pub max_retries: i16,
    pub secret_env_key: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<serde_json::Value>)]
    pub options: Option<Value>,
}

fn default_timeout_seconds() -> i32 {
    15
}

fn default_max_retries() -> i16 {
    2
}

pub struct NzbDownloadPayload {
    pub id: i64,
    pub release_name: String,
    pub nzb_payload_gz: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbPushTargetRow {
    pub id: i64,
    pub slug: String,
    pub display_name: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbAnimeWatchlistRow {
    pub id: i64,
    pub user_id: i32,
    pub anilist_id: Option<String>,
    pub title: String,
    pub status: String,
    pub watched_episodes: i32,
    pub total_episodes: Option<i32>,
    pub notify_new_releases: bool,
    pub matched_releases: i64,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpsertAnimeWatchlistRequest {
    pub title: String,
    pub anilist_id: Option<String>,
    #[serde(default = "default_watchlist_status")]
    pub status: String,
    #[serde(default)]
    pub watched_episodes: i32,
    pub total_episodes: Option<i32>,
    #[serde(default = "default_true")]
    pub notify_new_releases: bool,
}

fn default_watchlist_status() -> String {
    "watching".to_owned()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize, ToSchema)]
pub struct NzbIntegrationEvent {
    pub id: i64,
    pub display_name: String,
    pub event_type: String,
    pub succeeded: bool,
    pub http_status: Option<i16>,
    pub duration_ms: Option<i32>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbMalCatalogMatchRow {
    pub mal_id: String,
    pub title_group_id: Option<i32>,
    pub nzb_count: i64,
    pub has_dual_audio: bool,
    pub has_ptbr_subs: bool,
    pub top_source: Option<String>,
    pub top_resolution: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema)]
pub struct NzbTitleAnimeMetadataRow {
    pub title_group_id: i32,
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub format_kind: Option<String>,
    pub mal_score: Option<f64>,
    pub anidb_score: Option<f64>,
    pub studio_name: Option<String>,
    pub total_episodes: Option<i32>,
    pub aired_episodes: Option<i32>,
    pub primary_season: Option<i16>,
    #[schema(value_type = serde_json::Value)]
    pub season_episode_counts: Json<Value>,
    #[schema(value_type = serde_json::Value)]
    pub episode_titles: Json<Value>,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct UpsertNzbTitleAnimeMetadata {
    pub title_group_id: i32,
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
    pub format_kind: Option<String>,
    pub mal_score: Option<f64>,
    pub anidb_score: Option<f64>,
    pub studio_name: Option<String>,
    pub total_episodes: Option<i32>,
    pub aired_episodes: Option<i32>,
    pub primary_season: Option<i16>,
    pub season_episode_counts: Value,
    pub episode_titles: Value,
}

#[derive(Debug, Clone, FromRow)]
pub struct NzbCompletenessReleaseRow {
    pub id: i64,
    pub title_group_id: Option<i32>,
    pub release_name: String,
    pub season: Option<i16>,
    pub episode: Option<i16>,
    pub episode_end: Option<i16>,
    pub absolute_episode: Option<i16>,
    pub special_kind: Option<String>,
    pub is_batch: bool,
    pub file_count: i32,
}

#[derive(Debug, Clone, FromRow)]
pub struct NzbBatchFileSubjectRow {
    pub nzb_release_id: i64,
    pub subject: String,
    pub filename: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct NzbSiblingSeasonRow {
    pub title_group_id: i32,
    pub title: String,
    pub primary_season: Option<i16>,
}

#[derive(Debug, Clone, FromRow)]
pub struct NzbEpisodicCatalogTitleRow {
    pub title_group_id: i32,
    pub title: String,
    pub cover_url: Option<String>,
    pub year: Option<i32>,
    pub content_type: super::title_group::ContentType,
    pub format_kind: Option<String>,
    pub total_episodes: Option<i32>,
    pub aired_episodes: Option<i32>,
    pub primary_season: Option<i16>,
    pub season_episode_counts: Option<Json<Value>>,
    pub nzb_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EpisodeCompletenessSlot {
    pub episode_number: i32,
    pub raw_episode_number: Option<i32>,
    pub title: Option<String>,
    pub state: String,
    pub release_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SeasonCompletenessRow {
    pub season_number: i16,
    pub name: Option<String>,
    pub status: String,
    pub has_season_pack: bool,
    pub covered_count: u32,
    pub individual_count: u32,
    pub pack_only_count: u32,
    pub expected_count: u32,
    pub hidden_count: u32,
    pub truncated: bool,
    pub episodes: Vec<EpisodeCompletenessSlot>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TitleSiblingSeasonLink {
    pub title_group_id: i32,
    pub season_number: i16,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TitleCompletenessResponse {
    pub title_group_id: i32,
    pub is_episodic: bool,
    pub total_loaded_releases: usize,
    pub covered_episodes: u32,
    pub expected_episodes: u32,
    pub completion_percent: u8,
    pub has_absolute_numbering: bool,
    pub count_source: String,
    pub season_division_note: Option<String>,
    pub sibling_seasons: Vec<TitleSiblingSeasonLink>,
    pub seasons: Vec<SeasonCompletenessRow>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams, ToSchema)]
pub struct NzbCatalogGapsQuery {
    pub offset: Option<u32>,
    /// Filter: `all` (default), `missing_episode`, or `pack_only`.
    pub kind: Option<String>,
    pub q: Option<String>,
    /// Maximum items returned (`1..=100`, default `48`).
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NzbCatalogGapItem {
    pub title_group_id: i32,
    pub title: String,
    pub cover_url: Option<String>,
    pub year: Option<i32>,
    pub format_kind: String,
    pub nzb_count: i64,
    pub covered_episodes: u32,
    pub individual_episodes: u32,
    pub expected_episodes: u32,
    pub missing_episodes: u32,
    pub completion_percent: u8,
    pub has_season_pack: bool,
    pub status: String,
    pub sample_missing_codes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NzbCatalogGapsResponse {
    pub total_incomplete: usize,
    pub items: Vec<NzbCatalogGapItem>,
}

#[derive(Debug, Clone, FromRow)]
pub struct NzbReconcileCandidateRow {
    pub id: i64,
    pub release_name: String,
    pub clean_title: Option<String>,
    pub title_group_id: Option<i32>,
    pub newznab_category_id: i32,
    pub season: Option<i16>,
    pub episode: Option<i16>,
    pub anidb_id: Option<String>,
    pub anilist_id: Option<String>,
    pub mal_id: Option<String>,
    pub tvdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub imdb_id: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub struct NzbTitleGroupReconcileRow {
    pub id: i32,
    pub name: String,
    pub name_aliases: Vec<String>,
    pub external_links: Vec<String>,
    pub has_affiliated_artists: bool,
}
