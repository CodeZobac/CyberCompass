ALTER TABLE simulation_sessions
    DROP CONSTRAINT IF EXISTS simulation_sessions_expected_post_count_check;

ALTER TABLE simulation_sessions
    ADD CONSTRAINT simulation_sessions_expected_post_count_check
        CHECK (expected_post_count IN (3, 5, 8));
