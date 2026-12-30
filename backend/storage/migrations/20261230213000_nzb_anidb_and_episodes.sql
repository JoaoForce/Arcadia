-- Additive AniDB identifier & enriched anime title/episode metadata table.

ALTER TABLE nzb_releases
    ADD COLUMN IF NOT EXISTS anidb_id VARCHAR(32);

CREATE INDEX IF NOT EXISTS nzb_releases_anidb_idx
    ON nzb_releases (anidb_id)
    WHERE anidb_id IS NOT NULL AND deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS nzb_releases_mal_idx
    ON nzb_releases (mal_id)
    WHERE mal_id IS NOT NULL AND deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS nzb_title_anime_metadata (
    title_group_id INT PRIMARY KEY REFERENCES title_groups(id) ON DELETE CASCADE,
    anidb_id VARCHAR(32),
    anilist_id VARCHAR(32),
    mal_id VARCHAR(32),
    tvdb_id VARCHAR(32),
    tmdb_id VARCHAR(32),
    imdb_id VARCHAR(16),
    format_kind VARCHAR(24),
    mal_score DOUBLE PRECISION,
    anidb_score DOUBLE PRECISION,
    studio_name TEXT,
    episode_titles JSONB NOT NULL DEFAULT '{}'::JSONB,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS nzb_title_anime_metadata_anidb_idx
    ON nzb_title_anime_metadata (anidb_id)
    WHERE anidb_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS nzb_title_anime_metadata_mal_idx
    ON nzb_title_anime_metadata (mal_id)
    WHERE mal_id IS NOT NULL;
