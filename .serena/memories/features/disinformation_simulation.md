# Viral Disinformation Social Media Simulation

## Architecture
- Authenticated UI lives at `/[locale]/disinformation/simulation` and uses the shared WebSocket hook. The disinformation landing page links to it and gates signed-out users.
- Browser HTTP calls remain behind Next.js route handlers. Database endpoints own session creation, ordered interaction persistence, authoritative scoring, and results.
- The AI WebSocket service owns fictional post/comment generation, provider fallback, in-session Memory tracking, action evaluation, and streamed algorithm-impact feedback.

## Public contracts
- REST: `GET /api/v1/challenges?category=disinformation&locale=...`, `POST /api/v1/simulations/disinformation`, `POST /api/v1/simulations/:id/interactions`, and `GET /api/v1/simulations/:id/results`.
- The database service is on Axum 0.7: runtime route captures in `Router::route` must use `/:id`, while Utoipa/OpenAPI annotations continue to use `{id}`. Using `/{id}` at runtime silently produces 404s for interaction and result requests.
- Disinformation POST request structs use `#[serde(rename_all = "camelCase")]`; their Next.js proxies must forward camelCase bodies unchanged (`scenarioId`, `postId`, `elapsedMs`, `postSnapshot`) rather than applying `camelToSnakeKeys`.
- Client WebSocket events: `disinformation_start`, `scroll_past`, `report`, `like`, `share`.
- Server events: `feed_post`, `comment_delta`, `post_ready`, `impact_update`, `disinformation_complete`.
- Wire changes are mirrored in `app/lib/hooks/useSimulationWebSocket.ts`.

## Data and scoring invariants
- Migration 007 extends `simulation_sessions`, adds `disinformation_interactions`, and seeds English/Portuguese health, fictional-politics, and conspiracy scenarios.
- Each session persists an `expected_post_count` restricted to exactly 3, 5, or 8. The UI selection, REST create request, ZeroClaw memory/config, feed progress, WebSocket completion, and database finalization must all use that same count. Interactions remain ordered and idempotently persisted with a deterministic mixed credibility plan.
- Apply pending SQLx migrations with `make -C backend migrate-db`; the target reads `DATABASE_URL` from the shell or `backend/database-service/.env`.
- Migration 008 is immutable and retains its original `BETWEEN 5 AND 8` constraint for checksum compatibility. Migration 009 drops that generated check constraint and replaces it with the exact `IN (3, 5, 8)` constraint; never fold the 009 change back into 008.
- Appropriate actions have base score >=60, increment the streak, and receive 5 points per preceding consecutive correct item capped at 20. Inappropriate actions reset the streak. Item scores clamp at 100; final score is the mean.
- Reaction time is recorded from `post_ready` to action but never changes the score. It appears only as localized behavior analysis.
- Harmful amplification is tracked separately. Misleading share/like add +18/+8; scroll/report subtract 5/12. Ambiguous impacts are smaller; credible engagement adds no harmful amplification.

## Safety, localization, and observability
- Generated content uses fictional people/settings, avoids real elections/products/medicines and actionable medical falsehoods, validates bounded structured JSON, overrides model credibility with the deterministic plan, and falls back to localized curated posts.
- Credibility, cues, and correction remain hidden until the user acts. Both UI catalogs and deterministic AI/database feedback support English and Portuguese.
- AI events use `interaction.session -> orchestration.flow -> model.inference` plus meaningful operation spans, grouped by simulation UUID with existing sanitization and provider usage capture.

## Verification
- `cd app && npx tsc --noEmit`
- `cd backend/ai-service && cargo test && cargo check` (15 tests)
- `cd backend/database-service && cargo test && cargo check` (3 tests; existing dead-code warnings remain)
- `jq empty app/messages/en.json app/messages/pt.json`
- `git diff --check`

## Failure modes
- Provider or structured-output failure uses deterministic localized content; it does not stop the run.
- Duplicate post actions are suppressed in the UI and idempotently returned by persistence. Out-of-order interactions are rejected.
- A failed interaction save is surfaced in the UI and prevents a trustworthy completed aggregate until persistence succeeds.
- Final analysis uses the authoritative `total` from the final `feed_post`, not React selection state. The UI enters a preparation state on the last action, waits for queued persistence, polls results until database status is `completed`, retains `disinformation_complete` as an idempotent fallback trigger, and scrolls the report into view.
- `proxyJson` reads upstream bodies defensively: unavailable backends return structured JSON with HTTP 502, and non-JSON upstream errors are normalized instead of throwing a JSON parser exception. If session creation returns 502, start/rebuild the database service so migration 007 is applied.
