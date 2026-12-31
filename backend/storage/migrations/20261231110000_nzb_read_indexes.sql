CREATE INDEX IF NOT EXISTS nzb_approved_title_episode_idx
 ON nzb_releases (title_group_id,season,episode,id)
 WHERE deleted_at IS NULL AND status='approved';
CREATE INDEX IF NOT EXISTS nzb_staff_emoji_order_idx ON emojis(sort_order,id);
CREATE INDEX IF NOT EXISTS nzb_staff_badge_order_idx ON user_badges(sort_order,id);
CREATE INDEX IF NOT EXISTS nzb_staff_reaction_emoji_idx ON forum_post_reactions(emoji_id);
