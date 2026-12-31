CREATE TABLE nzb_spotlights (
 position integer PRIMARY KEY CHECK (position BETWEEN 1 AND 5),
 title_group_id integer NOT NULL UNIQUE REFERENCES title_groups(id) ON DELETE CASCADE
);
CREATE TABLE nzb_quality_preferences (
 user_id integer PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
 preference text NOT NULL CHECK (length(preference)<=128)
);
