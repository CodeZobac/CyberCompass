# Pull Request: Add Four-Layer Langfuse Observability

## Description

This pull request introduces production-oriented AI observability for the Rust AI service using Langfuse's OpenTelemetry ingestion endpoint.

Every business-relevant WebSocket event now produces an independent trace, while all turns from the same simulation are grouped through a shared Langfuse session ID. The implementation captures orchestration decisions, meaningful deterministic operations, tool execution, model invocations, provider token usage, failures, and final evaluation results without exposing raw credentials or unrestricted user content.

## Architecture

```mermaid
flowchart TD
    A[interaction.session<br/>WebSocket business event] --> B[orchestration.flow<br/>workflow and agent decisions]
    B --> C[operation.unit<br/>tools and deterministic evaluations]
    B --> D[model.inference<br/>LLM generation]
    C --> D
```

### Layer 1 — Interaction Session

- Creates one root `interaction.session` trace for each simulation start, intervention, resume, completion, or legacy evaluation event.
- Uses `parent = None` so each event remains an independent trace.
- Groups related traces with the simulation UUID in `langfuse.session.id`.
- Records channel, product, event, environment, release, sanitized input, and processing outcome.

### Layer 2 — Orchestration Flow

- Adds `orchestration.flow` spans for simulation setup, intervention handling, adaptive role planning, calibration, and legacy feedback.
- Captures strategy, phase, turn, selected roles, terminal state, fallback behavior, and completion decisions.

### Layer 3 — Operation Unit

- Adds `operation.unit` spans around role-transition tools, safety evaluation, and deterministic calibration scoring.
- Avoids tracing low-value memory reads, history formatting, WebSocket pings, and individual output chunks.

### Layer 4 — Model Inference

- Routes every Gemini, DeepSeek, and Ollama invocation through `model.inference`.
- Records inference purpose, provider, model, parameters, sanitized input/output, status, and GenAI semantic attributes.
- Captures native input, output, total, and cached token counts when supplied by the provider.
- Leaves unavailable token counts and costs unset rather than estimating them.

## Langfuse Integration

- Added a single observability module responsible for configuration, OpenTelemetry provider initialization, OTLP export, tracing subscriber composition, sanitization, and shutdown.
- Uses batched OTLP over HTTP/protobuf with Basic authentication and Langfuse ingestion version 4.
- Uses Rustls for HTTPS transport. Both `reqwest-blocking-client` and `reqwest-rustls` are explicitly enabled to prevent runtime `HTTP export failed: network error` failures.
- Flushes pending spans during graceful service shutdown.
- Fails open when tracing is disabled, credentials are absent, exporter setup fails, or Langfuse is temporarily unavailable.

## Privacy and Safety

- Redacts email addresses, phone numbers, IP addresses, URLs, bearer tokens, API keys, and token-like credentials before export.
- Truncates observation content to a configurable limit between 256 and 32,000 characters; the default is 4,000.
- Adds SHA-256 hashes and original character counts for correlation without retaining the complete source value.
- Sanitizes provider errors before assigning them to telemetry status fields.
- Does not propagate `user_id` because the AI WebSocket does not currently authenticate end-user identity.
- Keeps all Langfuse and LLM credentials in ignored `.env` files.

## Provider Changes

- Added a shared `LlmOutput` response containing streamed chunks and optional `TokenUsage`.
- Gemini parses `usageMetadata` token fields.
- DeepSeek parses prompt, completion, total, and prompt-cache-hit token fields.
- Ollama parses prompt evaluation and output evaluation counts.
- Added provider response fixtures covering usage extraction.

## Configuration

```env
LANGFUSE_ENABLED=true
LANGFUSE_OTLP_ENDPOINT=https://cloud.langfuse.com/api/public/otel/v1/traces
LANGFUSE_PUBLIC_KEY=pk-lf-YOUR_PUBLIC_KEY
LANGFUSE_SECRET_KEY=sk-lf-YOUR_SECRET_KEY
LANGFUSE_ENVIRONMENT=development
LANGFUSE_RELEASE=local
LANGFUSE_CONTENT_MAX_CHARS=4000
```

The Docker Compose AI service forwards the same variables. Langfuse remains disabled by default unless it is explicitly enabled and both credentials are present.

## Contributor Guidance

- Updated `AGENTS.md` to require the same four-layer hierarchy for every future AI feature.
- Added a mandatory Serena workflow for every user story and feature: consult relevant memories before implementation and document durable results through Serena MCP at completion.
- Refreshed the Serena core, conventions, commands, completion, technology-stack, and roadmap memories to describe the current three-service architecture instead of the retired Next.js monolith.
- Documented the architecture, privacy rules, provider usage contract, TLS requirement, and verification workflow in Serena memory `architecture/ai_observability`.

## Verification

| Check | Result |
|---|---:|
| `cd backend/ai-service && cargo test` | 12 passed |
| `cd backend/ai-service && cargo check` | Passed |
| Rustls exporter feature inspection | Passed |
| Authenticated Langfuse OTLP connectivity | HTTP 200 |
| `git diff --check` | Passed |

Tests cover content redaction, truncation, stable hashing, provider usage parsing, existing orchestrator JSON parsing, deterministic scoring, mediator constraints, and participant disengagement behavior.

## Commits

- `feat(ai): add four-layer Langfuse observability`
- `build(ai): configure Langfuse OTLP export`
- `docs(ai): document observability architecture`
- `docs(project): refresh Serena architecture memories`
