-- Only a moderator can set these fields. Never trust publisher-controlled XML meta for them.
ALTER TABLE nzb_releases ADD COLUMN verified_media JSONB NOT NULL DEFAULT '{}'::jsonb
    CHECK (jsonb_typeof(verified_media) = 'object');
