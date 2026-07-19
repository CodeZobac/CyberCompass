# Pull Request: Persist Progress and Choice History

## Description

This pull request introduces authenticated, cross-device persistence for cybersecurity challenge progress and choice history. It also adds offline-first mutation storage, deterministic synchronization, resumable AI simulations, encrypted sensitive simulation state, and richer progress exports.

Anonymous learners can continue working locally without a connection. Their queued choices are associated with their account and synchronized after authentication and reconnection.

## Architecture

```mermaid
flowchart LR
    UI[Next.js UI] --> IDB[IndexedDB cache and mutation queue]
    UI --> Routes[Next.js route handlers]
    Routes -->|Short-lived JWT| DB[Axum database service]
    DB --> PG[(Supabase PostgreSQL)]
    UI <-->|Restore protocol| AI[Axum AI WebSocket service]
```

### Database and API

- Adds versioned API endpoints for retrieving progress, recording choices, and synchronizing offline events:
  - `GET /api/v1/progress`
  - `POST /api/v1/progress`
  - `POST /api/v1/progress/sync`
- Stores every choice as an immutable event with a client-generated UUID, device identifier, occurrence timestamp, server receipt timestamp, and server-validated outcome.
- Maintains an aggregated `user_challenge_progress` record for efficient profile and challenge queries.
- Deduplicates repeated sync requests by `client_event_id` and applies newer aggregate state deterministically.
- Records batch synchronization statistics in `progress_sync_log`.
- Documents all new request and response types in the generated Utoipa OpenAPI specification.

### Authentication and Security

- Strengthens Rust JWT validation with mandatory signing configuration, issuer, audience, and expiration checks.
- Uses short-lived backend bearer tokens derived from authenticated NextAuth sessions.
- Removes the unused browser Supabase client and custom NextAuth Supabase adapter.
- Encrypts simulation conversations, pending input, and detailed calibration reports with AES-256-GCM before database persistence.
- Uses a random nonce for every encryption operation and records the encryption key version for rotation support.
- Keeps identifiers and numerical metrics queryable while excluding email addresses and raw transcripts from progress exports.

### Offline Progress

- Replaces the manual localStorage React Query cache with `PersistQueryClientProvider` and an asynchronous `idb-keyval` persister.
- Stores pending mutations in IndexedDB with stable event and device identifiers.
- Retries queued mutations on startup, reconnection, foreground activity, and explicit synchronization.
- Removes only events explicitly acknowledged by the server; failed and unauthenticated events remain queued.
- Uses idempotent batch requests during normal synchronization and page teardown.

### Resumable Simulations

- Adds authenticated endpoints to save simulation snapshots and retrieve the latest active simulation:
  - `PUT /api/v1/simulations/{id}/state`
  - `GET /api/v1/simulations/active`
- Saves turn, difficulty, emotional intensity, active role, pause state, safety state, conversation, and pending input.
- Restores the latest incomplete session instead of creating a duplicate session when the learner returns.
- Adds the `simulation_restore` WebSocket event so the AI service can rebuild its in-memory conversation context.
- Keeps simulation state locally while offline and continues after connectivity returns.

### Profile Export

- Extends JSON and PDF report data with timestamped choice outcomes and simulation performance metrics.
- Returns a consistent export payload for both formats.
- Omits account email and full simulation transcripts by default.

## Database Migration

Migration `006_persistent_progress.sql` adds:

- `challenge_choice_history` with idempotency and history indexes.
- Device and failure metadata on `progress_sync_log`.
- Resumable and encrypted state fields on `simulation_sessions`.
- An index for retrieving each user's most recent active simulation.

The migration is forward-only and is applied by the database service during startup.

## Configuration

The database service requires the following values:

```env
JWT_SECRET=replace-with-a-strong-shared-secret
JWT_ISSUER=cybercompass-web
JWT_AUDIENCE=cybercompass-api
PROGRESS_ENCRYPTION_KEY=base64-encoded-32-byte-key
PROGRESS_ENCRYPTION_KEY_VERSION=1
```

`JWT_SECRET`, `JWT_ISSUER`, and `JWT_AUDIENCE` must match the Next.js application configuration. Secrets must remain in ignored environment files.

## Dependencies

- Adds Rust `aes-gcm` and `base64` dependencies for authenticated encryption.
- Adds `@tanstack/react-query-persist-client` for asynchronous React Query restoration.
- Removes `@tanstack/query-sync-storage-persister` because IndexedDB is asynchronous.
- Removes `@supabase/supabase-js` from the frontend; PostgreSQL access now remains in the Rust database service.

## Verification

| Check | Result |
|---|---:|
| `cd app && npx tsc --noEmit` | Passed |
| `cd backend/database-service && cargo test` | 2 passed |
| `cd backend/database-service && cargo check` | Passed |
| `cd backend/ai-service && cargo test` | 12 passed |
| `cd backend/ai-service && cargo check` | Passed |
| `git diff --check` | Passed |

Database migration execution against a live Supabase instance and browser-level cross-device testing were not performed in this environment.

## Commits

- `feat(progress): add secure persistence and sync APIs`
- `feat(app): persist progress offline and resume simulations`
- `feat(ai): restore persisted simulation conversations`
- `docs(repo): standardize AI commit and PR workflow`

## Reviewer Notes

- Verify that the production encryption key decodes to exactly 32 bytes before deployment.
- Exercise repeated and out-of-order offline batches to confirm idempotent synchronization.
- Confirm that an incomplete simulation resumes after page teardown and service reconnection.
- Review the export payload to ensure sensitive text remains excluded.
