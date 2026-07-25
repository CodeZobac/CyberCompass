# Pull Request: Interactive Deepfake Detection Challenge

## Branch

`US-4/Interactive-Deepfake-Detection-Challenge`

## Summary

This branch delivers an interactive bilingual deepfake-detection lab with real/deepfake verdicts, progressive difficulty, timed media analysis, confidence scoring, indicator breakdowns, and streamed ZeroClaw coaching. It also replaces the temporary procedural media with an administrator-managed, consent-aware production workflow backed by private S3-compatible storage.

The learner lab remains unavailable until an administrator publishes a complete reviewed pack, so generic beeps or noise are never presented as meaningful training material.

## Architecture and Public Interfaces

- Browser REST calls remain behind Next.js route handlers under `/api/deepfakes/*` and `/api/admin/deepfake-packs/*`.
- The database service owns challenge truth, immutable attempts, scoring, adaptive difficulty, provenance, pack publication, media inspection, and signed playback authorization.
- The AI service registers `analyze_media_metadata` and `adaptive_deepfake_difficulty` tools and streams feedback as `text_delta` WebSocket events with an `isFinished` terminal flag.
- Deepfake AI tracing follows `interaction.session`, `orchestration.flow`, `operation.unit`, and `model.inference`, with personal-media traces restricted to non-identifying aggregate metadata.
- New database and admin endpoints are registered with Utoipa.

## Learner Experience

- Users inspect audio or video, select `Real` or `Deepfake`, optionally identify observable indicators, and receive an authoritative post-analysis breakdown.
- Confidence uses difficulty-weighted historical accuracy and adaptive selection moves by at most one difficulty level.
- Timers begin on first media playback.
- ZeroClaw streams concise analysis grounded in persisted attempt context; deterministic feedback remains available if the model or WebSocket fails.
- Personal audio/image analysis remains unscored. Raw files stay in the browser and only bounded numeric features are sent.
- When no reviewed content pack is published, the localized learner page explains that new training media is being prepared.

## Content Production and Administration

- `/[locale]/admin/deepfakes` supports creating packs, bilingual case metadata, detection clues, consent provenance, and English/Portuguese media uploads.
- Uploads go directly to a private S3-compatible bucket through short-lived signed PUT URLs.
- The database service downloads a bounded stream and validates it with `ffprobe` before marking it ready.
- MP3 audio is limited to 5–60 seconds and 25 MB.
- MP4 video is limited to 5–90 seconds, 1920×1080, and 100 MB.
- Publication requires exactly ten cases: one audio and one video at each difficulty, five authentic and five deepfake verdicts, provenance attestation for every case, and 20 ready localized assets.
- Learner playback uses authenticated same-origin routes and short-lived signed GET redirects.
- The consent and media-production checklist is documented in `docs/deepfake-content-production.md`.

## Migrations

- `012_deepfake_detection_challenge.sql` adds media metadata, localized transcripts, indicators, immutable attempts, selected-indicator records, and the initial challenge domain.
- `013_deepfake_content_packs.sql` unpublishes the procedural fixtures, adds content packs, private media assets, localized variants, consent provenance, and pack ownership.
- Procedural beep/noise files were removed from the application.
- Migrations were not applied to a live database during this work.

## Configuration

The database and AI services share:

```env
ZEROCLAW_INTERNAL_TOKEN=replace-with-a-long-random-shared-secret
DATABASE_SERVICE_URL=http://backend-service:8080
```

Private media storage uses:

```env
DEEPFAKE_MEDIA_BUCKET=your-private-media-bucket
DEEPFAKE_MEDIA_REGION=eu-west-1
DEEPFAKE_MEDIA_ENDPOINT=
DEEPFAKE_MEDIA_FORCE_PATH_STYLE=false
AWS_ACCESS_KEY_ID=replace-with-access-key
AWS_SECRET_ACCESS_KEY=replace-with-secret-key
AWS_SESSION_TOKEN=
```

The bucket must remain private and allow browser `PUT` requests from the exact CyberCompass deployment origins through its CORS policy.

## Verification

| Check | Result |
|---|---:|
| `cd app && npx tsc --noEmit` | Passed |
| `jq empty app/messages/en.json app/messages/pt.json` | Passed |
| `cd backend/database-service && cargo test` | 14 passed |
| `cd backend/database-service && cargo check` | Passed with existing dead-code warnings |
| `cd backend/ai-service && cargo test` | 20 passed |
| `cd backend/ai-service && cargo check` | Passed |
| `git diff --check` | Passed |

A live database migration and S3 upload/playback smoke test remain pending because database and bucket credentials were not provided.

## Logical Commits

- `f71e076 feat(database): add managed deepfake content packs`
- `4bf9ab8 feat(ai): stream adaptive deepfake analysis`
- `35e1311 feat(web): deliver interactive deepfake media lab`
- `7d9e9e9 docs(deepfakes): add consented media production guide`

## Reviewer Notes

- Apply migrations 012 and 013 to the intended development database.
- Configure private bucket credentials and CORS, then upload one MP3 and one MP4 in both locales.
- Confirm incomplete or unbalanced packs cannot publish.
- Confirm regular users cannot reach admin resources or unpublished media.
- Exercise verdict submission, timeout, multiple adaptive turns, WebSocket fallback, and page teardown.
- Verify no filenames, bucket keys, correctness flags, or provenance details leak through the learner catalog.
