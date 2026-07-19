ALTER TABLE simulation_sessions
    ADD COLUMN IF NOT EXISTS intervention_count SMALLINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS calibration_report JSONB;
