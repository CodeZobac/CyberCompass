-- Draft/published lifecycle for administrator-managed challenges.
-- Existing content predates drafts and must remain visible after this migration.
ALTER TABLE challenges
  ADD COLUMN IF NOT EXISTS is_published BOOLEAN NOT NULL DEFAULT false,
  ADD COLUMN IF NOT EXISTS published_at TIMESTAMPTZ;

UPDATE challenges
SET is_published = true,
    published_at = COALESCE(published_at, created_at)
WHERE is_published = false;

CREATE INDEX IF NOT EXISTS idx_challenges_public_catalog
  ON challenges (category_id, order_index)
  WHERE is_published = true;

CREATE UNIQUE INDEX IF NOT EXISTS idx_admin_users_user_id
  ON admin_users (user_id);

ALTER TABLE pending_challenges
  DROP CONSTRAINT IF EXISTS pending_challenges_status_check;

-- Approved rows are legacy review records; the v1 workflow removes them after
-- successfully creating the live challenge.
DELETE FROM pending_challenges WHERE status = 'approved';
UPDATE pending_challenges SET status = 'rejected'
WHERE status NOT IN ('pending', 'rejected');

ALTER TABLE pending_challenges
  ADD CONSTRAINT pending_challenges_status_check
  CHECK (status IN ('pending', 'rejected'));

ALTER TABLE pending_challenges
  DROP CONSTRAINT IF EXISTS pending_challenges_assigned_category_id_fkey;
ALTER TABLE pending_challenges
  ADD CONSTRAINT pending_challenges_assigned_category_id_fkey
  FOREIGN KEY (assigned_category_id) REFERENCES challenge_categories(id) ON DELETE SET NULL;

-- Replacing an option during an administrative edit must not be blocked by a
-- historical answer. The challenge progress remains, while its old selection
-- is cleared.
ALTER TABLE user_challenge_progress
  DROP CONSTRAINT IF EXISTS user_challenge_progress_selected_option_id_fkey;
ALTER TABLE user_challenge_progress
  ADD CONSTRAINT user_challenge_progress_selected_option_id_fkey
  FOREIGN KEY (selected_option_id) REFERENCES challenge_options(id) ON DELETE SET NULL;

ALTER TABLE anonymous_progress
  DROP CONSTRAINT IF EXISTS anonymous_progress_selected_option_id_fkey;
ALTER TABLE anonymous_progress
  ADD CONSTRAINT anonymous_progress_selected_option_id_fkey
  FOREIGN KEY (selected_option_id) REFERENCES challenge_options(id) ON DELETE SET NULL;

ALTER TABLE admin_users
  DROP CONSTRAINT IF EXISTS admin_users_added_by_admin_id_fkey;
ALTER TABLE admin_users
  ADD CONSTRAINT admin_users_added_by_admin_id_fkey
  FOREIGN KEY (added_by_admin_id) REFERENCES admin_users(id) ON DELETE SET NULL;

ALTER TABLE pending_challenges
  DROP CONSTRAINT IF EXISTS pending_challenges_reviewed_by_admin_id_fkey;
ALTER TABLE pending_challenges
  ADD CONSTRAINT pending_challenges_reviewed_by_admin_id_fkey
  FOREIGN KEY (reviewed_by_admin_id) REFERENCES admin_users(id) ON DELETE SET NULL;
