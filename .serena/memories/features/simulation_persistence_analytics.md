# Simulation Persistence and Unified Analytics

## Persistence repair
- Axum 0.7 runtime routes for cyberbullying completion/state use `/:id/complete` and `/:id/state`; Utoipa annotations retain `{id}`.
- Next.js `/api/simulations` never fabricates a fallback UUID. Creation, state, interaction, and completion HTTP failures are checked and surfaced.
- Cyberbullying final reports are only marked saved after backend confirmation, support explicit retry, and invalidate profile analytics/achievements queries on success. Duplicate completion returns the existing completed session.
- Cyberbullying completion atomically stores status, score, intervention count, `completed_at`, non-sensitive `result_report`, and milestones. Full calibration detail is encrypted when `PROGRESS_ENCRYPTION_KEY` is configured; otherwise the sensitive detail is discarded while aggregate statistics still persist.
- Disinformation final interaction, aggregate session finalization, and milestone awarding share a transaction. A duplicate final interaction re-runs idempotent finalization, preventing a fully answered active session after a partial failure.
- Creating a new session abandons any prior active session of the same type for that user. At most one active session per user/type is enforced.

## Migration 010
- `010_simulation_analytics_repair.sql` adds/backfills `simulation_sessions.completed_at`, marks unrecoverable legacy active sessions abandoned, adds one-active-session and achievement uniqueness indexes, and backfills eligible milestones.
- Migration 010 was applied to the configured Supabase database on 2026-07-20. It preserved one completed disinformation session, marked 52 cyberbullying and 3 disinformation sessions abandoned, and backfilled one `first_simulation` milestone.
- Legacy cyberbullying results cannot be reconstructed because final reports were never stored.

## Analytics contract
- Profile analytics retain quiz-only fields and add `total_activities`, `completed_simulations`, `average_learning_score`, and `simulation_summaries`.
- Each completed quiz case and completed simulation has equal weight. Quiz scores are 0/100; simulations use authoritative competency score.
- Category breakdown retains finite quiz completion and adds simulation completed count plus average/latest simulation score. Repeatable simulations never inflate the quiz denominator.
- Recent activity combines challenges and simulations by actual completion date. Current and longest streaks are calculated from distinct activity dates rather than placeholders.
- Dashboard and profile use unified activity count/learning score, show simulation records on relevant category cards, localize stable milestone metadata keys, and refresh immediately after completion.
- The React Query analytics key is versioned with `v2`, and dashboard/profile use fallbacks to legacy `completedChallenges`/`averageScore` fields. This prevents runtime crashes during HMR, stale client caches, or rolling restarts where an older backend response lacks the new fields.

## Milestones
- Authoritative completion idempotently awards `first_simulation`, `strong_simulation_score` (score >=80), and disinformation-only `signal_guardian` (streak >=3 and harmful amplification <=0).
- Database uniqueness is `(user_id, achievement_type, achievement_name)`; metadata contains a stable localization key and source.

## Verification
- `cd backend/database-service && cargo test && cargo check` (6 tests; existing dead-code warnings remain)
- Database service reached successful database connection, migrations, and router construction; local port 8080 was already occupied by another process.
- `cd app && npx tsc --noEmit`
- Targeted Next lint for dashboard, both simulations, and profile dashboard
- JSON catalogs and `git diff --check`

## Operational note
- Restart the database service after code changes; an older process on port 8080 will continue serving the old route table and analytics until restarted.
- Configure a base64-encoded 32-byte `PROGRESS_ENCRYPTION_KEY` to retain encrypted cyberbullying calibration detail. Aggregate scores remain durable without it.