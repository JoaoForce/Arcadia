-- Additive catalog completeness columns and partial index for approved releases per TitleGroup.

ALTER TABLE nzb_title_anime_metadata
    ADD COLUMN IF NOT EXISTS total_episodes INT CHECK (total_episodes IS NULL OR total_episodes >= 0),
    ADD COLUMN IF NOT EXISTS aired_episodes INT CHECK (aired_episodes IS NULL OR aired_episodes >= 0),
    ADD COLUMN IF NOT EXISTS primary_season SMALLINT CHECK (primary_season IS NULL OR primary_season >= 0),
    ADD COLUMN IF NOT EXISTS season_episode_counts JSONB NOT NULL DEFAULT '{}'::JSONB;

CREATE INDEX IF NOT EXISTS nzb_releases_completeness_idx
    ON nzb_releases (title_group_id, season, episode)
    WHERE title_group_id IS NOT NULL AND deleted_at IS NULL AND status = 'approved';
