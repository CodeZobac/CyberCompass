# CyberCompass Contributor Guide

## Architecture

CyberCompass is split into three services:

- `app/`: Next.js 15, React 19, TypeScript, Tailwind CSS, React Query, and NextAuth.
- `backend/database-service/`: Axum, SQLx, PostgreSQL, JWT authentication, and Utoipa OpenAPI documentation.
- `backend/ai-service/`: Axum WebSockets and pluggable LLM providers for streamed AI interactions.

Keep browser-facing API calls behind Next.js route handlers. Database mutations belong in the database service. Real-time AI conversation events belong in the AI service.

## Development Commands

Run services locally from the repository root:

```bash
make backend-run-db
make backend-run-ai
cd app && npm run dev
```

Useful verification commands:

```bash
cd app && npx tsc --noEmit
cd backend/ai-service && cargo test && cargo check
cd backend/database-service && cargo check
git diff --check
```

Use `docker compose up --build` for the containerized stack. The AI WebSocket listens on `/ws` at port `8081`; the database API listens on port `8080`.

## Serena Memory Workflow

- At the start of every user story or feature, use the Serena MCP memory index and read any memories relevant to the affected services, architecture, domain, or known failure modes before implementation.
- At the end of every implemented user story or feature, using the Serena MCP is mandatory: create or update durable memories describing what was implemented, including architecture, invariants, public interfaces, configuration, verification commands, and non-obvious failure modes.
- Link new memories from `core` or the appropriate parent with `mem:<memory_name>` references so future agents can discover them progressively.
- Never store secrets, personal data, temporary debugging output, commit hashes, or volatile line-level implementation notes in Serena memories.

## Implementation Conventions

- Follow the existing neo-brutalist UI: heavy black borders, offset shadows, uppercase labels, and accessible high-contrast colors.
- Preserve locale-aware routing under `app/app/[locale]/`.
- Normalize browser WebSocket URLs before connecting and keep simulation sockets open until the page leaves or the session explicitly ends.
- WebSocket protocol changes must update both Rust event payloads and TypeScript event unions.
- Every new AI feature must implement the four-layer observability hierarchy: `interaction.session` as the business-event trace root, `orchestration.flow` for agent/workflow decisions, `operation.unit` for meaningful deterministic or tool work, and `model.inference` for every model invocation. Group multi-turn traces with the business session ID, propagate relevant Langfuse context to child spans, capture provider token usage when available, and redact/truncate untrusted content before export. Do not add low-value internal spans that cannot explain behavior or attribute cost/risk.
- Keep LLM-provider credentials in ignored `.env` files. Document variable names with placeholders in `.env.example`; never commit secrets.
- Treat LLM output as untrusted. Use structured prompts, validate JSON, clamp numeric values, and provide deterministic fallbacks.
- Keep safety classification separate from role orchestration. Attribute harmful content to the correct speaker.
- Add SQL changes as forward-only numbered migrations. Register new handlers and schemas in Utoipa when exposing endpoints.
- Use dynamic SQLx queries when offline compilation metadata is unavailable.

## Verification Expectations

- Add Rust unit tests for parsers, scoring rules, safety thresholds, and deterministic state behavior.
- Run TypeScript checking for frontend changes.
- Test WebSocket changes across connection, streaming, multiple turns, safety pause/resume, manual completion, and page teardown.
- Preserve existing user changes in a dirty working tree and avoid destructive Git commands.

## Commit and Review Guidance

- Group commits by logical subsystem rather than file type.
- Use Conventional Commit-style messages such as `feat(ai): ...`, `feat(simulation): ...`, and `build(dev): ...`.
- Whenever the user asks the AI to commit changed files, stage and commit them in logical groups with professional, descriptive messages.
- After every AI-assisted commit request, delete the existing contents of `PR.md` and repopulate it with the current branch information, including the implemented changes, migrations, configuration, verification results, and logical commit list.
- Pull-request descriptions should document architecture changes, protocol additions, migrations, configuration requirements, and verification results.
