ALTER TABLE torrent_requests
    ADD COLUMN filled_by_nzb_id BIGINT REFERENCES nzb_releases(id) ON DELETE RESTRICT,
    ADD CONSTRAINT request_one_release CHECK (
        filled_by_nzb_id IS NULL OR
        (filled_by_torrent_id IS NULL AND filled_by_user_id IS NOT NULL AND filled_at IS NOT NULL)
    );

ALTER TABLE torrent_request_unfills
    ALTER COLUMN filled_by_torrent_id DROP NOT NULL,
    ADD COLUMN filled_by_nzb_id BIGINT REFERENCES nzb_releases(id) ON DELETE RESTRICT,
    ADD CONSTRAINT unfill_one_release CHECK (num_nonnulls(filled_by_torrent_id, filled_by_nzb_id) = 1);
