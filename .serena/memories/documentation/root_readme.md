# Root README contract

The repository root `README.md` is the canonical onboarding and architecture overview for CyberCompass.

It documents the current three-service topology from `mem:core`: Next.js on port 3000, the Rust database API on 8080 with PostgreSQL and Swagger UI, and the Rust AI WebSocket service on 8081 at `/ws`, with optional Ollama on 11434.

The setup guide must keep these configuration invariants visible:
- `NEXTAUTH_SECRET` and database-service `JWT_SECRET` match.
- JWT issuer/audience match between the web and database service.
- `ZEROCLAW_INTERNAL_TOKEN` matches between Rust services.
- `PROGRESS_ENCRYPTION_KEY` is a base64-encoded 32-byte key.
- Google OAuth credentials configure sign-in.
- `LLM_PROVIDER` supports `deepseek`, `gemini`, and `ollama`; provider credentials remain in ignored `.env` files.
- The database service applies SQLx migrations at startup.
- `make clean` destroys Docker volumes and must be labeled destructive.

The README describes only code-backed features and distinguishes local three-terminal startup from Docker Compose. Verify documentation-only changes with `git diff --check` and cross-check commands/configuration against Makefiles, Compose, manifests, `.env.example` files, route trees, and service entry points.

Related memories: `mem:core`, `mem:project/tech_stack`, `mem:project/suggested_commands`, `mem:project/conventions`.