# Coding and Architecture Conventions

## Service boundaries
- `app/` owns presentation, locale routing, client state, authentication integration, and browser-facing route handlers.
- Next.js route handlers proxy database work through `app/lib/backendProxy.ts`; do not add direct browser/database coupling.
- `backend/database-service/` owns SQLx queries, PostgreSQL mutations, business REST handlers, JWT authorization, and OpenAPI.
- `backend/ai-service/` owns WebSocket AI flows, orchestration, safety, tools, provider calls, and streaming protocol.
- Keep the simulation socket alive until explicit session completion or page teardown.

## Frontend
- TypeScript strict mode; avoid `any`. Use aliases `@/*`, `@lib/*`, and `@utils/*`.
- Preserve Next.js App Router paths under `app/app/[locale]/`.
- Keep user-facing strings in both `app/messages/en.json` and `app/messages/pt.json`.
- Follow the neo-brutalist UI: heavy black borders, offset shadows, uppercase labels, accessible high contrast.
- CyberCompass is online-only. Localized application routes must remain behind the connection-required gate, progress writes must fail visibly when the server is unavailable, and mutations must not be queued for later offline synchronization.

## Database service
- Add schema changes as forward-only numbered files in `backend/database-service/migrations/`.
- Register exposed handlers and schemas in Utoipa.
- Use dynamic SQLx queries when offline compile metadata is unavailable.
- Authenticate protected operations through the Rust JWT middleware; never trust browser-provided identity.

## AI service
- WebSocket protocol changes must update Rust server payloads and `app/lib/hooks/useSimulationWebSocket.ts` unions.
- Keep safety classification separate from role orchestration and attribute harmful text to its actual speaker.
- Treat model output as untrusted: parse structured output, validate enums/indexes, clamp scores, and provide deterministic fallbacks.
- Provider credentials stay in ignored `.env`; examples contain placeholders only.
- Every AI feature must implement `interaction.session → orchestration.flow → operation.unit/model.inference`; see `mem:architecture/ai_observability`.

## Git and documentation
- Preserve unrelated dirty-tree changes. Avoid destructive Git commands.
- Group commits by logical subsystem and use Conventional Commit messages.
- At feature/story completion, update durable Serena memories and their `mem:` references; never store secrets or transient debugging state.
