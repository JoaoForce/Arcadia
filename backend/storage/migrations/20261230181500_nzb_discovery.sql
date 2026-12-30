-- Availability is a dated staff observation, independent of XML/MediaInfo validity.
ALTER TABLE nzb_releases ADD COLUMN availability text
    CHECK (availability IN ('available', 'partial', 'unavailable', 'unknown')),
    ADD COLUMN availability_checked_at timestamptz;
CREATE INDEX nzb_recent_approved_idx ON nzb_releases(created_at DESC, id DESC)
    WHERE deleted_at IS NULL AND status = 'approved';

-- Run once per query, rather than expanding aliases for each release.
CREATE FUNCTION nzb_title_matches(term text)
RETURNS TABLE (title_id int, relevance int)
LANGUAGE sql STABLE STRICT AS $$
    WITH candidates AS (
        SELECT t.id, lower(unaccent(n.label)) AS label, lower(unaccent(term)) AS needle
        FROM title_groups t
        CROSS JOIN LATERAL unnest(array_prepend(t.name::text, t.name_aliases)) n(label)
    )
    SELECT id, max(CASE WHEN label = needle THEN 3
                        WHEN strpos(label, needle) > 0 THEN 2 ELSE 1 END)
    FROM candidates
    WHERE strpos(label, needle) > 0 OR (
        length(needle) BETWEEN 5 AND 80 AND abs(length(label)-length(needle)) <= 2
        AND similarity(label, needle) >= 0.4)
    GROUP BY id
$$;
