# CyberCompass Core

CyberCompass is a cyber-ethics education platform split into three services.

## Architecture
- `app/`: Next.js 15/React 19 browser application. Locale-aware UI lives under `app/app/[locale]/`; browser-facing APIs are Next.js route handlers under `app/app/api/`.
- `backend/database-service/`: Rust Axum REST API. Owns PostgreSQL access, SQLx queries/migrations, JWT authorization, business persistence, analytics, admin operations, and Utoipa/OpenAPI.
- `backend/ai-service/`: Rust Axum WebSocket service at `/ws`. Owns real-time AI orchestration, safety classification, deterministic tools, conversation memory, streamed events, and pluggable DeepSeek/Gemini/Ollama providers.
- `docker-compose.yml`: web, database service, AI WebSocket service, Ollama, and PostgreSQL topology.
- Browser calls stay behind Next.js route handlers; route handlers proxy persistence to the database service. Browser WebSockets connect to the AI service.
- Database mutations never belong in the frontend. Real-time AI conversation events never belong in the database service.

## Stable invariants
- Preserve locale routing and English/Portuguese catalogs.
- SQL changes are forward-only numbered migrations; public database endpoints require Utoipa registration.
- WebSocket wire changes update Rust payloads and TypeScript event unions together.
- LLM output is untrusted: structured prompts, JSON validation, bounded numeric values, deterministic fallback, and correct speaker attribution.
- Every AI feature follows the mandatory four-layer Langfuse hierarchy in `mem:architecture/ai_observability`.
- Feature work uses relevant Serena memories during discovery and updates durable Serena documentation when implementation completes.

## Documentation map
- Stack and service ownership: `mem:project/tech_stack`
- Commands: `mem:project/suggested_commands`
- Coding and architecture conventions: `mem:project/conventions`
- Completion workflow: `mem:project/task_completion`
- Product roadmap/user-story intent: `mem:project/user_stories`
- Interactive deepfake media challenge, scoring, adaptive difficulty, WebSocket feedback, and personal-media privacy: `mem:features/deepfake_detection_challenge`
- Viral disinformation feed simulation contracts and scoring: `mem:features/disinformation_simulation`
- Simulation persistence, migration 010, milestones, and unified analytics: `mem:features/simulation_persistence_analytics`
- Shared navbar/account menu/footer visual contract: `mem:frontend/navigation_footer_design`
- Signed-out home-page visual and content contract: `mem:frontend/guest_landing_design`
- Category landing and case-file training experience: `mem:frontend/category_training_routes`
- Profile learning-record information architecture: `mem:frontend/profile_learning_record`
- Admin content CRUD, publication, approval, role authorization, and API contracts: `mem:features/admin_content_management`
- Community question submission visual and form contract: `mem:frontend/submit_question_design`
- AI observability, privacy, usage, and OTLP TLS: `mem:architecture/ai_observability`
- Canonical root onboarding and README configuration contract: `mem:documentation/root_readme`
