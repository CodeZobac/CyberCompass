-- Add NOT NULL constraints to columns that have defaults but are missing NOT NULL.
-- SQLx compile-time checking treats these as nullable, causing type mismatches.

-- challenge_categories
ALTER TABLE challenge_categories ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE challenge_categories ALTER COLUMN updated_at SET NOT NULL;

-- challenges
ALTER TABLE challenges ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE challenges ALTER COLUMN updated_at SET NOT NULL;

-- challenge_options
ALTER TABLE challenge_options ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE challenge_options ALTER COLUMN updated_at SET NOT NULL;

-- challenges_i18n
ALTER TABLE challenges_i18n ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE challenges_i18n ALTER COLUMN updated_at SET NOT NULL;

-- challenge_options_i18n
ALTER TABLE challenge_options_i18n ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE challenge_options_i18n ALTER COLUMN updated_at SET NOT NULL;

-- user_challenge_progress
ALTER TABLE user_challenge_progress ALTER COLUMN is_completed SET NOT NULL;
ALTER TABLE user_challenge_progress ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE user_challenge_progress ALTER COLUMN updated_at SET NOT NULL;

-- anonymous_progress
ALTER TABLE anonymous_progress ALTER COLUMN is_completed SET NOT NULL;
ALTER TABLE anonymous_progress ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE anonymous_progress ALTER COLUMN updated_at SET NOT NULL;

-- user_achievements
ALTER TABLE user_achievements ALTER COLUMN earned_at SET NOT NULL;
ALTER TABLE user_achievements ALTER COLUMN metadata SET NOT NULL;
ALTER TABLE user_achievements ALTER COLUMN created_at SET NOT NULL;

-- profile_share_links
ALTER TABLE profile_share_links ALTER COLUMN is_active SET NOT NULL;
ALTER TABLE profile_share_links ALTER COLUMN view_count SET NOT NULL;
ALTER TABLE profile_share_links ALTER COLUMN created_at SET NOT NULL;

-- admin_users
ALTER TABLE admin_users ALTER COLUMN is_root_admin SET NOT NULL;
ALTER TABLE admin_users ALTER COLUMN can_manage_admins SET NOT NULL;
ALTER TABLE admin_users ALTER COLUMN created_at SET NOT NULL;

-- pending_challenges
ALTER TABLE pending_challenges ALTER COLUMN submitted_at SET NOT NULL;

-- progress_sync_log
ALTER TABLE progress_sync_log ALTER COLUMN created_at SET NOT NULL;

-- users
ALTER TABLE users ALTER COLUMN created_at SET NOT NULL;
ALTER TABLE users ALTER COLUMN updated_at SET NOT NULL;
