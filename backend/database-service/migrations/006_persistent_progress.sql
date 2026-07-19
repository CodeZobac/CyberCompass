CREATE TABLE IF NOT EXISTS challenge_choice_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    client_event_id UUID NOT NULL UNIQUE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    challenge_id UUID NOT NULL REFERENCES challenges(id) ON DELETE CASCADE,
    selected_option_id UUID NOT NULL REFERENCES challenge_options(id),
    is_correct BOOLEAN NOT NULL,
    device_id TEXT NOT NULL,
    occurred_at TIMESTAMPTZ NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS challenge_choice_history_user_time_idx
    ON challenge_choice_history(user_id, occurred_at DESC);
CREATE INDEX IF NOT EXISTS challenge_choice_history_challenge_idx
    ON challenge_choice_history(user_id, challenge_id, occurred_at DESC);

ALTER TABLE progress_sync_log
    ADD COLUMN IF NOT EXISTS device_id TEXT,
    ADD COLUMN IF NOT EXISTS failed_count INT NOT NULL DEFAULT 0;

ALTER TABLE simulation_sessions
    ADD COLUMN IF NOT EXISTS turn_number SMALLINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS active_role TEXT,
    ADD COLUMN IF NOT EXISTS paused BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN IF NOT EXISTS safety_pause JSONB,
    ADD COLUMN IF NOT EXISTS encrypted_state TEXT,
    ADD COLUMN IF NOT EXISTS encryption_key_version SMALLINT,
    ADD COLUMN IF NOT EXISTS state_updated_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS simulation_sessions_active_user_idx
    ON simulation_sessions(user_id, updated_at DESC) WHERE status = 'active';
