# CyberCompass

CyberCompass is a bilingual cyber-ethics learning platform for practicing difficult online decisions in a safe environment. It combines structured learning challenges, interactive simulations, progress analytics, and AI-assisted feedback across topics such as cyberbullying, deepfakes, disinformation, and catfishing.

The interface is available in English and Portuguese.

## What is included

- Google sign-in with stateless NextAuth JWT sessions
- Locale-aware English and Portuguese application routes
- Cyberbullying and disinformation simulations
- Deepfake detection challenges with adaptive AI feedback
- Catfishing and cyber-safety learning content
- Authenticated and anonymous progress tracking
- Ethical-development analytics, achievements, profile sharing, and PDF export
- Community question submission
- Role-protected administration for users, categories, challenges, and submitted questions
- Pluggable DeepSeek, Gemini, and local Ollama model providers
- Optional Langfuse/OpenTelemetry tracing for AI interactions
- OpenAPI documentation for the database API

## Architecture

CyberCompass is split into three application services:

```text
Browser
  ├── HTTP ───────> Next.js (port 3000)
  │                   └── route handlers ─────> Database service (port 8080)
  │                                                └── PostgreSQL (port 5432)
  └── WebSocket ──> AI service (port 8081, /ws)
                       ├── DeepSeek / Gemini
                       ├── Ollama (port 11434)
                       └── internal challenge context ─> Database service
```

| Directory | Responsibility | Main technologies |
| --- | --- | --- |
| `app/` | User interface, localization, authentication, client state, and browser-facing API route handlers | Next.js 15, React 19, TypeScript, Tailwind CSS 4, NextAuth, next-intl, React Query |
| `backend/database-service/` | Persistence, JWT authorization, progress, analytics, challenges, simulations, and administration | Rust, Axum, SQLx, PostgreSQL, Utoipa |
| `backend/ai-service/` | Real-time AI orchestration, safety checks, streamed feedback, tools, memory, and model-provider integrations | Rust, Axum WebSockets, Tokio, OpenTelemetry |

Browser-facing database requests stay behind Next.js route handlers. PostgreSQL mutations belong to the database service, while real-time AI events belong to the AI WebSocket service.

## Prerequisites

For local development:

- Node.js 20 or newer and npm
- Rust stable and Cargo
- PostgreSQL 15 or newer
- `make`

For the containerized stack:

- Docker Engine with Docker Compose
- An NVIDIA GPU and NVIDIA Container Toolkit for the current Ollama GPU reservation, or an external DeepSeek/Gemini provider

Google OAuth credentials are required to sign in. At least one supported LLM provider must also be configured.

## Configuration

Copy the committed examples before starting services locally:

```bash
cp app/.env.example app/.env
cp backend/database-service/.env.example backend/database-service/.env
cp backend/ai-service/.env.example backend/ai-service/.env
```

Replace every placeholder. In particular:

- `NEXTAUTH_SECRET` in `app/.env` must equal `JWT_SECRET` in the database service.
- `JWT_ISSUER` and `JWT_AUDIENCE` must match between the web and database services.
- `ZEROCLAW_INTERNAL_TOKEN` must match between both Rust services.
- `PROGRESS_ENCRYPTION_KEY` must be a base64-encoded 32-byte key. Generate one with `openssl rand -base64 32`.
- `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET` configure Google sign-in.
- `NEXT_PUBLIC_ZCLAW_WS_URL` points the browser to the AI service. The client normalizes the URL to `/ws`.

### Choose an AI provider

Set `LLM_PROVIDER` in `backend/ai-service/.env` to one of:

| Value | Required configuration |
| --- | --- |
| `deepseek` | `DEEPSEEK_API_KEY`, with optional base URL and model overrides |
| `gemini` | `GEMINI_API_KEY`, with an optional `GEMINI_MODEL` |
| `ollama` | `OLLAMA_HOST` and `OLLAMA_MODEL` |

If `LLM_PROVIDER` is omitted, the service selects Gemini when a Gemini key is present and otherwise falls back to Ollama.

Langfuse tracing is disabled by default. To enable it, set `LANGFUSE_ENABLED=true` and provide both Langfuse keys in the AI service environment.

## Run locally

Start PostgreSQL first and create the database referenced by `DATABASE_URL`. Then run each service in a separate terminal from the repository root:

```bash
make backend-run-db
```

```bash
make backend-run-ai
```

```bash
cd app
npm install
npm run dev
```

The database service applies pending SQLx migrations automatically at startup.

Once running:

- Web application: <http://localhost:3000>
- Database API: <http://localhost:8US-4: Interactive Deepfake Detection Challenge080>
- Swagger UI: <http://localhost:8080/swagger-ui>
- OpenAPI document: <http://localhost:8080/api-docs/openapi.json>
- AI health check: <http://localhost:8081/health>
- AI WebSocket: `ws://localhost:8081/ws`

## Run with Docker Compose

The Compose file reads required shared values from the root `.env`. At minimum, configure:

```dotenv
JWT_SECRET=replace-with-the-same-value-used-by-nextauth
ZEROCLAW_INTERNAL_TOKEN=replace-with-a-long-random-secret
PROGRESS_ENCRYPTION_KEY=replace-with-a-base64-encoded-32-byte-key
LLM_PROVIDER=deepseek
DEEPSEEK_API_KEY=replace-with-your-provider-key
```

Keep the service-specific environment files configured as well; the development web container mounts `app/`.

Build and start the complete stack:

```bash
docker compose up --build
```

Or use the Make targets:

```bash
make build
make start
make logs
```

`make start` also waits for Ollama and creates the local `cyber-compass:latest` model from `Modelfile`.

Stop the stack with:

```bash
make stop
```

> `make clean` runs `docker compose down -v` and permanently removes the development PostgreSQL and Ollama volumes.

## Development

Useful commands from the repository root:

```bash
# Type-check the frontend
cd app && npx tsc --noEmit

# Test and check the AI service
cd backend/ai-service && cargo test && cargo check

# Check the database service
cd backend/database-service && cargo check

# Run both Rust test suites
make backend-test

# Check patches for whitespace errors
git diff --check
```

Apply database migrations manually when needed:

```bash
cd backend/database-service
cargo sqlx migrate run
```

New schema changes belong in forward-only, numbered SQL files under `backend/database-service/migrations/`.

## Project layout

```text
.
├── app/
│   ├── app/[locale]/             # Localized pages
│   ├── app/api/                  # Browser-facing HTTP route handlers
│   ├── app/components/           # React UI and feature components
│   ├── lib/                      # API clients, hooks, auth, and shared logic
│   └── messages/                 # English and Portuguese catalogs
├── backend/
│   ├── database-service/
│   │   ├── migrations/           # Forward-only PostgreSQL migrations
│   │   └── src/                  # Axum REST API, models, middleware, and SQLx
│   └── ai-service/
│       └── src/                  # WebSocket protocol, orchestration, tools, and LLMs
├── docker-compose.yml
├── Makefile
├── Modelfile
└── create-model.sh
```

## Contribution notes

- Preserve locale-aware routing under `app/app/[locale]/` and update both message catalogs for user-facing text.
- Keep browser HTTP calls behind Next.js route handlers.
- Register new public database handlers and schemas in Utoipa.
- Update Rust WebSocket payloads and the corresponding TypeScript event unions together.
- Treat LLM output as untrusted: validate structured output, clamp values, and retain deterministic fallbacks.
- Never commit credentials. Keep real values in ignored `.env` files.

See [AGENTS.md](AGENTS.md) for the complete contributor and verification guide.

## License

This project is licensed under the terms in [LICENSE.md](LICENSE.md).
