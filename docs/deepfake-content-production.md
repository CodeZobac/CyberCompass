# Deepfake content production kit

CyberCompass intentionally ships without demonstration beeps, synthetic noise, or public third-party datasets. The learner lab remains empty until an administrator publishes a reviewed pack of meaningful, consented recordings.

## Pack specification

Create exactly ten cases:

| Difficulty | Required media |
|---|---|
| 1 | one audio and one video |
| 2 | one audio and one video |
| 3 | one audio and one video |
| 4 | one audio and one video |
| 5 | one audio and one video |

Exactly five cases must be authentic and five must be deepfakes. Every case requires separate English and Portuguese media, so a complete pack contains 20 assets. Audio must be MP3, 5–60 seconds, and no larger than 25 MB. Video must be MP4, 5–90 seconds, at most 1920×1080, and no larger than 100 MB.

Difficulty should progress from an obvious artifact with several reliable clues to a sophisticated fabrication where provenance and cross-source verification matter more than a single visual or acoustic defect.

## Recording and generation workflow

1. Record a natural, self-contained statement that gives the learner enough semantic context to assess it. Avoid passwords, addresses, financial details, or other personal data.
2. Record explicit consent outside CyberCompass and assign an internal reference. The application stores only the contributor alias, consent date, permitted uses, and that reference.
3. Preserve the authentic recording unchanged as the real case.
4. Produce fake variants in the approved external tool. Record the tool, model/version, and creation method. Never generate a person who did not consent.
5. Export a distinct English and Portuguese version. Do not merely relabel the same file.
6. Write at least three bilingual detection clues. Explain why each clue supports the verdict and include clues that teach provenance checks, not only artifacts.
7. In **Admin → Deepfake packs**, create the pack and its cases, upload both localized files, then publish. Publication fails until all structural, provenance, balance, and media checks pass.

## Object storage setup

Use a private S3-compatible bucket. Configure the database service with:

```dotenv
DEEPFAKE_MEDIA_BUCKET=your-private-media-bucket
DEEPFAKE_MEDIA_REGION=eu-west-1
DEEPFAKE_MEDIA_ENDPOINT=
DEEPFAKE_MEDIA_FORCE_PATH_STYLE=false
AWS_ACCESS_KEY_ID=replace-with-access-key
AWS_SECRET_ACCESS_KEY=replace-with-secret-key
```

The credentials need `PutObject`, `GetObject`, and `DeleteObject` only for the bucket’s `deepfake-packs/` prefix. Do not make the bucket public. CyberCompass issues short-lived signed upload and playback URLs.

Because the browser uploads directly to object storage, allow `PUT` from the deployed CyberCompass origin in the bucket CORS policy. Allow the `Content-Type` request header and expose `ETag`. Development and production origins must be listed explicitly.

## Review checklist

- The contributor consent reference exists and covers education, storage, adaptation, and playback.
- The content contains no secret or unnecessary identifying information.
- Authentic and generated labels were verified by a second source or production record.
- English and Portuguese media match their transcripts.
- Detection clues are observable and do not promise certainty from one artifact.
- The generation tool and exact model/version are recorded for fake media.
- Every file plays fully and is correctly oriented, audible, and captioned/transcribed.
- The pack contains ten cases, two per difficulty, five real, five fake, and 20 ready assets.

The application’s single-admin publish action records which administrator released the pack. Operational teams should still perform their editorial review before that action.
