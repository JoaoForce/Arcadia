-- Additive migration: API key daily quotas, NZB upload reward action, NZBGet kind, NFO content, and anime watchlist.
-- Preserves all existing community and legacy BitTorrent tables untouched.

ALTER TYPE bonus_points_log_action_enum ADD VALUE IF NOT EXISTS 'nzb_upload_reward';

ALTER TABLE api_keys
    ADD COLUMN IF NOT EXISTS daily_download_limit INT CHECK (daily_download_limit IS NULL OR daily_download_limit > 0),
    ADD COLUMN IF NOT EXISTS daily_search_limit INT CHECK (daily_search_limit IS NULL OR daily_search_limit > 0);

CREATE TABLE IF NOT EXISTS nzb_api_key_usage (
    api_key_id BIGINT NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
    usage_date DATE NOT NULL DEFAULT CURRENT_DATE,
    search_count INT NOT NULL DEFAULT 0 CHECK (search_count >= 0),
    download_count INT NOT NULL DEFAULT 0 CHECK (download_count >= 0),
    PRIMARY KEY (api_key_id, usage_date)
);

ALTER TABLE nzb_integrations DROP CONSTRAINT IF EXISTS nzb_integrations_kind_check;
ALTER TABLE nzb_integrations ADD CONSTRAINT nzb_integrations_kind_check
    CHECK (kind IN ('sabnzbd', 'nzbget', 'infinidysk', 'ether', 'aiostreams', 'nuvio', 'webhook'));

ALTER TABLE nzb_releases
    ADD COLUMN IF NOT EXISTS nfo_content TEXT;

CREATE TABLE IF NOT EXISTS nzb_anime_watchlist (
    id BIGSERIAL PRIMARY KEY,
    user_id INT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    anilist_id VARCHAR(32),
    title TEXT NOT NULL CHECK (char_length(title) BETWEEN 1 AND 255),
    status VARCHAR(24) NOT NULL DEFAULT 'watching'
        CHECK (status IN ('watching', 'completed', 'plan_to_watch', 'paused', 'dropped')),
    watched_episodes INT NOT NULL DEFAULT 0 CHECK (watched_episodes >= 0),
    total_episodes INT CHECK (total_episodes IS NULL OR total_episodes >= 0),
    notify_new_releases BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, title)
);

CREATE INDEX IF NOT EXISTS nzb_anime_watchlist_user_idx
    ON nzb_anime_watchlist (user_id, updated_at DESC);
