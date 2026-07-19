# User Stories V2.0 Roadmap Reference

This memory summarizes product intent from `user_stories_v2.0.md`; it is not proof that every story is implemented. Inspect code, migrations, routes, and tests before assuming status.

## Story index
- US-1: adaptive multi-role cyberbullying simulation over WebSocket.
- US-2: authenticated and anonymous progress/choice persistence with offline synchronization.
- US-3: ethical-development profile analytics, achievements, sharing, and export.
- US-4: deepfake detection learning challenge.
- US-5: disinformation/social-media simulation.
- US-6: catfishing chat simulation.
- US-7: JWT-protected administration and question approval.
- US-8: English/Portuguese localization across UI, APIs, and AI behavior.

## Cross-cutting implementation rules
- Browser-facing HTTP calls go through Next.js route handlers.
- PostgreSQL reads/mutations belong to the Rust database service; public endpoints require Utoipa registration.
- Real-time AI conversation events belong to the Rust AI WebSocket service, and protocol changes update Rust plus TypeScript unions.
- New AI work uses the four-layer observability contract in `mem:architecture/ai_observability`.
- Safety classification remains separate from orchestration; structured model output is validated and bounded.
- At story completion, use Serena MCP to document durable architecture/contracts and update the memory graph.
