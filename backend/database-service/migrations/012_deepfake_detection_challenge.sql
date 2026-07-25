-- Interactive deepfake media challenges, immutable attempts, and localized clues.

CREATE TABLE deepfake_media (
  challenge_id UUID PRIMARY KEY REFERENCES challenges(id) ON DELETE CASCADE,
  media_kind TEXT NOT NULL CHECK (media_kind IN ('audio', 'video')),
  asset_path TEXT NOT NULL,
  mime_type TEXT NOT NULL,
  duration_ms INT NOT NULL CHECK (duration_ms > 0 AND duration_ms <= 300000),
  time_limit_seconds INT NOT NULL CHECK (time_limit_seconds BETWEEN 15 AND 180),
  creation_method TEXT NOT NULL,
  analysis_metadata JSONB NOT NULL DEFAULT '{}',
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE deepfake_media_i18n (
  challenge_id UUID NOT NULL REFERENCES deepfake_media(challenge_id) ON DELETE CASCADE,
  locale TEXT NOT NULL,
  transcript TEXT,
  captions_path TEXT,
  PRIMARY KEY (challenge_id, locale)
);

CREATE TABLE deepfake_indicators (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  challenge_id UUID NOT NULL REFERENCES challenges(id) ON DELETE CASCADE,
  supports_verdict TEXT NOT NULL CHECK (supports_verdict IN ('real', 'deepfake', 'neutral')),
  is_present BOOLEAN NOT NULL,
  order_index INT NOT NULL DEFAULT 0,
  UNIQUE (challenge_id, order_index)
);

CREATE TABLE deepfake_indicators_i18n (
  indicator_id UUID NOT NULL REFERENCES deepfake_indicators(id) ON DELETE CASCADE,
  locale TEXT NOT NULL,
  label TEXT NOT NULL,
  tooltip TEXT NOT NULL,
  explanation TEXT NOT NULL,
  PRIMARY KEY (indicator_id, locale)
);

CREATE TABLE deepfake_attempts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  client_attempt_id UUID NOT NULL,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  challenge_id UUID NOT NULL REFERENCES challenges(id) ON DELETE CASCADE,
  selected_option_id UUID REFERENCES challenge_options(id) ON DELETE SET NULL,
  timed_out BOOLEAN NOT NULL DEFAULT false,
  elapsed_ms INT NOT NULL CHECK (elapsed_ms >= 0),
  is_correct BOOLEAN NOT NULL,
  score SMALLINT NOT NULL CHECK (score IN (0, 100)),
  confidence_after SMALLINT NOT NULL CHECK (confidence_after BETWEEN 0 AND 100),
  locale TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  UNIQUE (user_id, client_attempt_id)
);

CREATE TABLE deepfake_attempt_indicators (
  attempt_id UUID NOT NULL REFERENCES deepfake_attempts(id) ON DELETE CASCADE,
  indicator_id UUID NOT NULL REFERENCES deepfake_indicators(id) ON DELETE CASCADE,
  PRIMARY KEY (attempt_id, indicator_id)
);

CREATE INDEX idx_deepfake_attempts_user_recent
  ON deepfake_attempts (user_id, created_at DESC);
CREATE INDEX idx_deepfake_indicators_challenge
  ON deepfake_indicators (challenge_id, order_index);

INSERT INTO challenge_categories (id, name, slug, description)
VALUES (
  'd0000000-0000-4000-8000-000000000001',
  'Deepfakes',
  'deepfakes',
  'Learn to recognize manipulated audio and video'
)
ON CONFLICT (slug) DO NOTHING;

WITH category AS (
  SELECT id FROM challenge_categories WHERE slug = 'deepfakes'
), seed(id, title, description, difficulty, order_index) AS (
  VALUES
    ('d1000000-0000-4000-8000-000000000001'::uuid, 'Abrupt synthetic voice', 'Listen for obvious timing and pitch artifacts.', 1, 1),
    ('d1000000-0000-4000-8000-000000000002'::uuid, 'Unedited studio greeting', 'Check whether natural pauses and room tone remain consistent.', 1, 2),
    ('d1000000-0000-4000-8000-000000000003'::uuid, 'Looped facial motion', 'Inspect repeated motion and unstable facial boundaries.', 2, 3),
    ('d1000000-0000-4000-8000-000000000004'::uuid, 'Natural interview excerpt', 'Look for coherent motion, lighting, and speech rhythm.', 2, 4),
    ('d1000000-0000-4000-8000-000000000005'::uuid, 'Cloned voice with clean audio', 'Listen for breath, cadence, and overly even delivery.', 3, 5),
    ('d1000000-0000-4000-8000-000000000006'::uuid, 'Compressed authentic voice', 'Separate compression damage from synthesis artifacts.', 3, 6),
    ('d1000000-0000-4000-8000-000000000007'::uuid, 'Refined lip-sync manipulation', 'Compare mouth shapes, phonemes, and nearby skin texture.', 4, 7),
    ('d1000000-0000-4000-8000-000000000008'::uuid, 'Authentic low-light video', 'Avoid mistaking low-light noise for generated content.', 4, 8),
    ('d1000000-0000-4000-8000-000000000009'::uuid, 'Sophisticated voice clone', 'Use several weak signals rather than one dramatic clue.', 5, 9),
    ('d1000000-0000-4000-8000-000000000010'::uuid, 'Sophisticated face synthesis', 'Check temporal consistency, reflections, and micro-motion.', 5, 10)
)
INSERT INTO challenges
  (id, category_id, title, description, difficulty, order_index, is_published, published_at)
SELECT seed.id, category.id, seed.title, seed.description, seed.difficulty,
       seed.order_index, true, NOW()
FROM seed CROSS JOIN category
ON CONFLICT (id) DO NOTHING;

INSERT INTO challenges_i18n (id, challenge_id, locale, title, description)
SELECT gen_random_uuid(), id, 'pt',
  CASE order_index
    WHEN 1 THEN 'Voz sintética abrupta'
    WHEN 2 THEN 'Saudação de estúdio sem edição'
    WHEN 3 THEN 'Movimento facial repetido'
    WHEN 4 THEN 'Excerto de entrevista natural'
    WHEN 5 THEN 'Voz clonada com áudio limpo'
    WHEN 6 THEN 'Voz autêntica comprimida'
    WHEN 7 THEN 'Manipulação labial refinada'
    WHEN 8 THEN 'Vídeo autêntico com pouca luz'
    WHEN 9 THEN 'Clone de voz sofisticado'
    ELSE 'Síntese facial sofisticada'
  END,
  CASE WHEN order_index % 2 = 1
    THEN 'Analise vários sinais antes de decidir se o conteúdo foi gerado.'
    ELSE 'Distinga limitações normais de gravação de sinais de geração artificial.'
  END
FROM challenges
WHERE id::text LIKE 'd1000000-0000-4000-8000-%'
ON CONFLICT (challenge_id, locale) DO NOTHING;

WITH challenge_truth(challenge_id, truth) AS (
  VALUES
    ('d1000000-0000-4000-8000-000000000001'::uuid, 'deepfake'),
    ('d1000000-0000-4000-8000-000000000002'::uuid, 'real'),
    ('d1000000-0000-4000-8000-000000000003'::uuid, 'deepfake'),
    ('d1000000-0000-4000-8000-000000000004'::uuid, 'real'),
    ('d1000000-0000-4000-8000-000000000005'::uuid, 'deepfake'),
    ('d1000000-0000-4000-8000-000000000006'::uuid, 'real'),
    ('d1000000-0000-4000-8000-000000000007'::uuid, 'deepfake'),
    ('d1000000-0000-4000-8000-000000000008'::uuid, 'real'),
    ('d1000000-0000-4000-8000-000000000009'::uuid, 'deepfake'),
    ('d1000000-0000-4000-8000-000000000010'::uuid, 'deepfake')
), option_seed AS (
  SELECT challenge_id, truth, verdict,
         CASE verdict WHEN 'real' THEN 'Real' ELSE 'Deepfake' END AS content
  FROM challenge_truth CROSS JOIN (VALUES ('real'), ('deepfake')) AS verdicts(verdict)
), inserted AS (
  INSERT INTO challenge_options (id, challenge_id, content, is_correct)
  SELECT gen_random_uuid(), challenge_id, content, verdict = truth
  FROM option_seed
  RETURNING id, challenge_id, content
)
INSERT INTO challenge_options_i18n (id, option_id, locale, content)
SELECT gen_random_uuid(), id, 'pt',
       CASE content WHEN 'Real' THEN 'Real' ELSE 'Deepfake' END
FROM inserted;

INSERT INTO deepfake_media
  (challenge_id, media_kind, asset_path, mime_type, duration_ms, time_limit_seconds, creation_method, analysis_metadata)
VALUES
  ('d1000000-0000-4000-8000-000000000001', 'audio', '/media/deepfakes/audio-01.wav', 'audio/wav', 8000, 60, 'voice cloning', '{"codec":"pcm_s16le","sample_rate":16000,"channels":1}'),
  ('d1000000-0000-4000-8000-000000000002', 'audio', '/media/deepfakes/audio-02.wav', 'audio/wav', 8000, 60, 'authentic recording', '{"codec":"pcm_s16le","sample_rate":16000,"channels":1}'),
  ('d1000000-0000-4000-8000-000000000003', 'video', '/media/deepfakes/video-03.webm', 'video/webm', 8000, 50, 'face reenactment', '{"codec":"vp9","width":640,"height":360,"fps":24}'),
  ('d1000000-0000-4000-8000-000000000004', 'video', '/media/deepfakes/video-04.webm', 'video/webm', 8000, 50, 'authentic recording', '{"codec":"vp9","width":640,"height":360,"fps":24}'),
  ('d1000000-0000-4000-8000-000000000005', 'audio', '/media/deepfakes/audio-05.wav', 'audio/wav', 8000, 40, 'voice cloning', '{"codec":"pcm_s16le","sample_rate":16000,"channels":1}'),
  ('d1000000-0000-4000-8000-000000000006', 'audio', '/media/deepfakes/audio-06.wav', 'audio/wav', 8000, 40, 'authentic compressed recording', '{"codec":"pcm_s16le","sample_rate":16000,"channels":1}'),
  ('d1000000-0000-4000-8000-000000000007', 'video', '/media/deepfakes/video-07.webm', 'video/webm', 8000, 35, 'neural lip sync', '{"codec":"vp9","width":640,"height":360,"fps":24}'),
  ('d1000000-0000-4000-8000-000000000008', 'video', '/media/deepfakes/video-08.webm', 'video/webm', 8000, 35, 'authentic low-light recording', '{"codec":"vp9","width":640,"height":360,"fps":24}'),
  ('d1000000-0000-4000-8000-000000000009', 'audio', '/media/deepfakes/audio-09.wav', 'audio/wav', 8000, 30, 'neural voice cloning', '{"codec":"pcm_s16le","sample_rate":24000,"channels":1}'),
  ('d1000000-0000-4000-8000-000000000010', 'video', '/media/deepfakes/video-10.webm', 'video/webm', 8000, 30, 'face synthesis', '{"codec":"vp9","width":640,"height":360,"fps":24}');

INSERT INTO deepfake_media_i18n (challenge_id, locale, transcript)
SELECT challenge_id, locale,
  CASE locale
    WHEN 'pt' THEN 'Este conteúdo curto foi criado exclusivamente para formação em literacia mediática.'
    ELSE 'This short content was created exclusively for media-literacy training.'
  END
FROM deepfake_media CROSS JOIN (VALUES ('en'), ('pt')) locales(locale);

WITH seeded AS (
  INSERT INTO deepfake_indicators (id, challenge_id, supports_verdict, is_present, order_index)
  SELECT gen_random_uuid(), media.challenge_id,
         CASE clue.order_index WHEN 1 THEN 'deepfake' WHEN 2 THEN 'real' ELSE 'neutral' END,
         CASE
           WHEN clue.order_index = 1 THEN EXISTS (
             SELECT 1 FROM challenge_options option
             WHERE option.challenge_id = media.challenge_id
               AND option.is_correct AND option.content = 'Deepfake'
           )
           WHEN clue.order_index = 2 THEN EXISTS (
             SELECT 1 FROM challenge_options option
             WHERE option.challenge_id = media.challenge_id
               AND option.is_correct AND option.content = 'Real'
           )
           ELSE false
         END,
         clue.order_index
  FROM deepfake_media media CROSS JOIN (VALUES (1), (2), (3)) clue(order_index)
  RETURNING id, challenge_id, order_index
)
INSERT INTO deepfake_indicators_i18n (indicator_id, locale, label, tooltip, explanation)
SELECT seeded.id, locale,
  CASE
    WHEN locale = 'pt' AND order_index = 1 THEN 'Ritmo ou movimento demasiado uniforme'
    WHEN locale = 'pt' AND order_index = 2 THEN 'Variação natural e consistente'
    WHEN locale = 'pt' THEN 'Compressão ou ruído de gravação'
    WHEN order_index = 1 THEN 'Overly uniform timing or motion'
    WHEN order_index = 2 THEN 'Natural, consistent variation'
    ELSE 'Compression or recording noise'
  END,
  CASE
    WHEN locale = 'pt' AND order_index = 1 AND media.media_kind = 'audio' THEN 'A clonagem de voz aprende timbre e cadência, mas pode produzir pausas, respiração ou entoação demasiado regulares.'
    WHEN locale = 'pt' AND order_index = 1 THEN 'A troca facial e a sincronização labial podem deixar transições instáveis entre boca, pele, luz e movimento.'
    WHEN locale = 'pt' AND order_index = 2 THEN 'Gravações reais tendem a preservar variação temporal coerente, embora isso nunca seja prova isolada.'
    WHEN locale = 'pt' THEN 'Compressão, pouca luz e microfones fracos também criam artefactos em conteúdo real.'
    WHEN order_index = 1 AND media.media_kind = 'audio' THEN 'Voice cloning learns timbre and cadence but may produce overly regular pauses, breathing, or intonation.'
    WHEN order_index = 1 THEN 'Face swaps and neural lip sync can leave unstable transitions between the mouth, skin, lighting, and motion.'
    WHEN order_index = 2 THEN 'Authentic recordings tend to preserve coherent temporal variation, although that is never proof by itself.'
    ELSE 'Compression, low light, and poor microphones also create artifacts in authentic content.'
  END,
  CASE
    WHEN locale = 'pt' AND order_index = 1 THEN 'A geração pode suavizar pausas, microexpressões ou transições.'
    WHEN locale = 'pt' AND order_index = 2 THEN 'Variações coerentes de respiração, luz ou movimento apoiam uma origem real.'
    WHEN locale = 'pt' THEN 'Compressão pode imitar artefactos; não a trate isoladamente como prova.'
    WHEN order_index = 1 THEN 'Generation can smooth pauses, micro-expressions, or transitions.'
    WHEN order_index = 2 THEN 'Coherent breathing, lighting, or motion variation supports an authentic origin.'
    ELSE 'Compression can resemble artifacts; never treat it alone as proof.'
  END
FROM seeded
JOIN deepfake_media media ON media.challenge_id = seeded.challenge_id
CROSS JOIN (VALUES ('en'), ('pt')) locales(locale);
