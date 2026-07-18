-- Change users.id from UUID to TEXT to support OAuth provider IDs (e.g., Google's numeric sub)
-- and all FK columns that reference it.

-- Step 1: Drop all foreign key constraints that reference users.id or admin_users.id
ALTER TABLE accounts DROP CONSTRAINT IF EXISTS accounts_user_id_fkey;
ALTER TABLE sessions DROP CONSTRAINT IF EXISTS sessions_user_id_fkey;
ALTER TABLE user_challenge_progress DROP CONSTRAINT IF EXISTS user_challenge_progress_user_id_fkey;
ALTER TABLE user_achievements DROP CONSTRAINT IF EXISTS user_achievements_user_id_fkey;
ALTER TABLE profile_share_links DROP CONSTRAINT IF EXISTS profile_share_links_user_id_fkey;
ALTER TABLE admin_users DROP CONSTRAINT IF EXISTS admin_users_user_id_fkey;
ALTER TABLE pending_challenges DROP CONSTRAINT IF EXISTS pending_challenges_submitted_by_user_id_fkey;
ALTER TABLE progress_sync_log DROP CONSTRAINT IF EXISTS progress_sync_log_user_id_fkey;
ALTER TABLE user_learning_paths DROP CONSTRAINT IF EXISTS user_learning_paths_user_id_fkey;
ALTER TABLE progress_snapshots DROP CONSTRAINT IF EXISTS progress_snapshots_user_id_fkey;

-- Drop the self-referential FK on admin_users.added_by_admin_id (stays UUID, no type change needed)
-- This constraint doesn't need to be dropped since added_by_admin_id stays UUID

-- Step 2: Alter column types from UUID to TEXT
-- NOTE: admin_users.added_by_admin_id stays UUID because it references admin_users.id (still UUID)
ALTER TABLE users ALTER COLUMN id TYPE TEXT USING id::text;
ALTER TABLE accounts ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE sessions ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE user_challenge_progress ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE user_achievements ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE profile_share_links ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE admin_users ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE pending_challenges ALTER COLUMN submitted_by_user_id TYPE TEXT USING submitted_by_user_id::text;
ALTER TABLE progress_sync_log ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE user_learning_paths ALTER COLUMN user_id TYPE TEXT USING user_id::text;
ALTER TABLE progress_snapshots ALTER COLUMN user_id TYPE TEXT USING user_id::text;

-- Step 3: Remove the DEFAULT gen_random_uuid() from users.id (now TEXT, ID comes from OAuth provider)
ALTER TABLE users ALTER COLUMN id DROP DEFAULT;

-- Step 4: Recreate all foreign key constraints
ALTER TABLE accounts ADD CONSTRAINT accounts_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
ALTER TABLE sessions ADD CONSTRAINT sessions_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
ALTER TABLE user_challenge_progress ADD CONSTRAINT user_challenge_progress_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
ALTER TABLE user_achievements ADD CONSTRAINT user_achievements_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
ALTER TABLE profile_share_links ADD CONSTRAINT profile_share_links_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
ALTER TABLE admin_users ADD CONSTRAINT admin_users_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
ALTER TABLE pending_challenges ADD CONSTRAINT pending_challenges_submitted_by_user_id_fkey FOREIGN KEY (submitted_by_user_id) REFERENCES users(id);
ALTER TABLE progress_sync_log ADD CONSTRAINT progress_sync_log_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id);
ALTER TABLE user_learning_paths ADD CONSTRAINT user_learning_paths_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;
ALTER TABLE progress_snapshots ADD CONSTRAINT progress_snapshots_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE;

-- No need to recreate the self-referential FK on admin_users.added_by_admin_id (it was never dropped)
