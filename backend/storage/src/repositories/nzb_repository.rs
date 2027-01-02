use crate::{
    connection_pool::ConnectionPool,
    models::{
        nzb::{
            NewNzbRelease, NzbAnimeWatchlistRow, NzbDownloadHistoryRow, NzbDownloadPayload,
            NzbImportJobRow, NzbImportJobStatus, NzbIntegrationEvent, NzbIntegrationRow,
            NzbMalCatalogMatchRow, NzbModerationEventRow, NzbPushTargetRow,
            NzbReconcileCandidateRow, NzbReleaseAttributeRow, NzbReleaseDetail, NzbReleaseFileRow,
            NzbReleaseStatus, NzbReleaseSummary, NzbSearchResponse, NzbStatsResponse,
            NzbTitleAnimeMetadataRow, NzbTitleGroupReconcileRow, NzbVerifiedMedia, SearchNzbQuery,
            UpdateNzbReleaseRequest, UpsertAnimeWatchlistRequest, UpsertNzbIntegrationRequest,
            UpsertNzbTitleAnimeMetadata,
        },
        user::APIKeyScope,
    },
};
use arcadia_common::error::{Error, Result};
use chrono::Utc;
use serde_json::Value;
use sha2::{Digest, Sha256};

fn hash_api_key(secret: &str) -> [u8; 32] {
    Sha256::digest(secret.as_bytes()).into()
}

fn collect_category_filters(
    category_id: Option<i32>,
    categories: Option<&str>,
) -> (Option<Vec<i32>>, Option<Vec<i32>>) {
    let mut exact = Vec::new();
    let mut parents = Vec::new();
    let mut push_cat = |cat_id: i32| {
        if cat_id <= 0 || exact.len() >= 32 {
            return;
        }
        if cat_id % 1000 == 0 && !parents.contains(&cat_id) {
            parents.push(cat_id);
        }
        if !exact.contains(&cat_id) {
            exact.push(cat_id);
        }
    };
    if let Some(cat_id) = category_id {
        push_cat(cat_id);
    }
    if let Some(raw) = categories {
        for part in raw.split(',') {
            if let Ok(cat_id) = part.trim().parse::<i32>() {
                push_cat(cat_id);
            }
        }
    }
    if exact.is_empty() {
        (None, None)
    } else {
        (Some(exact), Some(parents))
    }
}

impl ConnectionPool {
    /// Looks up a user + API key id + scopes for Newznab `apikey` query authentication.
    pub async fn find_api_key_auth_for_newznab(
        &self,
        api_key: &str,
    ) -> Result<(i32, i64, Vec<APIKeyScope>)> {
        let value_hash = hash_api_key(api_key);
        let row = sqlx::query!(
            r#"
            WITH usable_api_key AS (
                SELECT api_keys.id, api_keys.user_id, api_keys.scopes, api_keys.last_used_at
                FROM api_keys
                JOIN users ON users.id = api_keys.user_id
                WHERE api_keys.value_hash = $1 AND users.banned = FALSE
            ), mark_as_used AS (
                UPDATE api_keys SET last_used_at = NOW()
                WHERE id = (
                    SELECT id FROM usable_api_key
                    WHERE last_used_at IS NULL OR last_used_at < NOW() - INTERVAL '1 minute'
                )
            )
            SELECT
                id AS "id!",
                user_id AS "user_id!",
                scopes AS "scopes!: Vec<APIKeyScope>"
            FROM usable_api_key
            "#,
            &value_hash[..]
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::InvalidAPIKeyOrBanned)?;

        Ok((row.user_id, row.id, row.scopes))
    }

    /// Inserts an NZB release, its files, normalized newsgroups, and attributes atomically.
    pub async fn create_nzb_release(&self, input: &NewNzbRelease) -> Result<NzbReleaseSummary> {
        let mut tx = self.pool.begin().await?;

        let binary_dup = sqlx::query_scalar!(
            r#"
            SELECT id FROM nzb_releases
            WHERE binary_sha256 = $1 AND deleted_at IS NULL
            LIMIT 1
            "#,
            &input.binary_sha256[..]
        )
        .fetch_optional(&mut *tx)
        .await?;

        if let Some(existing_id) = binary_dup {
            return Err(Error::NzbDuplicateBinary(existing_id));
        }

        let is_semantic_duplicate = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM nzb_releases
                WHERE semantic_sha256 = $1 AND deleted_at IS NULL
            )
            "#,
            &input.semantic_sha256[..]
        )
        .fetch_one(&mut *tx)
        .await?
        .unwrap_or(false);

        let (resolved_tg_id, resolved_eg_id) = Self::resolve_title_and_edition_tx(
            &mut tx,
            input.title_group_id,
            input.edition_group_id,
        )
        .await?;

        let inserted_id = sqlx::query_scalar!(
            r#"
            INSERT INTO nzb_releases (
                title_group_id, edition_group_id, uploaded_by_id, uploaded_as_anonymous,
                upload_method, status, newznab_category_id, release_name, clean_title,
                release_group, poster, primary_group, password_present,
                binary_sha256, semantic_sha256, is_semantic_duplicate, nzb_payload_gz,
                total_size_bytes, file_count, segment_count,
                earliest_posted_at, latest_posted_at,
                year, resolution, video_codec, bit_depth, source,
                dynamic_range, audio_codecs, dual_audio, multi_audio,
                languages, subtitle_languages,
                season, episode, episode_end, absolute_episode,
                special_kind, is_batch, revision, proper_or_repack, parse_ambiguous,
                imdb_id, tmdb_id, tvdb_id, anidb_id, anilist_id, mal_id, kitsu_id, meta, nfo_content
            )
            VALUES (
                $1, $2, $3, $4,
                $5, $6, $7, $8, $9,
                $10, $11, $12, $13,
                $14, $15, $16, $17,
                $18, $19, $20,
                $21, $22,
                $23, $24, $25, $26, $27,
                $28, $29, $30, $31,
                $32, $33,
                $34, $35, $36, $37,
                $38, $39, $40, $41, $42,
                $43, $44, $45, $46, $47, $48, $49, $50, $51
            )
            RETURNING id
            "#,
            resolved_tg_id,
            resolved_eg_id,
            input.uploaded_by_id,
            input.uploaded_as_anonymous,
            input.upload_method,
            input.status as NzbReleaseStatus,
            input.newznab_category_id,
            input.release_name,
            input.clean_title,
            input.release_group,
            input.poster,
            input.primary_group,
            input.password_present,
            &input.binary_sha256[..],
            &input.semantic_sha256[..],
            is_semantic_duplicate,
            &input.nzb_payload_gz[..],
            input.total_size_bytes,
            input.file_count,
            input.segment_count,
            input.earliest_posted_at,
            input.latest_posted_at,
            input.year,
            input.resolution,
            input.video_codec,
            input.bit_depth,
            input.source,
            &input.dynamic_range,
            &input.audio_codecs,
            input.dual_audio,
            input.multi_audio,
            &input.languages,
            &input.subtitle_languages,
            input.season,
            input.episode,
            input.episode_end,
            input.absolute_episode,
            input.special_kind,
            input.is_batch,
            input.revision,
            input.proper_or_repack,
            input.parse_ambiguous,
            input.imdb_id,
            input.tmdb_id,
            input.tvdb_id,
            input.anidb_id,
            input.anilist_id,
            input.mal_id,
            input.kitsu_id,
            &input.meta,
            input.nfo_content.as_deref(),
        )
        .fetch_one(&mut *tx)
        .await;

        let inserted_id = match inserted_id {
            Ok(id) => id,
            Err(sqlx::Error::Database(db_err))
                if db_err.code().as_deref() == Some("23505")
                    && db_err.constraint() == Some("nzb_releases_active_binary_sha256_idx") =>
            {
                drop(tx);
                let existing_id = sqlx::query_scalar!(
                    r#"
                    SELECT id FROM nzb_releases
                    WHERE binary_sha256 = $1 AND deleted_at IS NULL
                    LIMIT 1
                    "#,
                    &input.binary_sha256[..]
                )
                .fetch_optional(&self.pool)
                .await?
                .unwrap_or(0);
                return Err(Error::NzbDuplicateBinary(existing_id));
            }
            Err(err) => return Err(err.into()),
        };

        if !input.files.is_empty() {
            let positions: Vec<i32> = input.files.iter().map(|f| f.position).collect();
            let posters: Vec<&str> = input.files.iter().map(|f| f.poster.as_str()).collect();
            let posted_ats: Vec<chrono::DateTime<chrono::Utc>> =
                input.files.iter().map(|f| f.posted_at).collect();
            let subjects: Vec<&str> = input.files.iter().map(|f| f.subject.as_str()).collect();
            let filenames: Vec<Option<&str>> =
                input.files.iter().map(|f| f.filename.as_deref()).collect();
            let seg_counts: Vec<i32> = input.files.iter().map(|f| f.segment_count).collect();
            let sizes: Vec<i64> = input.files.iter().map(|f| f.total_size_bytes).collect();
            let groups_json: Vec<Value> = input
                .files
                .iter()
                .map(|f| serde_json::json!(f.groups))
                .collect();

            sqlx::query!(
                r#"
                INSERT INTO nzb_release_files (
                    nzb_release_id, position, poster, posted_at, subject,
                    filename, segment_count, total_size_bytes, groups
                )
                SELECT
                    $1, u.position, u.poster, u.posted_at, u.subject,
                    u.filename, u.segment_count, u.total_size_bytes,
                    ARRAY(SELECT jsonb_array_elements_text(u.groups_json))
                FROM UNNEST(
                    $2::INT[],
                    $3::TEXT[],
                    $4::TIMESTAMPTZ[],
                    $5::TEXT[],
                    $6::TEXT[],
                    $7::INT[],
                    $8::BIGINT[],
                    $9::JSONB[]
                ) AS u(position, poster, posted_at, subject, filename, segment_count, total_size_bytes, groups_json)
                "#,
                inserted_id,
                &positions,
                &posters as &[&str],
                &posted_ats,
                &subjects as &[&str],
                &filenames as &[Option<&str>],
                &seg_counts,
                &sizes,
                &groups_json,
            )
            .execute(&mut *tx)
            .await?;
        }

        if !input.groups.is_empty() {
            let group_ids: Vec<i64> = sqlx::query_scalar!(
                r#"
                INSERT INTO nzb_newsgroups (name)
                SELECT DISTINCT g FROM UNNEST($1::TEXT[]) AS g
                ON CONFLICT (name) DO UPDATE SET name = EXCLUDED.name
                RETURNING id
                "#,
                &input.groups,
            )
            .fetch_all(&mut *tx)
            .await?;

            sqlx::query!(
                r#"
                INSERT INTO nzb_release_newsgroups (nzb_release_id, newsgroup_id)
                SELECT $1, gid FROM UNNEST($2::BIGINT[]) AS gid
                ON CONFLICT DO NOTHING
                "#,
                inserted_id,
                &group_ids,
            )
            .execute(&mut *tx)
            .await?;
        }

        if !input.attributes.is_empty() {
            let attr_names: Vec<&str> = input.attributes.iter().map(|(k, _)| k.as_str()).collect();
            let attr_values: Vec<&str> = input.attributes.iter().map(|(_, v)| v.as_str()).collect();
            sqlx::query!(
                r#"
                INSERT INTO nzb_release_attributes (nzb_release_id, attr_name, attr_value)
                SELECT $1, k, v FROM UNNEST($2::TEXT[], $3::TEXT[]) AS u(k, v)
                "#,
                inserted_id,
                &attr_names as &[&str],
                &attr_values as &[&str],
            )
            .execute(&mut *tx)
            .await?;
        }

        let summary = self
            .fetch_nzb_summary_tx(&mut tx, inserted_id)
            .await?
            .ok_or(Error::NzbNotFound)?;

        tx.commit().await?;
        Ok(summary)
    }

    async fn fetch_nzb_summary_tx(
        &self,
        conn: &mut sqlx::PgConnection,
        id: i64,
    ) -> Result<Option<NzbReleaseSummary>> {
        let row = sqlx::query_as!(
            NzbReleaseSummary,
            r#"
            SELECT
                r.id,
                r.guid::TEXT AS "guid!",
                r.title_group_id,
                r.edition_group_id,
                tg.name AS "title_group_name?",
                NULLIF(tg.covers[1], '') AS "cover_url?",
                CASE WHEN r.uploaded_as_anonymous THEN 0 ELSE r.uploaded_by_id END AS "uploaded_by_id!",
                CASE WHEN r.uploaded_as_anonymous THEN 'anonymous' ELSE u.username END AS "uploaded_by_username!",
                r.uploaded_as_anonymous,
                r.status AS "status: NzbReleaseStatus",
                r.newznab_category_id,
                r.release_name,
                r.clean_title,
                r.release_group,
                r.poster,
                r.primary_group,
                r.password_present,
                encode(r.binary_sha256, 'hex') AS "binary_sha256_hex!",
                encode(r.semantic_sha256, 'hex') AS "semantic_sha256_hex!",
                r.is_semantic_duplicate,
                r.total_size_bytes,
                r.file_count,
                r.segment_count,
                r.grab_count,
                r.earliest_posted_at,
                r.year,
                r.resolution,
                r.video_codec,
                r.bit_depth,
                r.source,
                r.dynamic_range,
                r.audio_codecs,
                r.dual_audio,
                r.multi_audio,
                r.languages,
                r.subtitle_languages,
                r.season,
                r.episode,
                r.episode_end,
                r.absolute_episode,
                r.special_kind,
                r.is_batch,
                r.revision,
                r.proper_or_repack,
                r.parse_ambiguous,
                r.imdb_id,
                r.tmdb_id,
                r.tvdb_id,
                r.anidb_id,
                r.anilist_id,
                r.mal_id,
                r.kitsu_id,
                r.created_at,
                r.availability, r.availability_checked_at,
                COALESCE(tg.name_aliases, ARRAY[]::text[]) AS "title_aliases!",
                r.updated_at
            FROM nzb_releases r
            JOIN users u ON u.id = r.uploaded_by_id
            LEFT JOIN title_groups tg ON tg.id = r.title_group_id
            WHERE r.id = $1 AND r.deleted_at IS NULL
            "#,
            id
        )
        .fetch_optional(conn)
        .await?;

        Ok(row)
    }

    pub async fn get_nzb_release_detail(&self, id: i64) -> Result<NzbReleaseDetail> {
        let mut conn = self.pool.acquire().await?;
        let release = self
            .fetch_nzb_summary_tx(&mut conn, id)
            .await?
            .ok_or(Error::NzbNotFound)?;

        let row = sqlx::query!(
            r#"SELECT meta, nfo_content, verified_media AS "verified_media!: sqlx::types::Json<NzbVerifiedMedia>" FROM nzb_releases WHERE id = $1 AND deleted_at IS NULL"#,
            id
        )
        .fetch_one(&mut *conn)
        .await?;
        let meta = row.meta;
        let nfo_content = row.nfo_content;

        let files = sqlx::query_as!(
            NzbReleaseFileRow,
            r#"
            SELECT id, position, poster, posted_at, subject, filename,
                   segment_count, total_size_bytes, groups
            FROM nzb_release_files
            WHERE nzb_release_id = $1
            ORDER BY position ASC
            "#,
            id
        )
        .fetch_all(&mut *conn)
        .await?;

        let attributes = sqlx::query_as!(
            NzbReleaseAttributeRow,
            r#"
            SELECT id, attr_name, attr_value
            FROM nzb_release_attributes
            WHERE nzb_release_id = $1
            ORDER BY attr_name ASC, id ASC
            "#,
            id
        )
        .fetch_all(&mut *conn)
        .await?;

        let moderation_events = sqlx::query_as!(
            NzbModerationEventRow,
            r#"
            SELECT
                e.id, e.nzb_release_id, e.actor_id,
                u.username AS actor_username,
                e.action,
                e.previous_status AS "previous_status: NzbReleaseStatus",
                e.new_status AS "new_status: NzbReleaseStatus",
                e.reason, e.created_at
            FROM nzb_moderation_events e
            JOIN users u ON u.id = e.actor_id
            WHERE e.nzb_release_id = $1
            ORDER BY e.created_at DESC
            "#,
            id
        )
        .fetch_all(&mut *conn)
        .await?;

        Ok(NzbReleaseDetail {
            verified_media: row.verified_media.0,
            release,
            meta,
            nfo_content,
            files,
            attributes,
            moderation_events,
        })
    }

    pub async fn get_nzb_summary_for_newznab(&self, id: i64) -> Result<Option<NzbReleaseSummary>> {
        let mut conn = self.pool.acquire().await?;
        let summary = self.fetch_nzb_summary_tx(&mut conn, id).await?;
        Ok(summary.filter(|s| s.status == NzbReleaseStatus::Approved))
    }

    pub async fn get_nzb_nfo_for_newznab(&self, id: i64) -> Result<Option<String>> {
        let nfo = sqlx::query_scalar!(
            r#"
            SELECT nfo_content
            FROM nzb_releases
            WHERE id = $1 AND deleted_at IS NULL AND status = 'approved'
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?
        .flatten();
        Ok(nfo)
    }

    /// Searches active NZB releases using PostgreSQL FTS + `pg_trgm` substring similarity.
    pub async fn search_nzb_releases(
        &self,
        query: &SearchNzbQuery,
        default_limit: i64,
        max_limit: i64,
    ) -> Result<NzbSearchResponse> {
        let limit = query.limit.unwrap_or(default_limit).clamp(1, max_limit);
        let offset = query.offset.unwrap_or(0).max(0);
        let q = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty());
        let like_pattern = q.map(|text| {
            let escaped = text
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            format!("%{escaped}%")
        });
        let (exact_cats, parent_cats) =
            collect_category_filters(query.category_id, query.categories.as_deref());
        let group = query
            .group
            .as_deref()
            .map(|g| g.trim().to_ascii_lowercase())
            .filter(|g| !g.is_empty());
        let resolution = query
            .resolution
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let video_codec = query
            .video_codec
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let language = query
            .language
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let raw_imdb = query
            .imdb_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let imdb_id = raw_imdb
            .map(|s| s.trim_start_matches(['t', 'T']))
            .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()));
        if raw_imdb.is_some() && imdb_id.is_none() {
            return Ok(NzbSearchResponse {
                total: 0,
                offset,
                limit,
                items: Vec::new(),
            });
        }
        let max_age_days = query.max_age_days.filter(|&d| d > 0).map(|d| d.min(36_500));
        let raw_tg_ids = query
            .title_group_ids
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let title_group_ids: Option<Vec<i32>> = raw_tg_ids
            .map(|raw| {
                raw.split(',')
                    .filter_map(|part| part.trim().parse::<i32>().ok())
                    .filter(|&id| id > 0)
                    .take(100)
                    .collect::<Vec<i32>>()
            })
            .filter(|v| !v.is_empty());
        if raw_tg_ids.is_some() && title_group_ids.is_none() {
            return Ok(NzbSearchResponse {
                total: 0,
                offset,
                limit,
                items: Vec::new(),
            });
        }
        let status = query.status;

        let total = sqlx::query_scalar!(
            r#"
            SELECT COUNT(*)::BIGINT AS "total!"
            FROM nzb_releases r
            LEFT JOIN nzb_title_matches($2) m ON m.title_id = r.title_group_id
            WHERE r.deleted_at IS NULL
              AND ($1::nzb_release_status_enum IS NULL OR r.status = $1)
              AND ($2::TEXT IS NULL OR (
                    m.title_id IS NOT NULL OR r.search_vector @@ plainto_tsquery('simple', $2)
                    OR r.release_name ILIKE $3 ESCAPE '\'
                    OR COALESCE(r.clean_title, '') ILIKE $3 ESCAPE '\'
              ))
              AND ($4::INT[] IS NULL OR r.newznab_category_id = ANY($4) OR ((r.newznab_category_id / 1000) * 1000) = ANY($5))
              AND ($6::TEXT IS NULL OR LOWER(COALESCE(r.primary_group, '')) = $6)
              AND ($7::TEXT IS NULL OR LOWER(COALESCE(r.resolution, '')) = LOWER($7))
              AND ($8::TEXT IS NULL OR LOWER(r.video_codec) = LOWER($8)
                   OR (LOWER($8) IN ('h.265','hevc') AND LOWER(r.video_codec) IN ('h.265','hevc'))
                   OR (LOWER($8) IN ('h.264','avc') AND LOWER(r.video_codec) IN ('h.264','avc')))
              AND ($9::BOOL IS NULL OR r.dual_audio = $9)
              AND ($10::TEXT IS NULL OR $10 = ANY(r.languages) OR $10 = ANY(r.subtitle_languages))
              AND ($11::TEXT IS NULL OR LTRIM(LOWER(COALESCE(r.imdb_id, '')), 't') = LOWER($11))
              AND ($12::TEXT IS NULL OR r.tmdb_id = $12)
              AND ($13::TEXT IS NULL OR r.tvdb_id = $13)
              AND ($14::TEXT IS NULL OR r.anilist_id = $14)
              AND ($15::TEXT IS NULL OR r.mal_id = $15)
              AND ($16::SMALLINT IS NULL OR r.season = $16)
              AND ($17::SMALLINT IS NULL OR r.episode = $17 OR r.absolute_episode = $17 OR (r.is_batch = TRUE AND r.episode IS NULL))
              AND ($18::INT IS NULL OR r.created_at >= NOW() - make_interval(days => $18))
              AND ($19::INT IS NULL OR r.title_group_id = $19)
              AND ($20::INT[] IS NULL OR r.title_group_id = ANY($20))
              AND ($21::bool IS NULL OR r.is_batch = $21)
              AND ($22::text IS NULL OR lower(r.release_group) = lower($22))
              AND ($23::bool IS NOT TRUE OR r.parse_ambiguous OR r.is_semantic_duplicate
                   OR r.title_group_id IS NULL OR r.edition_group_id IS NULL
                   OR r.availability IN ('partial', 'unavailable')
                   OR (r.segment_count = 1 AND r.total_size_bytes > 1000000000))
              AND ($24::TEXT IS NULL OR r.anidb_id = $24)
            "#,
            status as Option<NzbReleaseStatus>,
            q,
            like_pattern,
            exact_cats.as_deref(),
            parent_cats.as_deref(),
            group,
            resolution,
            video_codec,
            query.dual_audio,
            language,
            imdb_id,
            query.tmdb_id.as_deref(),
            query.tvdb_id.as_deref(),
            query.anilist_id.as_deref(),
            query.mal_id.as_deref(),
            query.season,
            query.episode,
            max_age_days,
            query.title_group_id,
            title_group_ids.as_deref(),
            query.is_batch,
            query.release_group.as_deref().map(str::trim).filter(|v| !v.is_empty()),
            query.needs_review,
            query.anidb_id.as_deref().map(str::trim).filter(|v| !v.is_empty()),
        )
        .fetch_one(&self.pool)
        .await?;

        let items = sqlx::query_as!(
            NzbReleaseSummary,
            r#"
            SELECT
                r.id,
                r.guid::TEXT AS "guid!",
                r.title_group_id,
                r.edition_group_id,
                tg.name AS "title_group_name?",
                NULLIF(tg.covers[1], '') AS "cover_url?",
                CASE WHEN r.uploaded_as_anonymous THEN 0 ELSE r.uploaded_by_id END AS "uploaded_by_id!",
                CASE WHEN r.uploaded_as_anonymous THEN 'anonymous' ELSE u.username END AS "uploaded_by_username!",
                r.uploaded_as_anonymous,
                r.status AS "status: NzbReleaseStatus",
                r.newznab_category_id,
                r.release_name,
                r.clean_title,
                r.release_group,
                r.poster,
                r.primary_group,
                r.password_present,
                encode(r.binary_sha256, 'hex') AS "binary_sha256_hex!",
                encode(r.semantic_sha256, 'hex') AS "semantic_sha256_hex!",
                r.is_semantic_duplicate,
                r.total_size_bytes,
                r.file_count,
                r.segment_count,
                r.grab_count,
                r.earliest_posted_at,
                r.year,
                r.resolution,
                r.video_codec,
                r.bit_depth,
                r.source,
                r.dynamic_range,
                r.audio_codecs,
                r.dual_audio,
                r.multi_audio,
                r.languages,
                r.subtitle_languages,
                r.season,
                r.episode,
                r.episode_end,
                r.absolute_episode,
                r.special_kind,
                r.is_batch,
                r.revision,
                r.proper_or_repack,
                r.parse_ambiguous,
                r.imdb_id,
                r.tmdb_id,
                r.tvdb_id,
                r.anidb_id,
                r.anilist_id,
                r.mal_id,
                r.kitsu_id,
                r.created_at,
                r.availability, r.availability_checked_at,
                COALESCE(tg.name_aliases, ARRAY[]::text[]) AS "title_aliases!",
                r.updated_at
            FROM nzb_releases r
            JOIN users u ON u.id = r.uploaded_by_id
            LEFT JOIN title_groups tg ON tg.id = r.title_group_id
            LEFT JOIN nzb_title_matches($2) m ON m.title_id = r.title_group_id
            WHERE r.deleted_at IS NULL
              AND ($1::nzb_release_status_enum IS NULL OR r.status = $1)
              AND ($2::TEXT IS NULL OR (
                    m.title_id IS NOT NULL OR r.search_vector @@ plainto_tsquery('simple', $2)
                    OR r.release_name ILIKE $3 ESCAPE '\'
                    OR COALESCE(r.clean_title, '') ILIKE $3 ESCAPE '\'
              ))
              AND ($4::INT[] IS NULL OR r.newznab_category_id = ANY($4) OR ((r.newznab_category_id / 1000) * 1000) = ANY($5))
              AND ($6::TEXT IS NULL OR LOWER(COALESCE(r.primary_group, '')) = $6)
              AND ($7::TEXT IS NULL OR LOWER(COALESCE(r.resolution, '')) = LOWER($7))
              AND ($8::TEXT IS NULL OR LOWER(r.video_codec) = LOWER($8)
                   OR (LOWER($8) IN ('h.265','hevc') AND LOWER(r.video_codec) IN ('h.265','hevc'))
                   OR (LOWER($8) IN ('h.264','avc') AND LOWER(r.video_codec) IN ('h.264','avc')))
              AND ($9::BOOL IS NULL OR r.dual_audio = $9)
              AND ($10::TEXT IS NULL OR $10 = ANY(r.languages) OR $10 = ANY(r.subtitle_languages))
              AND ($11::TEXT IS NULL OR LTRIM(LOWER(COALESCE(r.imdb_id, '')), 't') = LOWER($11))
              AND ($12::TEXT IS NULL OR r.tmdb_id = $12)
              AND ($13::TEXT IS NULL OR r.tvdb_id = $13)
              AND ($14::TEXT IS NULL OR r.anilist_id = $14)
              AND ($15::TEXT IS NULL OR r.mal_id = $15)
              AND ($16::SMALLINT IS NULL OR r.season = $16)
              AND ($17::SMALLINT IS NULL OR r.episode = $17 OR r.absolute_episode = $17 OR (r.is_batch = TRUE AND r.episode IS NULL))
              AND ($18::INT IS NULL OR r.created_at >= NOW() - make_interval(days => $18))
              AND ($19::INT IS NULL OR r.title_group_id = $19)
              AND ($20::INT[] IS NULL OR r.title_group_id = ANY($20))
              AND ($21::bool IS NULL OR r.is_batch = $21)
              AND ($22::text IS NULL OR lower(r.release_group) = lower($22))
              AND ($23::bool IS NOT TRUE OR r.parse_ambiguous OR r.is_semantic_duplicate
                   OR r.title_group_id IS NULL OR r.edition_group_id IS NULL
                   OR r.availability IN ('partial', 'unavailable')
                   OR (r.segment_count = 1 AND r.total_size_bytes > 1000000000))
              AND ($24::TEXT IS NULL OR r.anidb_id = $24)
            ORDER BY CASE WHEN $2 IS NULL THEN 0
                          WHEN lower(r.release_name) = lower($2) OR lower(r.clean_title) = lower($2) THEN 4
                          WHEN m.relevance = 3 THEN 3
                          WHEN r.search_vector @@ plainto_tsquery('simple', $2) THEN 2
                          ELSE COALESCE(m.relevance, 1) END DESC,
                     CASE WHEN $17 IS NOT NULL THEN r.is_batch END,
                     r.created_at DESC, r.id DESC
            LIMIT $25 OFFSET $26
            "#,
            status as Option<NzbReleaseStatus>,
            q,
            like_pattern,
            exact_cats.as_deref(),
            parent_cats.as_deref(),
            group,
            resolution,
            video_codec,
            query.dual_audio,
            language,
            imdb_id,
            query.tmdb_id.as_deref(),
            query.tvdb_id.as_deref(),
            query.anilist_id.as_deref(),
            query.mal_id.as_deref(),
            query.season,
            query.episode,
            max_age_days,
            query.title_group_id,
            title_group_ids.as_deref(),
            query.is_batch,
            query.release_group.as_deref().map(str::trim).filter(|v| !v.is_empty()),
            query.needs_review,
            query.anidb_id.as_deref().map(str::trim).filter(|v| !v.is_empty()),
            limit,
            offset,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(NzbSearchResponse {
            total,
            offset,
            limit,
            items,
        })
    }

    pub async fn get_nzb_uploader_id(&self, id: i64) -> Result<Option<i32>> {
        let row = sqlx::query_scalar!(
            r#"SELECT uploaded_by_id FROM nzb_releases WHERE id = $1 AND deleted_at IS NULL"#,
            id
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Atomically awards `NzbUploadReward` at most once per release across concurrent moderation calls.
    pub async fn award_nzb_upload_reward_once(
        &self,
        user_id: i32,
        release_id: i64,
        amount: i64,
        details: &str,
    ) -> Result<bool> {
        let mut tx = self.pool.begin().await?;
        let lock_key = i32::try_from(release_id & 0x7fff_ffff).unwrap_or(0);
        sqlx::query!(
            r#"SELECT pg_advisory_xact_lock(hashtext('nzb_upload_reward'), $1)"#,
            lock_key
        )
        .execute(&mut *tx)
        .await?;
        let exists = sqlx::query_scalar!(
            r#"
            SELECT EXISTS(
                SELECT 1 FROM bonus_points_logs
                WHERE action = 'nzb_upload_reward'::bonus_points_log_action_enum
                  AND item_id = $1
            ) AS "exists!"
            "#,
            release_id
        )
        .fetch_one(&mut *tx)
        .await?;
        if exists {
            tx.commit().await?;
            return Ok(false);
        }
        sqlx::query!(
            r#"UPDATE users SET bonus_points = bonus_points + $2 WHERE id = $1"#,
            user_id,
            amount
        )
        .execute(&mut *tx)
        .await?;
        Self::log_bonus_points_change_tx(
            &mut tx,
            user_id,
            crate::models::bonus_points_log::BonusPointsLogAction::NzbUploadReward,
            amount,
            Some(details),
            Some(release_id),
        )
        .await?;
        tx.commit().await?;
        Ok(true)
    }

    /// Checks without incrementing whether an API key still has daily quota remaining.
    pub async fn has_api_key_quota_remaining(
        &self,
        api_key_id: i64,
        is_download: bool,
    ) -> Result<bool> {
        let row = sqlx::query!(
            r#"
            SELECT k.daily_download_limit, k.daily_search_limit,
                   COALESCE(u.download_count, 0) AS "download_count!",
                   COALESCE(u.search_count, 0) AS "search_count!"
            FROM api_keys k
            LEFT JOIN nzb_api_key_usage u
              ON u.api_key_id = k.id AND u.usage_date = CURRENT_DATE
            WHERE k.id = $1
            "#,
            api_key_id
        )
        .fetch_optional(&self.pool)
        .await?;
        let Some(row) = row else {
            return Ok(false);
        };
        let (limit, used) = if is_download {
            (row.daily_download_limit, row.download_count)
        } else {
            (row.daily_search_limit, row.search_count)
        };
        Ok(limit.is_none_or(|max_daily| used < max_daily))
    }

    /// Reads compressed NZB payload without incrementing `grab_count` or recording download history.
    pub async fn get_nzb_release_payload(
        &self,
        id: i64,
        require_approved: bool,
    ) -> Result<NzbDownloadPayload> {
        let payload = sqlx::query!(
            r#"
            SELECT id, release_name, nzb_payload_gz
            FROM nzb_releases
            WHERE id = $1
              AND deleted_at IS NULL
              AND ($2::BOOL = FALSE OR status = 'approved')
            "#,
            id,
            require_approved,
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::NzbNotFound)?;
        Ok(NzbDownloadPayload {
            id: payload.id,
            release_name: payload.release_name,
            nzb_payload_gz: payload.nzb_payload_gz,
        })
    }

    /// Increments `grab_count` and records download history atomically after payload delivery succeeds.
    pub async fn record_nzb_download(
        &self,
        id: i64,
        user_id: i32,
        api_key_id: Option<i64>,
        source: &str,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query!(
            r#"
            UPDATE nzb_releases
            SET grab_count = grab_count + 1, updated_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id,
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO nzb_download_history (nzb_release_id, user_id, api_key_id, source)
            VALUES ($1, $2, $3, $4)
            "#,
            id,
            user_id,
            api_key_id,
            source,
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn resolve_title_and_edition_tx(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        title_group_id: Option<i32>,
        edition_group_id: Option<i32>,
    ) -> Result<(Option<i32>, Option<i32>)> {
        if let Some(eg_id) = edition_group_id {
            let eg_tg_id = sqlx::query_scalar!(
                "SELECT title_group_id FROM edition_groups WHERE id = $1",
                eg_id
            )
            .fetch_optional(&mut **tx)
            .await?
            .ok_or_else(|| Error::NzbInvalid(format!("edition_group_id {eg_id} not found")))?;
            if let Some(tg_id) = title_group_id
                && tg_id != eg_tg_id
            {
                return Err(Error::NzbInvalid(
                    "edition_group_id does not belong to title_group_id".to_owned(),
                ));
            }
            return Ok((Some(eg_tg_id), Some(eg_id)));
        }
        if let Some(tg_id) = title_group_id {
            let exists = sqlx::query_scalar!(
                "SELECT EXISTS(SELECT 1 FROM title_groups WHERE id = $1)",
                tg_id
            )
            .fetch_one(&mut **tx)
            .await?
            .unwrap_or(false);
            if !exists {
                return Err(Error::NzbInvalid(format!(
                    "title_group_id {tg_id} not found"
                )));
            }
        }
        Ok((title_group_id, None))
    }

    pub async fn update_nzb_release_metadata(
        &self,
        id: i64,
        req: &UpdateNzbReleaseRequest,
    ) -> Result<NzbReleaseSummary> {
        let mut tx = self.pool.begin().await?;
        if let Some(media) = &req.verified_media {
            let valid_size = match (media.width, media.height) {
                (None, None) => true,
                (Some(w), Some(h)) => (1..=65535).contains(&w) && (1..=65535).contains(&h),
                _ => false,
            };
            if !valid_size
                || media.log_score.is_some_and(|v| !(0..=100).contains(&v))
                || media.container.as_ref().is_some_and(|c| {
                    c.is_empty()
                        || c.len() > 32
                        || !c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
                || media.audio_channels.len() > 6
                || media.audio_codec.len() > 64
                || media.audio_bitrate_sampling.len() > 64
                || media.features.len() > 128
                || media.languages.len() > 256
                || media.subtitle_languages.len() > 256
            {
                return Err(Error::NzbInvalid(
                    "invalid verified media metadata".to_owned(),
                ));
            }
        }
        let verified = req.verified_media.as_ref().map(|m| serde_json::json!(m));
        let mut clear_fields: Vec<String> = req
            .clear_fields
            .iter()
            .map(|f| f.trim().to_ascii_lowercase())
            .collect();
        if clear_fields.iter().any(|f| f == "title_group_id")
            && req.edition_group_id.is_none()
            && !clear_fields.iter().any(|f| f == "edition_group_id")
        {
            clear_fields.push("edition_group_id".to_owned());
        }
        let (validated_tg, validated_eg) =
            Self::resolve_title_and_edition_tx(&mut tx, req.title_group_id, req.edition_group_id)
                .await?;
        let updated = sqlx::query_scalar!(
            r#"
            UPDATE nzb_releases
            SET clean_title = CASE WHEN $16::TEXT[] @> ARRAY['clean_title'] THEN NULL ELSE COALESCE($2, clean_title) END,
                newznab_category_id = COALESCE($3, newznab_category_id),
                title_group_id = CASE WHEN $16::TEXT[] @> ARRAY['title_group_id'] THEN NULL ELSE COALESCE($4, title_group_id) END,
                edition_group_id = CASE
                    WHEN $16::TEXT[] @> ARRAY['edition_group_id'] THEN NULL
                    WHEN $5::INT IS NOT NULL THEN $5::INT
                    WHEN $4::INT IS NOT NULL AND $4::INT IS DISTINCT FROM title_group_id THEN NULL
                    ELSE edition_group_id
                END,
                season = CASE WHEN $16::TEXT[] @> ARRAY['season'] THEN NULL ELSE COALESCE($6, season) END,
                episode = CASE WHEN $16::TEXT[] @> ARRAY['episode'] THEN NULL ELSE COALESCE($7, episode) END,
                absolute_episode = CASE WHEN $16::TEXT[] @> ARRAY['absolute_episode'] THEN NULL ELSE COALESCE($8, absolute_episode) END,
                imdb_id = CASE WHEN $16::TEXT[] @> ARRAY['imdb_id'] THEN NULL ELSE COALESCE($9, imdb_id) END,
                tmdb_id = CASE WHEN $16::TEXT[] @> ARRAY['tmdb_id'] THEN NULL ELSE COALESCE($10, tmdb_id) END,
                tvdb_id = CASE WHEN $16::TEXT[] @> ARRAY['tvdb_id'] THEN NULL ELSE COALESCE($11, tvdb_id) END,
                anidb_id = CASE WHEN $16::TEXT[] @> ARRAY['anidb_id'] THEN NULL ELSE COALESCE($19, anidb_id) END,
                anilist_id = CASE WHEN $16::TEXT[] @> ARRAY['anilist_id'] THEN NULL ELSE COALESCE($12, anilist_id) END,
                mal_id = CASE WHEN $16::TEXT[] @> ARRAY['mal_id'] THEN NULL ELSE COALESCE($13, mal_id) END,
                kitsu_id = CASE WHEN $16::TEXT[] @> ARRAY['kitsu_id'] THEN NULL ELSE COALESCE($14, kitsu_id) END,
                parse_ambiguous = COALESCE($15, parse_ambiguous),
                verified_media = COALESCE($17::jsonb, verified_media),
                availability = COALESCE($18::text, availability),
                availability_checked_at = CASE WHEN $18 IS NULL THEN availability_checked_at ELSE NOW() END,
                updated_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            RETURNING id
            "#,
            id,
            req.clean_title,
            req.newznab_category_id,
            validated_tg,
            validated_eg,
            req.season,
            req.episode,
            req.absolute_episode,
            req.imdb_id,
            req.tmdb_id,
            req.tvdb_id,
            req.anilist_id,
            req.mal_id,
            req.kitsu_id,
            req.parse_ambiguous,
            &clear_fields,
            verified,
            req.availability.as_ref().map(AsRef::<str>::as_ref),
            req.anidb_id,
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::NzbNotFound)?;

        let summary = self
            .fetch_nzb_summary_tx(&mut tx, updated)
            .await?
            .ok_or(Error::NzbNotFound)?;
        tx.commit().await?;
        Ok(summary)
    }

    pub async fn moderate_nzb_release(
        &self,
        id: i64,
        actor_id: i32,
        new_status: NzbReleaseStatus,
        reason: Option<&str>,
    ) -> Result<(NzbReleaseSummary, NzbReleaseStatus)> {
        let mut tx = self.pool.begin().await?;
        let previous = sqlx::query_scalar!(
            r#"
            SELECT status AS "status: NzbReleaseStatus"
            FROM nzb_releases
            WHERE id = $1 AND deleted_at IS NULL
            FOR UPDATE
            "#,
            id
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::NzbNotFound)?;

        sqlx::query!(
            r#"
            UPDATE nzb_releases
            SET status = $2, updated_at = NOW()
            WHERE id = $1
            "#,
            id,
            new_status as NzbReleaseStatus,
        )
        .execute(&mut *tx)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO nzb_moderation_events (
                nzb_release_id, actor_id, action, previous_status, new_status, reason
            )
            VALUES ($1, $2, 'status_change', $3, $4, $5)
            "#,
            id,
            actor_id,
            previous as NzbReleaseStatus,
            new_status as NzbReleaseStatus,
            reason,
        )
        .execute(&mut *tx)
        .await?;

        let summary = self
            .fetch_nzb_summary_tx(&mut tx, id)
            .await?
            .ok_or(Error::NzbNotFound)?;
        tx.commit().await?;
        Ok((summary, previous))
    }

    pub async fn soft_delete_nzb_release(
        &self,
        id: i64,
        actor_id: i32,
        reason: Option<&str>,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        let previous = sqlx::query_scalar!(
            r#"
            UPDATE nzb_releases
            SET deleted_at = NOW(), deleted_by_id = $2, updated_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            RETURNING status AS "status: NzbReleaseStatus"
            "#,
            id,
            actor_id,
        )
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::NzbNotFound)?;

        sqlx::query!(
            r#"
            INSERT INTO nzb_moderation_events (
                nzb_release_id, actor_id, action, previous_status, reason
            )
            VALUES ($1, $2, 'soft_delete', $3, $4)
            "#,
            id,
            actor_id,
            previous as NzbReleaseStatus,
            reason,
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        Ok(())
    }

    pub async fn list_nzb_upload_history(
        &self,
        user_id: i32,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<NzbReleaseSummary>> {
        let items = sqlx::query_as!(
            NzbReleaseSummary,
            r#"
            SELECT
                r.id,
                r.guid::TEXT AS "guid!",
                r.title_group_id,
                r.edition_group_id,
                tg.name AS "title_group_name?",
                NULLIF(tg.covers[1], '') AS "cover_url?",
                CASE WHEN r.uploaded_as_anonymous THEN 0 ELSE r.uploaded_by_id END AS "uploaded_by_id!",
                CASE WHEN r.uploaded_as_anonymous THEN 'anonymous' ELSE u.username END AS "uploaded_by_username!",
                r.uploaded_as_anonymous,
                r.status AS "status: NzbReleaseStatus",
                r.newznab_category_id,
                r.release_name,
                r.clean_title,
                r.release_group,
                r.poster,
                r.primary_group,
                r.password_present,
                encode(r.binary_sha256, 'hex') AS "binary_sha256_hex!",
                encode(r.semantic_sha256, 'hex') AS "semantic_sha256_hex!",
                r.is_semantic_duplicate,
                r.total_size_bytes,
                r.file_count,
                r.segment_count,
                r.grab_count,
                r.earliest_posted_at,
                r.year,
                r.resolution,
                r.video_codec,
                r.bit_depth,
                r.source,
                r.dynamic_range,
                r.audio_codecs,
                r.dual_audio,
                r.multi_audio,
                r.languages,
                r.subtitle_languages,
                r.season,
                r.episode,
                r.episode_end,
                r.absolute_episode,
                r.special_kind,
                r.is_batch,
                r.revision,
                r.proper_or_repack,
                r.parse_ambiguous,
                r.imdb_id,
                r.tmdb_id,
                r.tvdb_id,
                r.anidb_id,
                r.anilist_id,
                r.mal_id,
                r.kitsu_id,
                r.created_at,
                r.availability, r.availability_checked_at,
                COALESCE(tg.name_aliases, ARRAY[]::text[]) AS "title_aliases!",
                r.updated_at
            FROM nzb_releases r
            JOIN users u ON u.id = r.uploaded_by_id
            LEFT JOIN title_groups tg ON tg.id = r.title_group_id
            WHERE r.uploaded_by_id = $1 AND r.deleted_at IS NULL
            ORDER BY r.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id,
            limit.clamp(1, 100),
            offset.max(0),
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(items)
    }

    pub async fn list_nzb_download_history(
        &self,
        user_id: i32,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<NzbDownloadHistoryRow>> {
        let items = sqlx::query_as!(
            NzbDownloadHistoryRow,
            r#"
            SELECT h.id, h.nzb_release_id, r.release_name, r.newznab_category_id,
                   h.source, h.downloaded_at
            FROM nzb_download_history h
            JOIN nzb_releases r ON r.id = h.nzb_release_id
            WHERE h.user_id = $1
            ORDER BY h.downloaded_at DESC
            LIMIT $2 OFFSET $3
            "#,
            user_id,
            limit.clamp(1, 100),
            offset.max(0),
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(items)
    }

    pub async fn get_nzb_stats(&self) -> Result<NzbStatsResponse> {
        let row = sqlx::query!(
            r#"
            SELECT
                COUNT(*)::BIGINT AS "total_releases!",
                COUNT(*) FILTER (WHERE status = 'approved')::BIGINT AS "approved_releases!",
                COUNT(*) FILTER (WHERE status = 'pending')::BIGINT AS "pending_releases!",
                COUNT(*) FILTER (WHERE newznab_category_id = 5070)::BIGINT AS "anime_releases!",
                COALESCE(SUM(grab_count), 0)::BIGINT AS "total_grabs!",
                COALESCE(SUM(total_size_bytes), 0)::BIGINT AS "total_indexed_bytes!",
                COALESCE(SUM(file_count), 0)::BIGINT AS "total_files!",
                COALESCE(SUM(segment_count), 0)::BIGINT AS "total_segments!"
            FROM nzb_releases
            WHERE deleted_at IS NULL
            "#
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(NzbStatsResponse {
            total_releases: row.total_releases,
            approved_releases: row.approved_releases,
            pending_releases: row.pending_releases,
            anime_releases: row.anime_releases,
            total_grabs: row.total_grabs,
            total_indexed_bytes: row.total_indexed_bytes,
            total_files: row.total_files,
            total_segments: row.total_segments,
        })
    }

    pub async fn create_nzb_import_job(
        &self,
        created_by_id: i32,
        total_items: i32,
    ) -> Result<NzbImportJobRow> {
        let job = sqlx::query_as!(
            NzbImportJobRow,
            r#"
            INSERT INTO nzb_import_jobs (created_by_id, status, total_items)
            VALUES ($1, 'running', $2)
            RETURNING id, created_by_id, status AS "status: NzbImportJobStatus",
                      total_items, succeeded_items, duplicate_items, failed_items,
                      errors AS "errors: sqlx::types::Json<Value>", created_at, finished_at
            "#,
            created_by_id,
            total_items,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(job)
    }

    pub async fn finish_nzb_import_job(
        &self,
        job_id: i64,
        status: NzbImportJobStatus,
        succeeded_items: i32,
        duplicate_items: i32,
        failed_items: i32,
        errors: &Value,
    ) -> Result<NzbImportJobRow> {
        let job = sqlx::query_as!(
            NzbImportJobRow,
            r#"
            UPDATE nzb_import_jobs
            SET status = $2,
                succeeded_items = $3,
                duplicate_items = $4,
                failed_items = $5,
                errors = $6,
                finished_at = NOW()
            WHERE id = $1
            RETURNING id, created_by_id, status AS "status: NzbImportJobStatus",
                      total_items, succeeded_items, duplicate_items, failed_items,
                      errors AS "errors: sqlx::types::Json<Value>", created_at, finished_at
            "#,
            job_id,
            status as NzbImportJobStatus,
            succeeded_items,
            duplicate_items,
            failed_items,
            errors,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(job)
    }

    pub async fn get_nzb_import_job(
        &self,
        job_id: i64,
        user_id: i32,
        is_moderator: bool,
    ) -> Result<NzbImportJobRow> {
        let job = sqlx::query_as!(
            NzbImportJobRow,
            r#"
            SELECT id, created_by_id, status AS "status: NzbImportJobStatus",
                   total_items, succeeded_items, duplicate_items, failed_items,
                   errors AS "errors: sqlx::types::Json<Value>", created_at, finished_at
            FROM nzb_import_jobs
            WHERE id = $1 AND ($3::BOOL = TRUE OR created_by_id = $2)
            "#,
            job_id,
            user_id,
            is_moderator,
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::NzbNotFound)?;
        Ok(job)
    }

    pub async fn list_nzb_integrations(&self) -> Result<Vec<NzbIntegrationRow>> {
        let rows = sqlx::query_as!(
            NzbIntegrationRow,
            r#"
            SELECT id, slug, display_name, kind, base_url, enabled, allow_private_lan,
                   timeout_seconds, max_retries, secret_env_key,
                   options AS "options: sqlx::types::Json<Value>",
                   last_health_status, last_health_error, last_health_checked_at,
                   created_at, updated_at
            FROM nzb_integrations
            ORDER BY slug ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn get_nzb_integration(&self, id: i64) -> Result<NzbIntegrationRow> {
        sqlx::query_as!(
            NzbIntegrationRow,
            r#"
            SELECT id, slug, display_name, kind, base_url, enabled, allow_private_lan,
                   timeout_seconds, max_retries, secret_env_key,
                   options AS "options: sqlx::types::Json<Value>",
                   last_health_status, last_health_error, last_health_checked_at,
                   created_at, updated_at
            FROM nzb_integrations
            WHERE id = $1
            "#,
            id
        )
        .fetch_optional(&self.pool)
        .await?
        .ok_or(Error::NzbNotFound)
    }

    pub async fn upsert_nzb_integration(
        &self,
        req: &UpsertNzbIntegrationRequest,
        actor_id: i32,
    ) -> Result<NzbIntegrationRow> {
        let kind = req.kind.trim().to_ascii_lowercase();
        let secret_env_key = req
            .secret_env_key
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let options = req.options.as_ref().filter(|v| !v.is_null());
        let row = sqlx::query_as!(
            NzbIntegrationRow,
            r#"
            INSERT INTO nzb_integrations (
                slug, display_name, kind, base_url, enabled, allow_private_lan,
                timeout_seconds, max_retries, secret_env_key, options, created_by_id
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, COALESCE($10, '{}'::jsonb), $11)
            ON CONFLICT (slug) DO UPDATE SET
                display_name = EXCLUDED.display_name,
                kind = EXCLUDED.kind,
                base_url = EXCLUDED.base_url,
                enabled = EXCLUDED.enabled,
                allow_private_lan = EXCLUDED.allow_private_lan,
                timeout_seconds = EXCLUDED.timeout_seconds,
                max_retries = EXCLUDED.max_retries,
                secret_env_key = EXCLUDED.secret_env_key,
                options = COALESCE($10, nzb_integrations.options),
                updated_at = NOW()
            RETURNING id, slug, display_name, kind, base_url, enabled, allow_private_lan,
                      timeout_seconds, max_retries, secret_env_key,
                      options AS "options: sqlx::types::Json<Value>",
                      last_health_status, last_health_error, last_health_checked_at,
                      created_at, updated_at
            "#,
            req.slug.trim(),
            req.display_name.trim(),
            kind,
            req.base_url.trim(),
            req.enabled,
            req.allow_private_lan,
            req.timeout_seconds.clamp(1, 120),
            req.max_retries.clamp(0, 5),
            secret_env_key,
            options,
            actor_id,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn delete_nzb_integration(&self, id: i64) -> Result<()> {
        let affected = sqlx::query!(r#"DELETE FROM nzb_integrations WHERE id = $1"#, id)
            .execute(&self.pool)
            .await?
            .rows_affected();
        if affected == 0 {
            return Err(Error::NzbNotFound);
        }
        Ok(())
    }

    pub async fn record_nzb_integration_health(
        &self,
        id: i64,
        status: &str,
        error_message: Option<&str>,
        http_status: Option<i16>,
        duration_ms: i32,
    ) -> Result<()> {
        let succeeded = status == "healthy";
        let now = Utc::now();
        sqlx::query!(
            r#"
            UPDATE nzb_integrations
            SET last_health_status = $2,
                last_health_error = $3,
                last_health_checked_at = $4,
                updated_at = NOW()
            WHERE id = $1
            "#,
            id,
            status,
            error_message,
            now,
        )
        .execute(&self.pool)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO nzb_integration_events (
                integration_id, event_type, succeeded, http_status, duration_ms, error_message
            )
            VALUES ($1, 'health_check', $2, $3, $4, $5)
            "#,
            id,
            succeeded,
            http_status,
            duration_ms,
            error_message,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn recent_nzb_integration_events(&self) -> Result<Vec<NzbIntegrationEvent>> {
        Ok(sqlx::query_as!(
            NzbIntegrationEvent,
            "SELECT e.id, i.display_name, e.event_type, e.succeeded, e.http_status,
                    e.duration_ms, e.created_at FROM nzb_integration_events e
             JOIN nzb_integrations i ON i.id = e.integration_id
             ORDER BY e.id DESC LIMIT 50"
        )
        .fetch_all(&self.pool)
        .await?)
    }

    pub async fn record_nzb_integration_event(
        &self,
        id: i64,
        event_type: &str,
        succeeded: bool,
        duration_ms: i32,
        error_message: Option<&str>,
    ) -> Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO nzb_integration_events (
                integration_id, event_type, succeeded, duration_ms, error_message
            )
            VALUES ($1, $2, $3, $4, $5)
            "#,
            id,
            event_type,
            succeeded,
            duration_ms,
            error_message,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Atomically checks and increments daily per-key Newznab search/download quotas.
    /// Returns `Ok(true)` if allowed, `Ok(false)` if the configured daily limit is reached.
    pub async fn check_and_increment_api_key_quota(
        &self,
        api_key_id: i64,
        is_download: bool,
    ) -> Result<bool> {
        let mut tx = self.pool.begin().await?;
        let limits = sqlx::query!(
            r#"
            SELECT daily_download_limit, daily_search_limit
            FROM api_keys
            WHERE id = $1
            "#,
            api_key_id
        )
        .fetch_optional(&mut *tx)
        .await?;
        let Some(limits) = limits else {
            return Ok(false);
        };
        let limit = if is_download {
            limits.daily_download_limit
        } else {
            limits.daily_search_limit
        };
        let Some(max_daily) = limit else {
            return Ok(true);
        };

        let affected = if is_download {
            sqlx::query!(
                r#"
                INSERT INTO nzb_api_key_usage (api_key_id, usage_date, download_count)
                VALUES ($1, CURRENT_DATE, 1)
                ON CONFLICT (api_key_id, usage_date) DO UPDATE
                SET download_count = nzb_api_key_usage.download_count + 1
                WHERE nzb_api_key_usage.download_count < $2
                "#,
                api_key_id,
                max_daily
            )
            .execute(&mut *tx)
            .await?
            .rows_affected()
        } else {
            sqlx::query!(
                r#"
                INSERT INTO nzb_api_key_usage (api_key_id, usage_date, search_count)
                VALUES ($1, CURRENT_DATE, 1)
                ON CONFLICT (api_key_id, usage_date) DO UPDATE
                SET search_count = nzb_api_key_usage.search_count + 1
                WHERE nzb_api_key_usage.search_count < $2
                "#,
                api_key_id,
                max_daily
            )
            .execute(&mut *tx)
            .await?
            .rows_affected()
        };

        tx.commit().await?;
        Ok(affected > 0)
    }

    /// Refunds one daily download quota slot when an already-reserved outbound push fails.
    pub async fn refund_api_key_download_quota(&self, api_key_id: i64) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE nzb_api_key_usage
            SET download_count = GREATEST(download_count - 1, 0)
            WHERE api_key_id = $1 AND usage_date = CURRENT_DATE
            "#,
            api_key_id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_enabled_webhooks(&self) -> Result<Vec<NzbIntegrationRow>> {
        let rows = sqlx::query_as!(
            NzbIntegrationRow,
            r#"
            SELECT id, slug, display_name, kind, base_url, enabled, allow_private_lan,
                   timeout_seconds, max_retries, secret_env_key,
                   options AS "options: sqlx::types::Json<Value>",
                   last_health_status, last_health_error, last_health_checked_at,
                   created_at, updated_at
            FROM nzb_integrations
            WHERE enabled = TRUE AND kind = 'webhook'
            ORDER BY id ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_enabled_push_targets(&self) -> Result<Vec<NzbPushTargetRow>> {
        let rows = sqlx::query_as!(
            NzbPushTargetRow,
            r#"
            SELECT id, slug, display_name, kind
            FROM nzb_integrations
            WHERE enabled = TRUE AND kind IN ('sabnzbd', 'infinidysk', 'nzbget')
            ORDER BY display_name ASC, id ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_anime_watchlist(&self, user_id: i32) -> Result<Vec<NzbAnimeWatchlistRow>> {
        let rows = sqlx::query_as!(
            NzbAnimeWatchlistRow,
            r#"
            SELECT
                w.id,
                w.user_id,
                w.anilist_id,
                w.title,
                w.status,
                w.watched_episodes,
                w.total_episodes,
                w.notify_new_releases,
                (
                    SELECT COUNT(*)::BIGINT
                    FROM nzb_releases r
                    WHERE r.deleted_at IS NULL
                      AND r.status = 'approved'
                      AND r.newznab_category_id = 5070
                      AND (
                          (w.anilist_id IS NOT NULL AND w.anilist_id <> '' AND r.anilist_id = w.anilist_id)
                          OR r.release_name ILIKE '%' || REPLACE(REPLACE(REPLACE(w.title, E'\\', E'\\\\'), '%', E'\\%'), '_', E'\\_') || '%' ESCAPE E'\\'
                          OR COALESCE(r.clean_title, '') ILIKE '%' || REPLACE(REPLACE(REPLACE(w.title, E'\\', E'\\\\'), '%', E'\\%'), '_', E'\\_') || '%' ESCAPE E'\\'
                      )
                ) AS "matched_releases!",
                w.created_at,
                w.updated_at
            FROM nzb_anime_watchlist w
            WHERE w.user_id = $1
            ORDER BY w.updated_at DESC, w.id DESC
            "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn upsert_anime_watchlist(
        &self,
        user_id: i32,
        req: &UpsertAnimeWatchlistRequest,
    ) -> Result<NzbAnimeWatchlistRow> {
        let title = req.title.trim();
        if title.is_empty() || title.chars().count() > 255 {
            return Err(Error::NzbInvalid(
                "watchlist title must be between 1 and 255 characters".to_owned(),
            ));
        }
        let status = req.status.trim().to_ascii_lowercase();
        if !matches!(
            status.as_str(),
            "watching" | "completed" | "plan_to_watch" | "paused" | "dropped"
        ) {
            return Err(Error::NzbInvalid("invalid watchlist status".to_owned()));
        }
        let anilist_id = req
            .anilist_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let id = sqlx::query_scalar!(
            r#"
            INSERT INTO nzb_anime_watchlist (
                user_id, anilist_id, title, status, watched_episodes, total_episodes, notify_new_releases
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (user_id, title) DO UPDATE SET
                anilist_id = EXCLUDED.anilist_id,
                status = EXCLUDED.status,
                watched_episodes = EXCLUDED.watched_episodes,
                total_episodes = EXCLUDED.total_episodes,
                notify_new_releases = EXCLUDED.notify_new_releases,
                updated_at = NOW()
            RETURNING id
            "#,
            user_id,
            anilist_id,
            title,
            status,
            req.watched_episodes.max(0),
            req.total_episodes.map(|v| v.max(0)),
            req.notify_new_releases
        )
        .fetch_one(&self.pool)
        .await?;

        self.list_anime_watchlist(user_id)
            .await?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or(Error::NzbNotFound)
    }

    pub async fn delete_anime_watchlist(&self, id: i64, user_id: i32) -> Result<()> {
        let affected = sqlx::query!(
            r#"DELETE FROM nzb_anime_watchlist WHERE id = $1 AND user_id = $2"#,
            id,
            user_id
        )
        .execute(&self.pool)
        .await?
        .rows_affected();
        if affected == 0 {
            return Err(Error::NzbNotFound);
        }
        Ok(())
    }

    /// Matches MyAnimeList IDs and canonical URLs against local `title_groups` and approved `nzb_releases`.
    pub async fn match_mal_entries_in_catalog(
        &self,
        mal_ids: &[String],
        mal_urls: &[String],
    ) -> Result<Vec<NzbMalCatalogMatchRow>> {
        if mal_ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = sqlx::query_as!(
            NzbMalCatalogMatchRow,
            r#"
            WITH targets AS (
                SELECT
                    u.mal_id,
                    u.mal_url,
                    (
                        SELECT tg.id
                        FROM title_groups tg
                        WHERE u.mal_url = ANY(tg.external_links)
                           OR EXISTS (
                               SELECT 1
                               FROM nzb_releases r0
                               WHERE r0.title_group_id = tg.id
                                 AND r0.deleted_at IS NULL
                                 AND r0.mal_id = u.mal_id
                           )
                        ORDER BY tg.id ASC
                        LIMIT 1
                    ) AS matched_tg_id
                FROM UNNEST($1::TEXT[], $2::TEXT[]) AS u(mal_id, mal_url)
            )
            SELECT
                t.mal_id AS "mal_id!",
                t.matched_tg_id AS "title_group_id?",
                COUNT(r.id)::BIGINT AS "nzb_count!",
                COALESCE(BOOL_OR(r.dual_audio), FALSE) AS "has_dual_audio!",
                COALESCE(
                    BOOL_OR('pt-BR' = ANY(r.subtitle_languages) OR 'pt-BR' = ANY(r.languages)),
                    FALSE
                ) AS "has_ptbr_subs!",
                MAX(r.source) AS "top_source?",
                MAX(r.resolution) AS "top_resolution?"
            FROM targets t
            LEFT JOIN nzb_releases r
              ON r.deleted_at IS NULL
             AND r.status = 'approved'
             AND (
                 r.mal_id = t.mal_id
                 OR (t.matched_tg_id IS NOT NULL AND r.title_group_id = t.matched_tg_id)
             )
            GROUP BY t.mal_id, t.matched_tg_id
            "#,
            mal_ids,
            mal_urls
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn find_collage_id_by_exact_name(&self, name: &str) -> Result<Option<i64>> {
        let id = sqlx::query_scalar!(
            r#"
            SELECT id
            FROM collage
            WHERE LOWER(name) = LOWER($1)
            ORDER BY id ASC
            LIMIT 1
            "#,
            name
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(id)
    }

    pub async fn upsert_mal_collage_entries(
        &self,
        collage_id: i64,
        user_id: i32,
        entries: &[(i32, String)],
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        for (tg_id, note) in entries {
            sqlx::query!(
                r#"
                INSERT INTO collage_entry (created_by_id, collage_id, title_group_id, note)
                VALUES ($1, $2, $3, $4)
                ON CONFLICT (collage_id, title_group_id) WHERE title_group_id IS NOT NULL
                DO UPDATE SET note = EXCLUDED.note
                "#,
                user_id,
                collage_id,
                tg_id,
                note
            )
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn upsert_title_anime_metadata(
        &self,
        meta: &UpsertNzbTitleAnimeMetadata,
    ) -> Result<NzbTitleAnimeMetadataRow> {
        let row = sqlx::query_as!(
            NzbTitleAnimeMetadataRow,
            r#"
            INSERT INTO nzb_title_anime_metadata (
                title_group_id, anidb_id, anilist_id, mal_id, tvdb_id, tmdb_id, imdb_id,
                format_kind, mal_score, anidb_score, studio_name,
                total_episodes, aired_episodes, primary_season, season_episode_counts,
                episode_titles, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, NOW())
            ON CONFLICT (title_group_id) DO UPDATE SET
                anidb_id = COALESCE(EXCLUDED.anidb_id, nzb_title_anime_metadata.anidb_id),
                anilist_id = COALESCE(EXCLUDED.anilist_id, nzb_title_anime_metadata.anilist_id),
                mal_id = COALESCE(EXCLUDED.mal_id, nzb_title_anime_metadata.mal_id),
                tvdb_id = COALESCE(EXCLUDED.tvdb_id, nzb_title_anime_metadata.tvdb_id),
                tmdb_id = COALESCE(EXCLUDED.tmdb_id, nzb_title_anime_metadata.tmdb_id),
                imdb_id = COALESCE(EXCLUDED.imdb_id, nzb_title_anime_metadata.imdb_id),
                format_kind = COALESCE(EXCLUDED.format_kind, nzb_title_anime_metadata.format_kind),
                mal_score = COALESCE(EXCLUDED.mal_score, nzb_title_anime_metadata.mal_score),
                anidb_score = COALESCE(EXCLUDED.anidb_score, nzb_title_anime_metadata.anidb_score),
                studio_name = COALESCE(EXCLUDED.studio_name, nzb_title_anime_metadata.studio_name),
                total_episodes = COALESCE(EXCLUDED.total_episodes, nzb_title_anime_metadata.total_episodes),
                aired_episodes = COALESCE(EXCLUDED.aired_episodes, nzb_title_anime_metadata.aired_episodes),
                primary_season = COALESCE(EXCLUDED.primary_season, nzb_title_anime_metadata.primary_season),
                season_episode_counts = CASE
                    WHEN EXCLUDED.season_episode_counts = '{}'::JSONB THEN nzb_title_anime_metadata.season_episode_counts
                    ELSE nzb_title_anime_metadata.season_episode_counts || EXCLUDED.season_episode_counts
                END,
                episode_titles = CASE
                    WHEN EXCLUDED.episode_titles = '{}'::JSONB THEN nzb_title_anime_metadata.episode_titles
                    ELSE nzb_title_anime_metadata.episode_titles || EXCLUDED.episode_titles
                END,
                updated_at = NOW()
            RETURNING
                title_group_id,
                anidb_id,
                anilist_id,
                mal_id,
                tvdb_id,
                tmdb_id,
                imdb_id,
                format_kind,
                mal_score,
                anidb_score,
                studio_name,
                total_episodes,
                aired_episodes,
                primary_season,
                season_episode_counts AS "season_episode_counts: sqlx::types::Json<serde_json::Value>",
                episode_titles AS "episode_titles: sqlx::types::Json<serde_json::Value>",
                updated_at
            "#,
            meta.title_group_id,
            meta.anidb_id,
            meta.anilist_id,
            meta.mal_id,
            meta.tvdb_id,
            meta.tmdb_id,
            meta.imdb_id,
            meta.format_kind,
            meta.mal_score,
            meta.anidb_score,
            meta.studio_name,
            meta.total_episodes,
            meta.aired_episodes,
            meta.primary_season,
            &meta.season_episode_counts,
            &meta.episode_titles,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_title_anime_metadata(
        &self,
        title_group_id: i32,
    ) -> Result<Option<NzbTitleAnimeMetadataRow>> {
        let row = sqlx::query_as!(
            NzbTitleAnimeMetadataRow,
            r#"
            SELECT
                title_group_id,
                anidb_id,
                anilist_id,
                mal_id,
                tvdb_id,
                tmdb_id,
                imdb_id,
                format_kind,
                mal_score,
                anidb_score,
                studio_name,
                total_episodes,
                aired_episodes,
                primary_season,
                season_episode_counts AS "season_episode_counts: sqlx::types::Json<serde_json::Value>",
                episode_titles AS "episode_titles: sqlx::types::Json<serde_json::Value>",
                updated_at
            FROM nzb_title_anime_metadata
            WHERE title_group_id = $1
            "#,
            title_group_id
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn list_approved_releases_for_completeness(
        &self,
        title_group_id: i32,
    ) -> Result<Vec<crate::models::nzb::NzbCompletenessReleaseRow>> {
        let rows = sqlx::query_as!(
            crate::models::nzb::NzbCompletenessReleaseRow,
            r#"
            SELECT
                id,
                title_group_id,
                release_name,
                season,
                episode,
                episode_end,
                absolute_episode,
                special_kind,
                is_batch,
                file_count
            FROM nzb_releases
            WHERE title_group_id = $1
              AND deleted_at IS NULL
              AND status = 'approved'
            ORDER BY season ASC NULLS LAST, episode ASC NULLS LAST, id ASC
            "#,
            title_group_id
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_batch_file_subjects_for_completeness(
        &self,
        release_ids: &[i64],
    ) -> Result<Vec<crate::models::nzb::NzbBatchFileSubjectRow>> {
        if release_ids.is_empty() {
            return Ok(Vec::new());
        }
        let rows = sqlx::query_as!(
            crate::models::nzb::NzbBatchFileSubjectRow,
            r#"
            SELECT
                nzb_release_id,
                subject,
                filename
            FROM nzb_release_files
            WHERE nzb_release_id = ANY($1::BIGINT[])
            ORDER BY nzb_release_id ASC, position ASC
            "#,
            release_ids
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_sibling_season_title_groups(
        &self,
        title_group_id: i32,
    ) -> Result<Vec<crate::models::nzb::NzbSiblingSeasonRow>> {
        let rows = sqlx::query_as!(
            crate::models::nzb::NzbSiblingSeasonRow,
            r#"
            WITH target AS (
                SELECT
                    tg.id,
                    tg.master_group_id,
                    tg.series_id,
                    m.tvdb_id,
                    m.tmdb_id,
                    m.primary_season
                FROM title_groups tg
                LEFT JOIN nzb_title_anime_metadata m ON m.title_group_id = tg.id
                WHERE tg.id = $1
            )
            SELECT
                tg.id AS title_group_id,
                tg.name AS title,
                m.primary_season
            FROM title_groups tg
            JOIN target t ON tg.id <> t.id
            LEFT JOIN nzb_title_anime_metadata m ON m.title_group_id = tg.id
            WHERE tg.content_type NOT IN ('movie', 'music', 'book')
              AND COALESCE(LOWER(m.format_kind), 'tv') NOT IN ('filme', 'especial', 'ova')
              AND (
                  (t.master_group_id IS NOT NULL AND tg.master_group_id = t.master_group_id)
                  OR (t.series_id IS NOT NULL AND tg.series_id = t.series_id)
                  OR (
                      (
                          (t.tvdb_id IS NOT NULL AND m.tvdb_id = t.tvdb_id)
                          OR (t.tmdb_id IS NOT NULL AND m.tmdb_id = t.tmdb_id)
                      )
                      AND m.primary_season IS NOT NULL
                      AND m.primary_season IS DISTINCT FROM COALESCE(t.primary_season, 1)
                  )
              )
            ORDER BY m.primary_season ASC NULLS LAST, tg.id ASC
            "#,
            title_group_id
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_episodic_catalog_titles_for_gaps(
        &self,
    ) -> Result<Vec<crate::models::nzb::NzbEpisodicCatalogTitleRow>> {
        let rows = sqlx::query_as!(
            crate::models::nzb::NzbEpisodicCatalogTitleRow,
            r#"
            SELECT
                tg.id AS title_group_id,
                tg.name AS title,
                NULLIF(tg.covers[1], '') AS "cover_url?",
                EXTRACT(YEAR FROM tg.original_release_date)::INT AS "year?",
                tg.content_type AS "content_type: crate::models::title_group::ContentType",
                m.format_kind,
                m.total_episodes,
                m.aired_episodes,
                m.primary_season,
                m.season_episode_counts AS "season_episode_counts?: sqlx::types::Json<serde_json::Value>",
                COUNT(r.id)::BIGINT AS "nzb_count!"
            FROM title_groups tg
            JOIN nzb_releases r
              ON r.title_group_id = tg.id
             AND r.deleted_at IS NULL
             AND r.status = 'approved'
            LEFT JOIN nzb_title_anime_metadata m ON m.title_group_id = tg.id
            WHERE tg.content_type NOT IN ('movie', 'music', 'book')
              AND COALESCE(LOWER(m.format_kind), '') <> 'filme'
            GROUP BY
                tg.id, tg.name, tg.covers, tg.original_release_date, tg.content_type,
                m.format_kind, m.total_episodes, m.aired_episodes, m.primary_season,
                m.season_episode_counts
            ORDER BY tg.name ASC, tg.id ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn set_spotlights(&self, ids: &[i32]) -> Result<bool> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("LOCK TABLE nzb_spotlights IN EXCLUSIVE MODE")
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM nzb_spotlights")
            .execute(&mut *tx)
            .await?;
        let n=sqlx::query("INSERT INTO nzb_spotlights(position,title_group_id)
 SELECT pick.pos::int,t.id FROM unnest($1::int[]) WITH ORDINALITY pick(id,pos)
 JOIN title_groups t ON t.id=pick.id WHERE nullif(trim(t.screenshots[1]),'') IS NOT NULL AND EXISTS
 (SELECT FROM nzb_releases r WHERE r.title_group_id=t.id AND r.newznab_category_id=5070 AND r.status='approved' AND r.deleted_at IS NULL)")
 .bind(ids).execute(&mut *tx).await?.rows_affected();
        if n != ids.len() as u64 {
            tx.rollback().await?;
            return Ok(false);
        }
        tx.commit().await?;
        Ok(true)
    }
    pub async fn quality_preference(&self, user: i32) -> Result<String> {
        Ok(
            sqlx::query_scalar("SELECT preference FROM nzb_quality_preferences WHERE user_id=$1")
                .bind(user)
                .fetch_optional(&self.pool)
                .await?
                .unwrap_or_default(),
        )
    }
    pub async fn save_quality_preference(&self, user: i32, value: &str) -> Result<()> {
        sqlx::query("INSERT INTO nzb_quality_preferences(user_id,preference) VALUES($1,$2) ON CONFLICT(user_id) DO UPDATE SET preference=excluded.preference").bind(user).bind(value).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn coverage_title(
        &self,
        id: i32,
    ) -> Result<(crate::models::title_group::ContentType, Vec<String>)> {
        let row=sqlx::query!(r#"SELECT content_type AS "kind: crate::models::title_group::ContentType", external_links AS "links!: Vec<String>" FROM title_groups WHERE id=$1"#,id).fetch_optional(&self.pool).await?.ok_or(Error::TitleGroupNotFound)?;
        Ok((row.kind, row.links))
    }
    pub async fn anime_cards(&self, offset: i64, limit: i64) -> Result<Vec<serde_json::Value>> {
        self.card_details(offset, limit, None, None).await
    }

    // Only fields used for ranking. Avoid per-release language regexes, distinct
    // resolutions and large images/aliases for cards the Home will not show.
    pub async fn home_candidates(&self, limit: i64) -> Result<Vec<serde_json::Value>> {
        Ok(sqlx::query_scalar(r#"
WITH releases AS NOT MATERIALIZED (
 SELECT r.*, CASE WHEN title_group_id IS NOT NULL THEN NULL
 ELSE 'nzb-'||lower(coalesce(nullif(clean_title,''),release_name)) END AS k
 FROM nzb_releases r WHERE deleted_at IS NULL AND status='approved' AND newznab_category_id=5070
), groups AS (
 SELECT 'tg-'||title_group_id AS k, title_group_id, count(*) AS n, max(created_at) AS recent,
 sum(grab_count) FILTER (WHERE created_at >= now()-interval '7 days') AS popularity,
 NULL::text AS label,
 max(anilist_id) AS aid,
 bool_or(is_batch) AS pack, bool_and(upper(coalesce(special_kind,''))='OVA') AS ova,
 bool_and(lower(coalesce(special_kind,''))='special') AS special
 FROM releases WHERE title_group_id IS NOT NULL GROUP BY title_group_id
 UNION ALL
 SELECT coalesce(k,'tg-'||title_group_id) AS k, title_group_id, count(*) AS n, max(created_at) AS recent,
 sum(grab_count) FILTER (WHERE created_at >= now()-interval '7 days') AS popularity,
 min(coalesce(nullif(clean_title,''),release_name)) AS label,
 max(anilist_id) AS aid,
 bool_or(is_batch) AS pack, bool_and(upper(coalesce(special_kind,''))='OVA') AS ova,
 bool_and(lower(coalesce(special_kind,''))='special') AS special
 FROM releases WHERE title_group_id IS NULL GROUP BY k,title_group_id
), cards AS (
 SELECT t.id, coalesce(g.k,'tg-'||t.id) AS key, coalesce(t.name,g.label) AS title,
 coalesce(g.n,0) AS "nzbCount", coalesce(g.popularity,0) AS popularity,g.recent AS "latest", coalesce(g.pack,false) AS "hasPack",
 tags.names AS tags, CASE WHEN t.content_type='movie' THEN 'Filme'
 WHEN g.ova OR 'ova'=ANY(tags.names) THEN 'OVA'
 WHEN g.special OR tags.names && ARRAY['especial','special'] THEN 'Especial' ELSE 'TV' END AS "formatLabel",
 coalesce(m.anilist_id::text,g.aid::text) AS "anilistId"
 FROM title_groups t FULL JOIN groups g ON g.title_group_id=t.id
 LEFT JOIN nzb_title_anime_metadata m ON m.title_group_id=t.id
 LEFT JOIN (SELECT a.title_group_id,array_agg(lower(tag.name) ORDER BY a.tag_id) AS names
 FROM title_group_applied_tags a JOIN title_group_tags tag ON tag.id=a.tag_id
 WHERE tag.deleted_at IS NULL GROUP BY a.title_group_id) tags ON tags.title_group_id=t.id
 WHERE g.k IS NOT NULL OR m.title_group_id IS NOT NULL OR 'anime'=ANY(tags.names)
)
SELECT row_to_json(cards) FROM cards LEFT JOIN nzb_spotlights spot ON spot.title_group_id=cards.id ORDER BY spot.position NULLS LAST,latest DESC NULLS LAST,key LIMIT $1
"#).bind(limit).fetch_all(&self.pool).await?)
    }

    pub async fn card_details(
        &self,
        offset: i64,
        limit: i64,
        ids: Option<&[i32]>,
        orphans: Option<&[String]>,
    ) -> Result<Vec<serde_json::Value>> {
        Ok(sqlx::query_scalar(r#"
WITH releases AS (
 SELECT r.*, CASE WHEN title_group_id IS NOT NULL THEN 'tg-'||title_group_id
 ELSE 'nzb-'||lower(coalesce(nullif(clean_title,''),release_name)) END AS k
 FROM nzb_releases r WHERE deleted_at IS NULL AND status='approved' AND newznab_category_id=5070
 AND ($3::int[] IS NULL OR title_group_id=ANY($3) OR (title_group_id IS NULL AND
 'nzb-'||lower(coalesce(nullif(clean_title,''),release_name))=ANY($4::text[])))
), groups AS (
 SELECT k, title_group_id, count(*) AS n, max(created_at) AS recent,
 sum(grab_count) FILTER (WHERE created_at >= now()-interval '7 days') AS popularity, max(id) AS rid, min(coalesce(nullif(clean_title,''),release_name)) AS label, max(year) AS yr,
 max(anilist_id) AS aid, array_remove(array_agg(DISTINCT resolution),NULL) AS resolutions,
 bool_or(dual_audio) AS dual, bool_or(array_to_string(languages,',') ~* '(^|,)(pt|por)(-|,|$)') AS pt,
 bool_or(array_to_string(subtitle_languages,',') ~* '(^|,)(pt|por)(-|,|$)') AS subpt,
 bool_or(array_to_string(subtitle_languages,',') ~* '(^|,)(en|eng)(-|,|$)') AS suben,
 bool_or(is_batch) AS pack, bool_and(upper(coalesce(special_kind,''))='OVA') AS ova,
 bool_and(lower(coalesce(special_kind,''))='special') AS special
 FROM releases GROUP BY k,title_group_id
), cards AS (
 SELECT t.id, coalesce(g.k,'tg-'||t.id) AS key, coalesce(t.name,g.label) AS title,
 t.covers[1] AS cover, t.screenshots[1] AS banner, t.name_aliases AS aliases,
 coalesce(extract(year from t.original_release_date)::int,g.yr) AS year,
 coalesce(g.n,0) AS "nzbCount", coalesce(g.popularity,0) AS popularity,g.recent AS "latest", coalesce(g.pack,false) AS "hasPack",
 CASE WHEN t.id IS NULL THEN '/nzb/'||g.rid ELSE '/title-group/'||t.id END AS href,
 tags.names AS tags, CASE WHEN t.content_type='movie' THEN 'Filme'
 WHEN g.ova OR 'ova'=ANY(tags.names) THEN 'OVA'
 WHEN g.special OR tags.names && ARRAY['especial','special'] THEN 'Especial' ELSE 'TV' END AS "formatLabel",
 coalesce(g.resolutions,'{}') AS resolutions, coalesce(g.dual,false) AS "hasDualAudio",
 coalesce(g.pt,false) AS "hasPtBrAudio",coalesce(g.subpt,false) AS "hasPtBrSubs",
 coalesce(g.suben,false) AS "hasEngSubs",coalesce(m.anilist_id::text,g.aid::text) AS "anilistId"
 FROM (SELECT * FROM title_groups WHERE $3::int[] IS NULL OR id=ANY($3)) t FULL JOIN groups g ON g.title_group_id=t.id
 LEFT JOIN nzb_title_anime_metadata m ON m.title_group_id=t.id
 CROSS JOIN LATERAL (SELECT ARRAY(SELECT lower(tag.name) FROM title_group_applied_tags a
 JOIN title_group_tags tag ON tag.id=a.tag_id WHERE a.title_group_id=t.id AND tag.deleted_at IS NULL) AS names) tags
 WHERE g.k IS NOT NULL OR m.title_group_id IS NOT NULL OR 'anime'=ANY(tags.names)
)
SELECT to_jsonb(cards)||jsonb_build_object('position',spot.position) FROM cards LEFT JOIN nzb_spotlights spot ON spot.title_group_id=cards.id ORDER BY spot.position NULLS LAST,latest DESC NULLS LAST,key LIMIT $2 OFFSET $1
"#).bind(offset).bind(limit).bind(ids).bind(orphans).fetch_all(&self.pool).await?)
    }

    pub async fn anime_day(&self, day: chrono::NaiveDate) -> Result<Vec<serde_json::Value>> {
        Ok(sqlx::query_scalar(
            r#"
SELECT jsonb_build_object('id',r.id,'title',coalesce(t.name,r.clean_title,r.release_name),
'cover',t.covers[1],'banner',t.screenshots[1],'episode',coalesce(r.episode,r.absolute_episode),
'season',r.season,'pack',r.is_batch,'resolution',r.resolution,'group',r.release_group,
'created',r.created_at,'anilistId',coalesce(m.anilist_id::text,r.anilist_id::text))
FROM nzb_releases r LEFT JOIN title_groups t ON t.id=r.title_group_id
LEFT JOIN nzb_title_anime_metadata m ON m.title_group_id=t.id
WHERE r.status='approved' AND r.deleted_at IS NULL AND r.newznab_category_id=5070
AND r.created_at >= ($1::date::timestamp AT TIME ZONE 'America/Sao_Paulo')
AND r.created_at < (($1::date+1)::timestamp AT TIME ZONE 'America/Sao_Paulo')
ORDER BY r.created_at DESC,r.id DESC LIMIT 501
"#,
        )
        .bind(day)
        .fetch_all(&self.pool)
        .await?)
    }

    pub async fn list_all_approved_episodic_releases_for_gaps(
        &self,
    ) -> Result<Vec<crate::models::nzb::NzbCompletenessReleaseRow>> {
        let mut rows = sqlx::query_as::<_, crate::models::nzb::NzbCompletenessReleaseRow>(
            r#"
            SELECT
                r.id,
                r.title_group_id,
                r.release_name,
                r.season,
                r.episode,
                r.episode_end,
                r.absolute_episode,
                r.special_kind,
                r.is_batch,
                r.file_count
            FROM nzb_releases r
            JOIN title_groups tg ON tg.id = r.title_group_id
            LEFT JOIN nzb_title_anime_metadata m ON m.title_group_id = tg.id
            WHERE r.title_group_id IS NOT NULL
              AND r.deleted_at IS NULL
              AND r.status = 'approved'
              AND tg.content_type NOT IN ('movie', 'music', 'book')
              AND COALESCE(LOWER(m.format_kind), '') <> 'filme'
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        // The complete result is already resident. Keep PostgreSQL NULLS LAST
        // semantics without an external merge sort on release names.
        rows.sort_unstable_by_key(|r| {
            (
                r.title_group_id,
                r.season.is_none(),
                r.season,
                r.episode.is_none(),
                r.episode,
                r.id,
            )
        });
        Ok(rows)
    }

    pub async fn find_existing_anime_title_group(
        &self,
        external_links: &[String],
        lower_names: &[String],
    ) -> Result<Option<i32>> {
        let id = sqlx::query_scalar!(
            r#"
            SELECT tg.id
            FROM title_groups tg
            WHERE (tg.external_links && $1::TEXT[]
                OR ((LOWER(tg.name) = ANY($2::TEXT[]) OR EXISTS (
                    SELECT 1 FROM UNNEST(tg.name_aliases) a WHERE LOWER(a) = ANY($2::TEXT[])
                )) AND NOT EXISTS (
                    SELECT 1 FROM UNNEST(tg.external_links) l
                    WHERE l ~* '(anidb.net|anilist.co|myanimelist.net)/anime/[0-9]+'
                )))
            ORDER BY (tg.external_links && $1::TEXT[]) DESC, tg.id ASC
            LIMIT 2
            "#,
            external_links,
            lower_names
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(if id.len() == 1 {
            id.first().copied()
        } else {
            None
        })
    }

    pub async fn anime_review_state(&self, id: i64) -> Result<serde_json::Value> {
        Ok(sqlx::query_scalar!(r#"SELECT nzb_anime_snapshot(r) AS "state!" FROM nzb_releases r WHERE r.id=$1 AND deleted_at IS NULL"#,id).fetch_one(&self.pool).await?)
    }
    pub async fn anime_review_history(&self) -> Result<Vec<serde_json::Value>> {
        Ok(sqlx::query_scalar!(
            r#"SELECT to_jsonb(h) AS "item!" FROM nzb_anime_repairs h ORDER BY h.id DESC LIMIT 100"#
        )
        .fetch_all(&self.pool)
        .await?)
    }
    pub async fn save_anime_review(
        &self,
        id: i64,
        actor: i32,
        old: &serde_json::Value,
        new: &serde_json::Value,
        undo: Option<i64>,
    ) -> Result<i64> {
        sqlx::query_scalar!(
            "SELECT nzb_apply_anime_review($1,$2,$3,$4,$5)",
            id,
            actor,
            old,
            new,
            undo
        )
        .fetch_one(&self.pool)
        .await?
        .ok_or_else(|| {
            Error::NzbInvalid("Review changed or stale. Refresh the preview.".to_owned())
        })
    }

    pub async fn list_anime_releases_for_reconcile(&self) -> Result<Vec<NzbReconcileCandidateRow>> {
        let rows = sqlx::query_as!(
            NzbReconcileCandidateRow,
            r#"
            SELECT
                id,
                release_name,
                clean_title,
                title_group_id,
                newznab_category_id,
                season,
                episode,
                anidb_id,
                anilist_id,
                mal_id,
                tvdb_id,
                tmdb_id,
                imdb_id
            FROM nzb_releases
            WHERE deleted_at IS NULL
              AND (
                  newznab_category_id = 5070
                  OR anidb_id IS NOT NULL
                  OR anilist_id IS NOT NULL
                  OR mal_id IS NOT NULL
              )
            ORDER BY id ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "updates all cross-linked anime identifiers and clean title in one atomic query"
    )]
    pub async fn apply_reconciled_nzb_fields(
        &self,
        id: i64,
        clean_title: Option<&str>,
        title_group_id: Option<i32>,
        season: Option<i16>,
        episode: Option<i16>,
        anidb_id: Option<&str>,
        anilist_id: Option<&str>,
        mal_id: Option<&str>,
        tvdb_id: Option<&str>,
        tmdb_id: Option<&str>,
        imdb_id: Option<&str>,
    ) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE nzb_releases
            SET clean_title = COALESCE($2, clean_title),
                title_group_id = COALESCE(title_group_id, $3),
                season = COALESCE(season, $4),
                episode = COALESCE(episode, $5),
                anidb_id = COALESCE(anidb_id, $6),
                anilist_id = COALESCE(anilist_id, $7),
                mal_id = COALESCE(mal_id, $8),
                tvdb_id = COALESCE(tvdb_id, $9),
                tmdb_id = COALESCE(tmdb_id, $10),
                imdb_id = COALESCE(imdb_id, $11),
                updated_at = NOW()
            WHERE id = $1 AND deleted_at IS NULL
            "#,
            id,
            clean_title,
            title_group_id,
            season,
            episode,
            anidb_id,
            anilist_id,
            mal_id,
            tvdb_id,
            tmdb_id,
            imdb_id,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_anime_title_groups_for_reconcile(
        &self,
    ) -> Result<Vec<NzbTitleGroupReconcileRow>> {
        let rows = sqlx::query_as!(
            NzbTitleGroupReconcileRow,
            r#"
            SELECT
                tg.id,
                tg.name,
                COALESCE(tg.name_aliases, ARRAY[]::text[]) AS "name_aliases!",
                COALESCE(tg.external_links, ARRAY[]::text[]) AS "external_links!",
                EXISTS (
                    SELECT 1 FROM affiliated_artists aa WHERE aa.title_group_id = tg.id
                ) AS "has_affiliated_artists!"
            FROM title_groups tg
            WHERE EXISTS (
                SELECT 1 FROM unnest(tg.external_links) AS l(url)
                WHERE l.url ILIKE '%anilist.co/anime/%'
                   OR l.url ILIKE '%myanimelist.net/anime/%'
                   OR l.url ILIKE '%anidb.net/anime/%'
            )
            OR EXISTS (
                SELECT 1 FROM title_group_applied_tags at
                JOIN title_group_tags t ON t.id = at.tag_id
                WHERE at.title_group_id = tg.id AND t.name IN ('anime', 'myanimelist')
            )
            ORDER BY tg.id ASC
            "#
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn update_title_group_aliases_and_links(
        &self,
        title_group_id: i32,
        aliases: &[String],
        external_links: &[String],
    ) -> Result<()> {
        sqlx::query!(
            r#"
            UPDATE title_groups
            SET name_aliases = $2,
                external_links = $3
            WHERE id = $1
            "#,
            title_group_id,
            aliases,
            external_links,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

impl ConnectionPool {
    pub async fn staff_emoji_usage(&self, id: i32) -> Result<i64> {
        Ok(
            sqlx::query_scalar("SELECT count(*) FROM forum_post_reactions WHERE emoji_id=$1")
                .bind(id)
                .fetch_one(&self.pool)
                .await?,
        )
    }

    pub async fn move_staff_emoji(&self, id: i32, step: i32) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        sqlx::query("LOCK TABLE emojis IN SHARE ROW EXCLUSIVE MODE")
            .execute(&mut *tx)
            .await?;
        // Use the same tie breaker as the paged view. Normalize ties and gaps
        // without sending the full order to the client or rewriting unchanged rows.
        let changed=sqlx::query(r#"
WITH ranked AS MATERIALIZED (
 SELECT id,row_number() OVER (ORDER BY sort_order,id)-1 AS pos FROM emojis
), pair AS (
 SELECT a.pos AS src,b.pos AS dst FROM ranked a JOIN ranked b ON b.pos=a.pos+$2::int WHERE a.id=$1
), desired AS (
 SELECT id,CASE pos WHEN src THEN dst WHEN dst THEN src ELSE pos END AS ord FROM ranked CROSS JOIN pair
)
UPDATE emojis e SET sort_order=d.ord::smallint FROM desired d WHERE e.id=d.id AND e.sort_order<>d.ord
"#).bind(id).bind(step).execute(&mut *tx).await?;
        if changed.rows_affected() == 0 {
            return Err(arcadia_common::error::Error::EmojiNotFound);
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn staff_page(
        &self,
        kind: &str,
        q: &str,
        sort: &str,
        desc: bool,
        offset: i64,
        secret: bool,
    ) -> Result<serde_json::Value> {
        Ok(sqlx::query_scalar!(r#"
WITH source AS (
 SELECT b.id,b.name,b.sort_order, b.description||' '||c.name AS extra,to_jsonb(b)||jsonb_build_object('category',c.name) AS item
 FROM user_badges b JOIN user_badge_categories c ON c.id=b.category_id
 WHERE $1='badges' AND ($6 OR NOT b.is_secret) AND b.badge_type<>'torrents_uploaded'
 UNION ALL
 SELECT c.id,c.name,0,'',to_jsonb(c) FROM user_badge_categories c WHERE $1='categories'
 UNION ALL
 SELECT e.id,e.name,e.sort_order,coalesce(e.unicode_character,''),jsonb_build_object(
 'id',e.id,'name',e.name,'unicode_character',e.unicode_character,'enabled',e.enabled,'sort_order',e.sort_order,
 'image_version',extract(epoch from e.updated_at)::bigint,'uses',(select count(*) from forum_post_reactions r where r.emoji_id=e.id))
 FROM emojis e WHERE $1='emojis'
), filtered AS MATERIALIZED (
 SELECT id,item,sort_order FROM source WHERE $2='' OR strpos(
 translate(lower(name||' '||extra),'áàãâäéèêëíìîïóòõôöúùûüç','aaaaaeeeeiiiiooooouuuuc'),
 translate(lower($2),'áàãâäéèêëíìîïóòõôöúùûüç','aaaaaeeeeiiiiooooouuuuc'))>0
), page AS (
 SELECT item FROM filtered ORDER BY
 CASE WHEN $3='uses' THEN (item->>'uses')::bigint * CASE WHEN $4 THEN -1 ELSE 1 END END,
 CASE WHEN $3='sort_order' THEN sort_order * CASE WHEN $4 THEN -1 ELSE 1 END END,
 CASE WHEN NOT $4 AND $3 NOT IN ('uses','sort_order') THEN lower(item->>$3) END,
 CASE WHEN $4 AND $3 NOT IN ('uses','sort_order') THEN lower(item->>$3) END DESC,id LIMIT 20 OFFSET $5
)
SELECT jsonb_build_object('total',(SELECT count(*) FROM filtered),'items',coalesce((SELECT jsonb_agg(item) FROM page),'[]')) AS "result!"
"#,kind,q,sort,desc,offset,secret).fetch_one(&self.pool).await?)
    }
}

impl ConnectionPool {
    pub async fn discovery_watchlist(&self, id: i32) -> Result<Vec<(Option<String>, String)>> {
        Ok(sqlx::query!(
            "SELECT anilist_id,title FROM nzb_anime_watchlist WHERE user_id=$1",
            id
        )
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| (r.anilist_id, r.title))
        .collect())
    }
}
