# Technology Stack and Service Ownership

## Frontend — `app/`
- Next.js 15.5, React 19, TypeScript 5, App Router.
- Tailwind CSS 4, Radix/React Aria primitives, IntentUI, Lucide, Framer Motion.
- NextAuth 4.24, `next-intl` 4, TanStack React Query 5, IndexedDB-based offline persistence.
- Next.js route handlers are the browser-facing HTTP boundary and proxy database APIs.

## Database service — `backend/database-service/`
- Rust, Axum 0.7, SQLx, PostgreSQL, Tokio.
- JWT authentication middleware using `jsonwebtoken`.
- Utoipa/OpenAPI with Swagger UI at `/swagger-ui`.
- Owns persistence, progress, profiles, analytics, administration, challenge data, and simulation session/report records.
- Forward-only SQL migrations live in `backend/database-service/migrations/`.

## AI service — `backend/ai-service/`
- Rust, Axum WebSockets, Tokio, custom Tool/Memory runtime abstractions.
- Pluggable DeepSeek, Gemini, and Ollama providers selected by `LLM_PROVIDER`.
- Owns adaptive multi-role simulation orchestration, safety classification, calibration, conversation memory, and streamed WebSocket events.
- Langfuse observability uses `tracing`, OpenTelemetry OTLP/HTTP protobuf, Rustls, sanitized content, and provider token usage; see `mem:architecture/ai_observability`.

## Runtime topology
- Next.js: 3000; database API: 8080; AI WebSocket: 8081; Ollama: 11434; PostgreSQL: 5432 in the development compose stack.
- The browser uses Next.js route handlers for HTTP APIs and connects directly to the configured AI WebSocket URL.
- Credentials live only in ignored service-specific `.env` files; committed examples use placeholders.
