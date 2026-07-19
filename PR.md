# Pull Request: Viral Disinformation Simulation and Learning Experience Refresh

## Summary

This branch adds a persistent, AI-generated social-media simulation for practising safe responses to disinformation. It also repairs simulation completion persistence, combines quiz and simulation results into meaningful learning statistics, and refreshes the shared navigation, category training routes, dashboard, profile, and footer.

The disinformation simulation presents fictional health, civic, and conspiracy-themed feeds with streamed comments. Learners can scroll past, report, like, or share each post, receive immediate algorithm-impact feedback, and finish with an authoritative database-backed analysis. Correct response streaks replace time-pressure scoring; reaction time remains an educational insight only.

## Architecture and Protocol

- The Next.js application keeps browser HTTP traffic behind route handlers and streams simulation events through the existing AI-service WebSocket.
- The AI service generates and validates fictional posts/comments through pluggable Ollama or Gemini providers, with deterministic localized fallbacks.
- The database service owns simulation creation, ordered interaction persistence, scoring, finalization, milestones, and profile analytics.
- WebSocket client events add `disinformation_start`, `scroll_past`, `report`, `like`, and `share`.
- WebSocket server events add `feed_post`, `comment_delta`, `post_ready`, `impact_update`, and `disinformation_complete`.
- AI tracing follows `interaction.session -> orchestration.flow -> operation.unit/model.inference` and groups work by the simulation session ID.

## Simulation and Scoring

- Learners select exactly 3, 5, or 8 posts.
- Appropriate choices build a correct-item streak and earn a capped streak bonus; inappropriate choices reset it.
- Harmful amplification is tracked independently from score.
- Reaction time is persisted for analysis but never affects the score.
- Final interaction persistence and session finalization are transactional and idempotent.
- Cyberbullying completion/state routes are repaired and completion failures are visible and retryable.
- Sensitive cyberbullying calibration details are encrypted when an encryption key is configured; aggregate scores remain durable if detailed encryption is unavailable.

## Unified Learning Statistics

- Completed quiz cases and simulations count as equally weighted learning activities.
- Profile analytics now calculate real activity history and current/longest streaks from completion timestamps.
- Disinformation and cyberbullying category cards show simulation attempt counts and latest scores without changing finite quiz completion denominators.
- Completing a simulation invalidates cached profile, dashboard, and achievement data immediately.
- Deterministic milestones cover the first simulation, a score of at least 80, and a low-amplification disinformation streak.
- Legacy analytics responses remain safe during rolling restarts through a versioned client cache key and field fallbacks.

## Interface Redesign

- Desktop primary navigation is visible in the shared navbar; the profile dropdown is now an account-focused identity card using Lucide icons.
- The footer uses the light field-guide layout and no longer renders the ETIC/Erasmus image.
- Deepfakes, disinformation, cyberbullying, and catfishing share a category-specific threat-dossier layout and redesigned case-file interaction flow.
- Disinformation and cyberbullying simulations are the dominant category hero actions.
- The profile is simplified into a personal learning record with clear metrics, category progress, recommendations, activity, achievements, and secondary sharing/export controls.
- New shared UI is localized in English and Portuguese.

## Database Migrations

- `007_disinformation_simulation.sql`: adds disinformation session fields, ordered interactions, scenario seeds, and localized scenario metadata.
- `008_disinformation_post_count.sql`: adds the immutable original expected-post-count column and constraint.
- `009_disinformation_post_count_options.sql`: updates the valid post counts to exactly 3, 5, or 8 without modifying migration 008.
- `010_simulation_analytics_repair.sql`: adds completion timestamps, repairs legacy lifecycle state, enforces one active session per user/type, adds milestone uniqueness, and backfills eligible milestones.

Migration 010 was applied successfully to the configured Supabase database. It preserved the valid completed disinformation session and marked 52 unrecoverable cyberbullying sessions plus 3 incomplete disinformation sessions as abandoned.

Apply migrations with:

```bash
make -C backend migrate-db
```

## Configuration

The AI service supports:

```env
OLLAMA_HOST=http://ai-service:11434
OLLAMA_MODEL=cyber-compass:latest
GEMINI_API_KEY=YOUR_GOOGLE_GEMINI_API_KEY
GEMINI_MODEL=gemini-3.5-flash
```

The database service should configure the existing encryption settings to retain full calibration details:

```env
PROGRESS_ENCRYPTION_KEY=base64-encoded-32-byte-key
PROGRESS_ENCRYPTION_KEY_VERSION=1
```

Secrets remain in ignored environment files. Aggregate simulation results are still saved when the calibration-detail encryption key is unavailable.

## Verification

| Check | Result |
|---|---:|
| `cd app && npx tsc --noEmit` | Passed |
| Targeted Next.js lint for dashboard, profile, and simulations | Passed |
| `cd backend/database-service && cargo test` | 6 passed |
| `cd backend/database-service && cargo check` | Passed with existing dead-code warnings |
| Database-service startup through migrations/router construction | Passed; an existing process already occupied port 8080 |
| Migration 010 execution and aggregate Supabase validation | Passed |
| English and Portuguese JSON validation | Passed |
| `git diff --check` | Passed |

## Commits

- `feat(simulation): persist disinformation results and analytics`
- `feat(ui): redesign navigation and learning routes`
- `docs(project): document simulation delivery`

## Reviewer Notes

- Restart the database service so the process on port 8080 loads the repaired route table and analytics implementation.
- Exercise one cyberbullying and one disinformation completion after restart and confirm dashboard/profile refresh immediately.
- Configure a valid 32-byte encryption key before environments that must retain detailed cyberbullying calibration reports.
