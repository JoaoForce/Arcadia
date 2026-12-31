CREATE TABLE nzb_anime_repairs (
    id BIGSERIAL PRIMARY KEY,
    release_id BIGINT NOT NULL REFERENCES nzb_releases(id),
    actor_id INT NOT NULL REFERENCES users(id),
    previous JSONB NOT NULL,
    proposed JSONB NOT NULL,
    reversed_id BIGINT UNIQUE REFERENCES nzb_anime_repairs(id),
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX nzb_anime_repairs_release_idx ON nzb_anime_repairs(release_id,id DESC);

CREATE FUNCTION nzb_anime_snapshot(r nzb_releases) RETURNS jsonb LANGUAGE sql STABLE AS $$
    SELECT jsonb_build_object('season',r.season,'episode',r.episode,
        'anidb_id',r.anidb_id,'anilist_id',r.anilist_id,'mal_id',r.mal_id,
        'tvdb_id',r.tvdb_id,'tmdb_id',r.tmdb_id,'imdb_id',r.imdb_id,
        'title_group_id',r.title_group_id,'clean_title',r.clean_title)
$$;

-- Only server-generated proposals can reach this function. Serialize reviews for each release.
CREATE FUNCTION nzb_apply_anime_review(rid bigint, actor int, prior jsonb, proposed_values jsonb, undo_id bigint)
RETURNS bigint LANGUAGE plpgsql AS $$
DECLARE current_row nzb_releases; changes nzb_releases; result bigint;
BEGIN
    SELECT * INTO current_row FROM nzb_releases WHERE id=rid AND deleted_at IS NULL FOR UPDATE;
    IF NOT FOUND OR nzb_anime_snapshot(current_row) IS DISTINCT FROM prior OR prior=proposed_values THEN RETURN NULL; END IF;
    IF undo_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM nzb_anime_repairs h WHERE h.id=undo_id AND release_id=rid AND h.reversed_id IS NULL
        AND h.previous=proposed_values AND h.proposed=prior
        AND NOT EXISTS (SELECT 1 FROM nzb_anime_repairs n WHERE n.release_id=rid AND n.id>h.id)
    ) THEN RETURN NULL; END IF;
    changes:=jsonb_populate_record(current_row,proposed_values);
    IF changes.title_group_id IS DISTINCT FROM current_row.title_group_id AND current_row.edition_group_id IS NOT NULL THEN RETURN NULL; END IF;
    UPDATE nzb_releases SET season=changes.season,episode=changes.episode,clean_title=changes.clean_title,
        title_group_id=changes.title_group_id,anidb_id=changes.anidb_id,anilist_id=changes.anilist_id,
        mal_id=changes.mal_id,tvdb_id=changes.tvdb_id,tmdb_id=changes.tmdb_id,imdb_id=changes.imdb_id,
        updated_at=now() WHERE id=rid;
    INSERT INTO nzb_anime_repairs(release_id,actor_id,previous,proposed,reversed_id)
    VALUES (rid,actor,prior,proposed_values,undo_id) RETURNING id INTO result;
    RETURN result;
END $$;
