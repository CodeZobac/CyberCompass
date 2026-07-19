# Suggested Commands

Run commands from the repository root unless a command includes `cd`.

## Local services
```bash
make backend-run-db
make backend-run-ai
cd app && npm run dev
```
- Database REST API: port 8080.
- AI WebSocket: `/ws` on port 8081.
- Next.js app: port 3000.

## Verification
```bash
cd app && npx tsc --noEmit
cd backend/ai-service && cargo test && cargo check
cd backend/database-service && cargo check
git diff --check
```
Run only the checks relevant to the changed subsystems, plus `git diff --check`.

## Docker
```bash
docker compose up --build
docker compose logs -f
docker compose down
```
- `make start` starts the stack and initializes the Ollama model.
- `make clean` runs `docker compose down -v` and destroys persisted database/model volumes; use only when data removal is intended.
- Rebuild `zeroclaw-service` after Rust AI dependency or Docker changes:
```bash
docker compose up -d --build zeroclaw-service
```

## Database migrations
From `backend/database-service/` with a valid `DATABASE_URL`:
```bash
cargo sqlx migrate run
```
Use dynamic SQLx queries if offline metadata is unavailable; do not generate or commit accidental local cache files.
