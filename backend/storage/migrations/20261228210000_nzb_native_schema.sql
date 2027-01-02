-- Native Usenet/NZB schema for Arcadia NZB (Phase 05).
-- Preserves all existing community and legacy BitTorrent tables untouched.

CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- Extend existing RBAC and API key scopes without breaking legacy entries.
ALTER TYPE api_key_scope_enum ADD VALUE IF NOT EXISTS 'nzb';
ALTER TYPE user_permissions_enum ADD VALUE IF NOT EXISTS 'upload_nzb';
ALTER TYPE user_permissions_enum ADD VALUE IF NOT EXISTS 'download_nzb';
ALTER TYPE user_permissions_enum ADD VALUE IF NOT EXISTS 'moderate_nzb';
ALTER TYPE user_permissions_enum ADD VALUE IF NOT EXISTS 'manage_nzb_integrations';

CREATE TYPE nzb_release_status_enum AS ENUM (
    'pending',
    'approved',
    'rejected',
    'flagged_duplicate'
);

CREATE TYPE nzb_import_job_status_enum AS ENUM (
    'queued',
    'running',
    'completed',
    'failed'
);

CREATE TABLE nzb_newsgroups (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL UNIQUE CHECK (char_length(name) BETWEEN 1 AND 255),
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE TABLE nzb_releases (
    id BIGSERIAL PRIMARY KEY,
    guid UUID NOT NULL UNIQUE DEFAULT gen_random_uuid(),
    title_group_id INT REFERENCES title_groups(id) ON DELETE SET NULL,
    edition_group_id INT REFERENCES edition_groups(id) ON DELETE SET NULL,
    uploaded_by_id INT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    deleted_by_id INT REFERENCES users(id) ON DELETE SET NULL,
    status nzb_release_status_enum NOT NULL DEFAULT 'approved',
    newznab_category_id INT NOT NULL DEFAULT 8000,

    -- Original release name is always preserved verbatim.
    release_name TEXT NOT NULL CHECK (char_length(release_name) BETWEEN 1 AND 512),
    clean_title TEXT,
    release_group VARCHAR(64),
    poster TEXT,
    primary_group TEXT,
    password_present BOOLEAN NOT NULL DEFAULT FALSE,

    -- Canonical binary & semantic deduplication digests (SHA-256).
    binary_sha256 BYTEA NOT NULL CHECK (octet_length(binary_sha256) = 32),
    semantic_sha256 BYTEA NOT NULL CHECK (octet_length(semantic_sha256) = 32),
    is_semantic_duplicate BOOLEAN NOT NULL DEFAULT FALSE,

    -- Compact gzip-compressed canonical NZB XML payload for self-contained serving.
    nzb_payload_gz BYTEA NOT NULL CHECK (octet_length(nzb_payload_gz) > 0),

    -- Quantitative stats.
    total_size_bytes BIGINT NOT NULL CHECK (total_size_bytes >= 0),
    file_count INT NOT NULL CHECK (file_count > 0),
    segment_count INT NOT NULL CHECK (segment_count > 0),
    grab_count BIGINT NOT NULL DEFAULT 0 CHECK (grab_count >= 0),
    earliest_posted_at TIMESTAMP WITH TIME ZONE,
    latest_posted_at TIMESTAMP WITH TIME ZONE,

    -- Media & anime release metadata (nullable when unparsed/ambiguous).
    year SMALLINT CHECK (year IS NULL OR (year BETWEEN 1900 AND 2100)),
    resolution VARCHAR(16),
    video_codec VARCHAR(32),
    bit_depth VARCHAR(16),
    source VARCHAR(32),
    dynamic_range TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[],
    audio_codecs TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[],
    dual_audio BOOLEAN NOT NULL DEFAULT FALSE,
    multi_audio BOOLEAN NOT NULL DEFAULT FALSE,
    languages TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[],
    subtitle_languages TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[],
    season SMALLINT CHECK (season IS NULL OR season >= 0),
    episode SMALLINT CHECK (episode IS NULL OR episode >= 0),
    episode_end SMALLINT CHECK (episode_end IS NULL OR episode_end >= 0),
    absolute_episode SMALLINT CHECK (absolute_episode IS NULL OR absolute_episode >= 0),
    special_kind VARCHAR(32),
    is_batch BOOLEAN NOT NULL DEFAULT FALSE,
    revision SMALLINT CHECK (revision IS NULL OR revision >= 1),
    proper_or_repack BOOLEAN NOT NULL DEFAULT FALSE,
    parse_ambiguous BOOLEAN NOT NULL DEFAULT FALSE,

    -- External IDs for Newznab tvsearch/movie and anime catalog linking.
    imdb_id VARCHAR(16),
    tmdb_id VARCHAR(32),
    tvdb_id VARCHAR(32),
    anilist_id VARCHAR(32),
    mal_id VARCHAR(32),
    kitsu_id VARCHAR(32),

    -- Stored metadata dictionary (non-sensitive summary).
    meta JSONB NOT NULL DEFAULT '{}'::JSONB,
    upload_method VARCHAR(50) NOT NULL DEFAULT 'manual',
    uploaded_as_anonymous BOOLEAN NOT NULL DEFAULT FALSE,
    search_vector TSVECTOR GENERATED ALWAYS AS (
        to_tsvector(
            'simple',
            coalesce(release_name, '') || ' ' ||
            coalesce(clean_title, '') || ' ' ||
            coalesce(release_group, '') || ' ' ||
            coalesce(primary_group, '')
        )
    ) STORED,

    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMP WITH TIME ZONE
);

-- Binary duplicate prevention among active (non-deleted) releases.
CREATE UNIQUE INDEX nzb_releases_active_binary_sha256_idx
    ON nzb_releases (binary_sha256)
    WHERE deleted_at IS NULL;

-- Fast semantic duplicate lookup.
CREATE INDEX nzb_releases_semantic_sha256_idx
    ON nzb_releases (semantic_sha256)
    WHERE deleted_at IS NULL;

-- Search & filtering indexes (PostgreSQL FTS + pg_trgm, no Elasticsearch needed).
CREATE INDEX nzb_releases_search_vector_idx
    ON nzb_releases USING GIN (search_vector)
    WHERE deleted_at IS NULL;

CREATE INDEX nzb_releases_release_name_trgm_idx
    ON nzb_releases USING GIN (release_name gin_trgm_ops)
    WHERE deleted_at IS NULL;

CREATE INDEX nzb_releases_category_created_idx
    ON nzb_releases (newznab_category_id, created_at DESC)
    WHERE deleted_at IS NULL AND status = 'approved';

CREATE INDEX nzb_releases_imdb_idx ON nzb_releases (imdb_id) WHERE imdb_id IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX nzb_releases_tmdb_idx ON nzb_releases (tmdb_id) WHERE tmdb_id IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX nzb_releases_tvdb_idx ON nzb_releases (tvdb_id) WHERE tvdb_id IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX nzb_releases_anilist_idx ON nzb_releases (anilist_id) WHERE anilist_id IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX nzb_releases_uploaded_by_idx ON nzb_releases (uploaded_by_id, created_at DESC);
CREATE INDEX nzb_releases_title_group_idx ON nzb_releases (title_group_id) WHERE title_group_id IS NOT NULL;
CREATE INDEX nzb_releases_edition_group_idx ON nzb_releases (edition_group_id) WHERE edition_group_id IS NOT NULL;

CREATE TABLE nzb_release_files (
    id BIGSERIAL PRIMARY KEY,
    nzb_release_id BIGINT NOT NULL REFERENCES nzb_releases(id) ON DELETE CASCADE,
    position INT NOT NULL CHECK (position >= 0),
    poster TEXT NOT NULL,
    posted_at TIMESTAMP WITH TIME ZONE NOT NULL,
    subject TEXT NOT NULL,
    filename TEXT,
    segment_count INT NOT NULL CHECK (segment_count > 0),
    total_size_bytes BIGINT NOT NULL CHECK (total_size_bytes >= 0),
    groups TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[]
);

CREATE INDEX nzb_release_files_release_idx ON nzb_release_files (nzb_release_id, position);

CREATE TABLE nzb_release_newsgroups (
    nzb_release_id BIGINT NOT NULL REFERENCES nzb_releases(id) ON DELETE CASCADE,
    newsgroup_id BIGINT NOT NULL REFERENCES nzb_newsgroups(id) ON DELETE CASCADE,
    PRIMARY KEY (nzb_release_id, newsgroup_id)
);

CREATE INDEX nzb_release_newsgroups_group_idx ON nzb_release_newsgroups (newsgroup_id);

CREATE TABLE nzb_release_attributes (
    id BIGSERIAL PRIMARY KEY,
    nzb_release_id BIGINT NOT NULL REFERENCES nzb_releases(id) ON DELETE CASCADE,
    attr_name VARCHAR(64) NOT NULL,
    attr_value TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX nzb_release_attributes_lookup_idx
    ON nzb_release_attributes (attr_name, attr_value);
CREATE INDEX nzb_release_attributes_release_idx
    ON nzb_release_attributes (nzb_release_id);

CREATE TABLE nzb_download_history (
    id BIGSERIAL PRIMARY KEY,
    nzb_release_id BIGINT NOT NULL REFERENCES nzb_releases(id) ON DELETE CASCADE,
    user_id INT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    api_key_id BIGINT REFERENCES api_keys(id) ON DELETE SET NULL,
    source VARCHAR(32) NOT NULL DEFAULT 'web',
    downloaded_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX nzb_download_history_user_idx ON nzb_download_history (user_id, downloaded_at DESC);
CREATE INDEX nzb_download_history_release_idx ON nzb_download_history (nzb_release_id, downloaded_at DESC);

CREATE TABLE nzb_import_jobs (
    id BIGSERIAL PRIMARY KEY,
    created_by_id INT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    status nzb_import_job_status_enum NOT NULL DEFAULT 'queued',
    total_items INT NOT NULL DEFAULT 0 CHECK (total_items >= 0),
    succeeded_items INT NOT NULL DEFAULT 0 CHECK (succeeded_items >= 0),
    duplicate_items INT NOT NULL DEFAULT 0 CHECK (duplicate_items >= 0),
    failed_items INT NOT NULL DEFAULT 0 CHECK (failed_items >= 0),
    errors JSONB NOT NULL DEFAULT '[]'::JSONB,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    finished_at TIMESTAMP WITH TIME ZONE
);

CREATE INDEX nzb_import_jobs_user_idx ON nzb_import_jobs (created_by_id, created_at DESC);

CREATE TABLE nzb_moderation_events (
    id BIGSERIAL PRIMARY KEY,
    nzb_release_id BIGINT NOT NULL REFERENCES nzb_releases(id) ON DELETE CASCADE,
    actor_id INT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
    action VARCHAR(64) NOT NULL,
    previous_status nzb_release_status_enum,
    new_status nzb_release_status_enum,
    reason TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX nzb_moderation_events_release_idx ON nzb_moderation_events (nzb_release_id, created_at DESC);

CREATE TABLE nzb_integrations (
    id BIGSERIAL PRIMARY KEY,
    slug VARCHAR(64) NOT NULL UNIQUE,
    display_name VARCHAR(100) NOT NULL,
    kind VARCHAR(32) NOT NULL CHECK (kind IN ('sabnzbd', 'infinidysk', 'ether', 'aiostreams', 'nuvio', 'webhook')),
    base_url TEXT NOT NULL,
    enabled BOOLEAN NOT NULL DEFAULT FALSE,
    allow_private_lan BOOLEAN NOT NULL DEFAULT FALSE,
    timeout_seconds INT NOT NULL DEFAULT 15 CHECK (timeout_seconds BETWEEN 1 AND 120),
    max_retries SMALLINT NOT NULL DEFAULT 2 CHECK (max_retries BETWEEN 0 AND 5),
    -- Non-secret operational options only. Secrets belong in env vars (`secret_env_key`).
    secret_env_key VARCHAR(128),
    options JSONB NOT NULL DEFAULT '{}'::JSONB,
    last_health_status VARCHAR(32),
    last_health_error TEXT,
    last_health_checked_at TIMESTAMP WITH TIME ZONE,
    created_by_id INT REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE TABLE nzb_integration_events (
    id BIGSERIAL PRIMARY KEY,
    integration_id BIGINT NOT NULL REFERENCES nzb_integrations(id) ON DELETE CASCADE,
    event_type VARCHAR(64) NOT NULL,
    succeeded BOOLEAN NOT NULL,
    http_status SMALLINT,
    duration_ms INT,
    error_message TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX nzb_integration_events_lookup_idx
    ON nzb_integration_events (integration_id, created_at DESC);
