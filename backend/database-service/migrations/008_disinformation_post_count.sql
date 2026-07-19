ALTER TABLE simulation_sessions
    ADD COLUMN IF NOT EXISTS expected_post_count SMALLINT NOT NULL DEFAULT 8
        CHECK (expected_post_count BETWEEN 5 AND 8);
