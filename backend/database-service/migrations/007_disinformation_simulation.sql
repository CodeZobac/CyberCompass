ALTER TABLE simulation_sessions
    DROP CONSTRAINT IF EXISTS simulation_sessions_scenario_id_check;

ALTER TABLE simulation_sessions
    ADD COLUMN IF NOT EXISTS simulation_type TEXT NOT NULL DEFAULT 'cyberbullying'
        CHECK (simulation_type IN ('cyberbullying', 'disinformation')),
    ADD COLUMN IF NOT EXISTS challenge_id UUID REFERENCES challenges(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS simulation_locale TEXT NOT NULL DEFAULT 'en'
        CHECK (simulation_locale IN ('en', 'pt')),
    ADD COLUMN IF NOT EXISTS longest_streak SMALLINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS harmful_amplification SMALLINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS result_report JSONB;

CREATE TABLE IF NOT EXISTS disinformation_interactions (
    id UUID PRIMARY KEY,
    session_id UUID NOT NULL REFERENCES simulation_sessions(id) ON DELETE CASCADE,
    post_id TEXT NOT NULL,
    sequence SMALLINT NOT NULL CHECK (sequence BETWEEN 1 AND 8),
    credibility TEXT NOT NULL CHECK (credibility IN ('misleading', 'credible', 'ambiguous')),
    action TEXT NOT NULL CHECK (action IN ('scroll_past', 'report', 'like', 'share')),
    elapsed_ms INTEGER NOT NULL CHECK (elapsed_ms BETWEEN 0 AND 3600000),
    base_score SMALLINT NOT NULL CHECK (base_score BETWEEN 0 AND 100),
    streak SMALLINT NOT NULL CHECK (streak BETWEEN 0 AND 8),
    streak_bonus SMALLINT NOT NULL CHECK (streak_bonus BETWEEN 0 AND 20),
    item_score SMALLINT NOT NULL CHECK (item_score BETWEEN 0 AND 100),
    amplification_delta SMALLINT NOT NULL CHECK (amplification_delta BETWEEN -20 AND 20),
    explanation TEXT NOT NULL,
    cues JSONB NOT NULL DEFAULT '[]'::jsonb,
    post_snapshot JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (session_id, post_id),
    UNIQUE (session_id, sequence)
);

CREATE INDEX IF NOT EXISTS disinformation_interactions_session_idx
    ON disinformation_interactions(session_id, sequence);

INSERT INTO challenge_categories (id, name, slug, description)
VALUES ('50000000-0000-4000-8000-000000000001', 'Disinformation', 'disinformation', 'Identifying and responding to false information online')
ON CONFLICT (slug) DO NOTHING;

INSERT INTO challenges (id, category_id, title, description, difficulty, order_index)
SELECT seed.id, category.id, seed.title, seed.description, seed.difficulty, seed.order_index
FROM challenge_categories category
CROSS JOIN (VALUES
    ('51000000-0000-4000-8000-000000000001'::uuid, 'Health claims', 'Assess viral wellness and public-health claims.', 2, 1),
    ('51000000-0000-4000-8000-000000000002'::uuid, 'Political narratives', 'Check sources and framing in a fictional civic setting.', 3, 2),
    ('51000000-0000-4000-8000-000000000003'::uuid, 'Conspiracy theories', 'Recognize unsupported connections and manipulative evidence.', 4, 3)
) AS seed(id, title, description, difficulty, order_index)
WHERE category.slug = 'disinformation'
ON CONFLICT (id) DO NOTHING;

INSERT INTO challenges_i18n (id, challenge_id, locale, title, description)
VALUES
    ('52000000-0000-4000-8000-000000000001', '51000000-0000-4000-8000-000000000001', 'pt', 'Alegações de saúde', 'Avalie alegações virais sobre bem-estar e saúde pública.'),
    ('52000000-0000-4000-8000-000000000002', '51000000-0000-4000-8000-000000000002', 'pt', 'Narrativas políticas', 'Verifique fontes e enquadramentos num contexto cívico fictício.'),
    ('52000000-0000-4000-8000-000000000003', '51000000-0000-4000-8000-000000000003', 'pt', 'Teorias da conspiração', 'Reconheça ligações sem provas e evidência manipuladora.')
ON CONFLICT (challenge_id, locale) DO NOTHING;
