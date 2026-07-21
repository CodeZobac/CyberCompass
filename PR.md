# Pull Request: Viral Disinformation Simulation and Localized Online Training

## Branch

`US-5/Viral-Disinformation-Social-Media-Simulation`

## Summary

This branch delivers the persistent viral-disinformation simulation, repairs simulation lifecycle and analytics, refreshes the shared learning experience, and makes CyberCompass explicitly online-only. It also completes English/European Portuguese localization for the cyberbullying simulation and secures resumable cyberbullying state with required encryption configuration.

Learners can complete fictional disinformation feeds of 3, 5, or 8 posts, receive streamed AI comments and algorithm-impact feedback, and finish with an authoritative database-backed analysis. Quiz cases and simulations now contribute to unified profile statistics and milestones.

## Architecture and Public Interfaces

- Browser HTTP traffic remains behind Next.js route handlers; database mutations stay in the database service and real-time simulation events stay in the AI WebSocket service.
- Disinformation WebSocket client events: `disinformation_start`, `scroll_past`, `report`, `like`, and `share`.
- Disinformation server events: `feed_post`, `comment_delta`, `post_ready`, `impact_update`, and `disinformation_complete`.
- Cyberbullying `simulation_start` and `simulation_restore` payloads carry `locale`; active-session responses include the stored simulation locale.
- The AI service retains locale as non-transcript session metadata and applies it to participant dialogue, safety guidance, orchestration reasons, errors, and calibration reports.
- Missing or invalid progress encryption returns HTTP 503 for resumable-state operations instead of an opaque HTTP 500.
- Public signed-out challenge discovery uses the localized `/api/v1/challenges/catalog` endpoint without exposing answer options; authenticated users retain the full protected challenge endpoint.
- AI observability preserves `interaction.session -> orchestration.flow -> operation.unit/model.inference`, grouped by simulation session ID with content sanitization and provider usage capture.

## Simulations and Scoring

- Disinformation sessions persist ordered, idempotent interactions and finalize transactionally on the last post.
- Appropriate actions build a capped correct-item streak; inappropriate actions reset it. Reaction time is educational context only and never changes score.
- Harmful amplification is tracked independently from competency score.
- Cyberbullying completion remains retryable and persists aggregate results even when sensitive report encryption is unavailable.
- Cyberbullying resume state is encrypted when a valid key is configured; locale-mismatched sessions are not resumed into the wrong language.
- Maya and other role output is constrained to group-chat messages. Maya's prompt explicitly forbids stage directions, narration, physical actions, facial expressions, and internal thoughts.
- Rex remains confrontational, defensive, mocking, and socially pressuring, while strong or uncensored profanity is forbidden; emphasis is limited to mild, softened, or partially censored expressions.
- The cyberbullying intervention field sends with Enter, keeps Shift+Enter for new lines, and respects IME composition.

## Localized Online Experience

- The signed-out landing page, Google-only sign-in, navbar, footer, category dossiers, challenge flow, profile, and simulations use the shared neo-brutalist visual language.
- English and European Portuguese catalogs cover the complete cyberbullying interface and AI-visible narrative.
- CyberCompass is now online-only: localized application routes use a connection-required gate, progress failures surface visibly, and mutations are no longer queued for offline synchronization.
- Guest category cards remain discoverable and route through sign-in with validated localized callback URLs.
- Legacy offline UI, queueing services, and unused dependencies were removed.

## Analytics and Milestones

- Completed quiz cases and simulations count as equally weighted learning activities.
- Activity history and current/longest streaks use real completion dates.
- Category cards show simulation attempt counts and latest scores without changing finite quiz denominators.
- Simulation completion immediately invalidates cached profile analytics and achievements.
- Milestones cover first simulation, simulation scores of at least 80, and a low-amplification disinformation streak.
- Versioned frontend analytics keys and legacy-field fallbacks remain safe during rolling restarts.

## Database Migrations

- `007_disinformation_simulation.sql`: adds disinformation session fields, ordered interactions, and localized seeded scenarios.
- `008_disinformation_post_count.sql`: adds the immutable original expected-post-count constraint.
- `009_disinformation_post_count_options.sql`: restricts valid post counts to exactly 3, 5, or 8 without modifying migration 008.
- `010_simulation_analytics_repair.sql`: adds completion timestamps, repairs legacy active sessions, enforces one active session per user/type, adds milestone uniqueness, and backfills eligible milestones.

Migration 010 was previously applied successfully to the configured Supabase database. Apply pending migrations elsewhere with:

```bash
make -C backend migrate-db
```

## Configuration

The AI service supports the existing provider variables, including:

```env
OLLAMA_HOST=http://ai-service:11434
OLLAMA_MODEL=cyber-compass:latest
GEMINI_API_KEY=YOUR_GOOGLE_GEMINI_API_KEY
GEMINI_MODEL=gemini-3.5-flash
```

The database service requires a base64-encoded 32-byte key for secure cyberbullying resume state:

```env
# Generate with: openssl rand -base64 32
PROGRESS_ENCRYPTION_KEY=base64-encoded-32-byte-key
PROGRESS_ENCRYPTION_KEY_VERSION=1
```

Docker Compose requires `PROGRESS_ENCRYPTION_KEY`. Secrets remain in ignored environment files and are never committed.

## Verification

| Check | Result |
|---|---:|
| `cd app && npx tsc --noEmit` | Passed |
| `jq empty app/messages/en.json app/messages/pt.json` | Passed |
| `cd backend/ai-service && cargo test` | 19 passed |
| `cd backend/ai-service && cargo check` | Passed |
| `cd backend/database-service && cargo test` | 7 passed |
| `cd backend/database-service && cargo check` | Passed with existing dead-code warnings |
| `docker compose config --quiet` | Passed; optional provider-key warnings only |
| `git diff --check` | Passed |

## Logical Commits

- `feat(simulation): persist disinformation results and analytics`
- `feat(ui): redesign navigation and learning routes`
- `docs(project): document simulation delivery`
- `feat(app): refresh localized online training experience`
- `feat(ai): localize cyberbullying roleplay`
- `feat(simulation): secure resumable progress`
- `docs(pr): refresh branch delivery notes`
- `feat(ai): soften Rex profanity`
- `docs(pr): finalize Rex tone guidance`

## Reviewer Notes

- Restart both database and AI services so running processes load the encryption error mapping, locale-aware WebSocket behavior, and updated role prompts.
- Configure `PROGRESS_ENCRYPTION_KEY` before starting Docker Compose or any environment that needs resumable cyberbullying state.
- Exercise Portuguese cyberbullying start/restore, Enter and Shift+Enter behavior, safety pause/resume, manual completion, and final report persistence.
- Exercise one full disinformation run and confirm the dashboard/profile refresh immediately after completion.
