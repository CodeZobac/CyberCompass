# User Stories V2.0 Reference

8 user stories aligned to the Rust-based decoupled architecture.

## Story Index
- **US-1**: Multi-Role Cyberbullying Simulation — ZeroClaw multi-role agent with WebSocket streaming, custom `Tool` impls for role transitions, `Memory` trait for conversation persistence.
- **US-2**: Progress and Choice Persistence — Rust Axum + SQLx endpoints for CRUD, JWT auth via `jsonwebtoken` crate, offline sync via React Query persister.
- **US-3**: Ethical Development Summary — Server-side analytics computed in Rust, ZeroClaw `analyze_progress` WebSocket event for AI-powered recommendations, Recharts dashboard.
- **US-4**: Deepfake Detection Challenge — ZeroClaw tools for media analysis and adaptive difficulty, Axum endpoints for i18n challenge content via SQLx.
- **US-5**: Disinformation Social Media Sim — ZeroClaw generates dynamic posts via WebSocket, `Memory` trait tracks engagement for algorithm impact, Axum handles session/scoring.
- **US-6**: Catfishing Chat Simulation — ZeroClaw character persona via `Memory`, custom tools for red flag revelation, bidirectional WS chat, Axum session endpoints.
- **US-7**: Admin Panel — Axum admin-guarded endpoints with JWT role claims, SQLx transactions for question approval workflow, Utoipa OpenAPI docs.
- **US-8**: Internationalization — `next-intl` frontend, Axum `locale` param, SQLx i18n table joins, ZeroClaw locale-aware system prompts.

## Cross-Cutting Patterns
- All AI interactions use WebSocket (not HTTP POST) via ZeroClaw channels.
- All database access goes through Rust SQLx (compile-time checked queries), never direct Supabase JS client.
- All REST endpoints are Utoipa-annotated and browsable at `/swagger-ui`.
- Frontend is a pure rendering layer; no server-side DB or AI logic in Next.js.
