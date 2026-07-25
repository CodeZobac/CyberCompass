-- Replace procedural fixtures with admin-managed, consented bilingual media packs.
UPDATE challenges
SET is_published = false, published_at = NULL, updated_at = NOW()
WHERE id::text LIKE 'd1000000-0000-4000-8000-%';

ALTER TABLE deepfake_media ALTER COLUMN asset_path DROP NOT NULL;
ALTER TABLE challenges ADD COLUMN IF NOT EXISTS deepfake_pack_id UUID;

CREATE TABLE deepfake_content_packs (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'published')),
  expected_case_count SMALLINT NOT NULL DEFAULT 10 CHECK (expected_case_count = 10),
  created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  published_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  published_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE challenges
  ADD CONSTRAINT challenges_deepfake_pack_id_fkey
  FOREIGN KEY (deepfake_pack_id) REFERENCES deepfake_content_packs(id) ON DELETE CASCADE;

CREATE TABLE deepfake_media_assets (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  object_key TEXT NOT NULL UNIQUE,
  original_filename TEXT NOT NULL,
  media_kind TEXT NOT NULL CHECK (media_kind IN ('audio', 'video')),
  mime_type TEXT NOT NULL,
  size_bytes BIGINT NOT NULL CHECK (size_bytes > 0),
  status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'ready', 'rejected')),
  sha256 TEXT,
  duration_ms INT,
  width INT,
  height INT,
  codec TEXT,
  created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE RESTRICT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  finalized_at TIMESTAMPTZ
);

CREATE TABLE deepfake_media_variants (
  challenge_id UUID NOT NULL REFERENCES challenges(id) ON DELETE CASCADE,
  locale TEXT NOT NULL CHECK (locale IN ('en', 'pt')),
  asset_id UUID NOT NULL UNIQUE REFERENCES deepfake_media_assets(id) ON DELETE RESTRICT,
  transcript TEXT NOT NULL,
  PRIMARY KEY (challenge_id, locale)
);

CREATE TABLE deepfake_content_provenance (
  challenge_id UUID PRIMARY KEY REFERENCES challenges(id) ON DELETE CASCADE,
  contributor_alias TEXT NOT NULL,
  consent_date DATE NOT NULL,
  consent_reference TEXT NOT NULL,
  allowed_uses TEXT NOT NULL,
  admin_attested BOOLEAN NOT NULL DEFAULT false,
  source_kind TEXT NOT NULL CHECK (source_kind IN ('authentic', 'externally_generated')),
  generation_tool TEXT,
  generation_model TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CHECK (source_kind = 'authentic' OR (generation_tool IS NOT NULL AND generation_model IS NOT NULL))
);

CREATE INDEX idx_deepfake_packs_status ON deepfake_content_packs(status, created_at DESC);
CREATE INDEX idx_deepfake_assets_status ON deepfake_media_assets(status, created_at DESC);
