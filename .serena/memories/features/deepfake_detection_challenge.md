# Interactive Deepfake Detection Challenge

## Architecture
- Authenticated learner UI lives at `/[locale]/deepfakes`. Browser REST calls use Next route handlers under `/api/deepfakes`; the database service owns truth, immutable attempts, scoring, confidence, adaptation, and media authorization.
- The AI service owns registered `analyze_media_metadata` and `adaptive_deepfake_difficulty` tools, authoritative attempt-context retrieval, streamed coaching, deterministic fallback, and privacy-preserving personal feature analysis.
- Admin content production lives at `/[locale]/admin/deepfakes`. Browser calls stay behind `/api/admin/deepfake-packs/**`; database mutations and S3 signing stay in the database service.

## Content packs and storage
- Migration 012 creates the challenge/indicator/attempt domain. Migration 013 immediately unpublishes the old deterministic fixture IDs, adds `deepfake_content_packs`, `deepfake_media_assets`, `deepfake_media_variants`, `deepfake_content_provenance`, and `challenges.deepfake_pack_id`, and permits cloud-only media by making the legacy asset path nullable.
- Procedural beep/noise assets are not shipped. With no published reviewed pack, the learner UI shows a localized content-preparation state instead of pretending the lab is complete.
- A publishable pack has exactly 10 cases: one audio and one video at each difficulty 1-5, exactly five authentic and five deepfake verdicts, admin-attested provenance for every case, and ready EN/PT assets for every case (20 assets total).
- Admins create case metadata, bilingual transcripts and at least three bilingual clues, contributor alias/consent reference/date/permitted uses, and external generator tool/model details where applicable. Publication is a single atomic admin action and records the publisher.
- Media is stored in a private S3-compatible bucket under opaque `deepfake-packs/` keys. The browser receives a 10-minute signed PUT; the backend downloads and inspects the result with ffprobe, bounds size/duration/resolution, hashes it, and only then marks it ready. Learner playback uses authenticated same-origin routes and a 15-minute signed GET redirect.
- Allowed upload formats: MP3 audio, 5-60 seconds, <=25 MB; MP4 video, 5-90 seconds, <=1920x1080, <=100 MB. A replacement upload does not expose the bucket key to learner catalog DTOs.

## Public contracts
- Learner GET response includes `challenges`, `recommendedDifficulty`, nullable `confidenceScore`, and `attemptCount`; DTOs never expose correctness, indicator presence, creation method, provenance, or bucket keys.
- Verdict POST accepts camelCase `clientAttemptId`, `challengeId`, nullable `optionId`, `selectedIndicatorIds`, `elapsedMs`, `timedOut`, and `locale`; it returns authoritative scoring, indicator breakdown, confidence, and next difficulty.
- Attempts are idempotent per `(user_id, client_attempt_id)` and transactionally update progress/history.
- Internal attempt context is protected by `ZEROCLAW_INTERNAL_TOKEN`.
- Admin endpoints: GET/POST `/api/v1/admin/deepfake-packs`; POST `/cases`; POST `/uploads`; POST `/uploads/finalize`; POST `/:id/publish`. Authenticated playback is GET `/api/v1/deepfake-media/:id`. These are registered in Utoipa.

## Scoring, adaptation, and streaming
- Verdict alone affects the score; indicator selection affects the educational breakdown. Confidence uses the latest 20 difficulty-weighted attempts. Adaptation moves at most one level and clamps to 1-5.
- Timers begin on first playback. ZeroClaw streams `text_delta` with `channel`, `attemptId`, `text`, and `isFinished`; provider/tool failure falls back to the deterministic POST summary and never changes the score.
- Observability follows `interaction.session -> orchestration.flow -> operation.unit -> model.inference`, grouped by the challenge run UUID.

## Personal media privacy
- Personal analysis is unscored and does not generate a personalized deepfake. Audio/image bytes remain in the browser; only bounded aggregate numeric features are sent. Filenames, hashes, thumbnails, EXIF, location, and raw media are excluded.

## Configuration and operations
- Database service variables: `DEEPFAKE_MEDIA_BUCKET`, `DEEPFAKE_MEDIA_REGION`, optional `DEEPFAKE_MEDIA_ENDPOINT`, `DEEPFAKE_MEDIA_FORCE_PATH_STYLE`, `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, and optional `AWS_SESSION_TOKEN`.
- Bucket must remain private. Credentials need GetObject/PutObject/DeleteObject on `deepfake-packs/`. Bucket CORS must allow PUT and Content-Type from the exact deployed web origins.
- Runtime image includes ffmpeg/ffprobe. AWS crates are exactly pinned because newer Smithy releases require rustc 1.94.1 while the current toolchain is 1.94.0.
- Production and consent workflow is documented in `docs/deepfake-content-production.md`.

## Verification and failure modes
- Verification commands: `cd app && npx tsc --noEmit`; `jq empty app/messages/en.json app/messages/pt.json`; `cd backend/database-service && cargo test && cargo check`; `cd backend/ai-service && cargo test && cargo check`; `git diff --check`.
- Verified after migration 013 implementation: TypeScript passed; database 14 tests passed and check passed; AI 20 tests passed and check passed; JSON and diff checks passed.
- Migrations and live S3 upload were not exercised because no development database or bucket credentials were provided. Apply migrations against the intended database and perform one MP3/MP4 upload smoke test after configuring bucket CORS.
- If upload inspection fails, the object is deleted and asset rejected. If verdict persistence fails, do not advance. If WebSocket is offline, show deterministic feedback. Treat media metadata, filenames, client data, and LLM output as untrusted.