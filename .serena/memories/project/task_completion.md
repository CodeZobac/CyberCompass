# Task Completion Workflow

## Before implementation
- For every user story or feature, list Serena memories and read those relevant to the affected services/domain.
- Confirm service ownership, public interfaces, existing dirty-tree changes, and required compatibility before editing.

## Verification by subsystem
- Frontend: `cd app && npx tsc --noEmit`; validate both locales and offline behavior when affected.
- AI service: `cd backend/ai-service && cargo test && cargo check`; exercise connection, streaming, multiple turns, safety pause/resume, manual completion, and teardown when WebSockets change.
- Database service: `cd backend/database-service && cargo check`; test migrations/authorization and confirm Utoipa registration when APIs change.
- All changes: `git diff --check`.
- Add focused unit tests for parsers, scoring, safety thresholds, deterministic state, redaction, and provider response mapping as applicable.

## Documentation and handoff
- At the end of every implemented user story or feature, use Serena MCP to create or update durable memories with architecture, invariants, interfaces, commands, and non-obvious failure modes.
- Link new memories from `core` or another appropriate parent using `mem:<name>`.
- Do not store secrets, user data, temporary debugging output, commit hashes, or volatile line-level notes.
- Update `AGENTS.md`, configuration examples, migrations, protocol docs, and PR documentation when their contracts change.
- Group commits by logical subsystem using Conventional Commit messages and report verification results accurately.
