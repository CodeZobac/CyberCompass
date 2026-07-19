CREATE TABLE IF NOT EXISTS simulation_sessions (
    id UUID PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    scenario_id TEXT NOT NULL CHECK (scenario_id IN ('social_media', 'gaming', 'messaging')),
    difficulty_level SMALLINT NOT NULL DEFAULT 1 CHECK (difficulty_level BETWEEN 1 AND 5),
    emotional_intensity SMALLINT NOT NULL DEFAULT 50 CHECK (emotional_intensity BETWEEN 0 AND 100),
    competency_score SMALLINT NOT NULL DEFAULT 0 CHECK (competency_score BETWEEN 0 AND 100),
    status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'completed', 'abandoned')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS simulation_sessions_user_id_idx
    ON simulation_sessions(user_id, created_at DESC);
