ALTER TABLE simulation_sessions
    ADD COLUMN IF NOT EXISTS completed_at TIMESTAMPTZ;

UPDATE simulation_sessions
SET completed_at = updated_at
WHERE status = 'completed' AND completed_at IS NULL;

-- These sessions contain no recoverable state/report. Preserve them for audit
-- history, but stop presenting them as resumable work.
UPDATE simulation_sessions session
SET status = 'abandoned', updated_at = NOW()
WHERE status = 'active'
  AND (
    (simulation_type = 'cyberbullying' AND encrypted_state IS NULL)
    OR
    (simulation_type = 'disinformation' AND (
      SELECT COUNT(*) FROM disinformation_interactions interaction
      WHERE interaction.session_id = session.id
    ) < expected_post_count)
  );

CREATE UNIQUE INDEX IF NOT EXISTS simulation_sessions_one_active_type_idx
    ON simulation_sessions(user_id, simulation_type)
    WHERE status = 'active';

CREATE UNIQUE INDEX IF NOT EXISTS user_achievements_unique_milestone_idx
    ON user_achievements(user_id, achievement_type, achievement_name);

INSERT INTO user_achievements
    (user_id, achievement_type, achievement_name, achievement_description, metadata)
SELECT DISTINCT ON (user_id)
    user_id,
    'milestone',
    'first_simulation',
    'Completed a first simulation',
    '{"key":"first_simulation","source":"simulation"}'::jsonb
FROM simulation_sessions
WHERE status = 'completed'
ORDER BY user_id, completed_at NULLS LAST
ON CONFLICT (user_id, achievement_type, achievement_name) DO NOTHING;

INSERT INTO user_achievements
    (user_id, achievement_type, achievement_name, achievement_description, metadata)
SELECT DISTINCT ON (user_id)
    user_id,
    'milestone',
    'strong_simulation_score',
    'Scored 80 or higher in a simulation',
    '{"key":"strong_simulation_score","source":"simulation"}'::jsonb
FROM simulation_sessions
WHERE status = 'completed' AND competency_score >= 80
ORDER BY user_id, competency_score DESC
ON CONFLICT (user_id, achievement_type, achievement_name) DO NOTHING;

INSERT INTO user_achievements
    (user_id, achievement_type, achievement_name, achievement_description, metadata)
SELECT DISTINCT ON (user_id)
    user_id,
    'milestone',
    'signal_guardian',
    'Built a detection streak without harmful amplification',
    '{"key":"signal_guardian","source":"simulation"}'::jsonb
FROM simulation_sessions
WHERE status = 'completed'
  AND simulation_type = 'disinformation'
  AND longest_streak >= 3
  AND harmful_amplification <= 0
ORDER BY user_id, longest_streak DESC
ON CONFLICT (user_id, achievement_type, achievement_name) DO NOTHING;
