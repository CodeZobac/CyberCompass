# AI Observability (Langfuse)

## Mandatory four-layer trace shape
- One root trace per business-relevant WebSocket event; group all turns with the simulation UUID as `langfuse.session.id`.
- Layer 1: `interaction.session` — system boundary, channel/product/event context, sanitized input and final outcome.
- Layer 2: `orchestration.flow` — workflow/agent strategy, branches, turn state, fallback and terminal path.
- Layer 3: `operation.unit` — meaningful deterministic work and tool/service calls only; do not trace trivial memory/history/chunk operations.
- Layer 4: `model.inference` — every LLM call, including purpose, provider/model, parameters, latency, status, token usage and sanitized I/O.
- Golden rule: trace only events that explain behavior or attribute cost/risk.

## Implementation
- Rust singleton: `backend/ai-service/src/observability.rs`; initialize once from `main.rs`, combine fmt logs with `tracing-opentelemetry`, export batched OTLP/HTTP protobuf, flush on graceful shutdown.
- Decorator convention: `#[tracing::instrument(...)]`; root event decorators use `parent = None`. Enrich the current span with Langfuse/GenAI attributes inside the function when values become available.
- Manual OTLP mapping uses `langfuse.trace.*`, `langfuse.observation.*`, `langfuse.session.id`, and `gen_ai.*`. Propagate session/environment/release and stable business metadata to relevant child spans.
- Provider contract returns `LlmOutput { chunks, usage }`; Gemini, DeepSeek and Ollama adapters parse native input/output/total/cached token fields. Never invent token counts or costs when absent.
- Automated safety and calibration evaluations are structured spans under orchestration; deterministic threshold/scoring work is an operation span.

## Privacy and reliability
- Treat model/user content as untrusted. Before export: redact emails, phones, IPs, URLs and credential/token patterns; truncate to configured bounds; attach SHA-256 and original character count.
- Never export API keys, authorization headers or unsanitized provider error bodies.
- Fail open: disabled/missing/broken telemetry must not alter WebSocket behavior or AI responses.
- HTTPS requires `opentelemetry-otlp` features `reqwest-blocking-client` plus `reqwest-rustls`; omitting TLS produces `BatchSpanProcessor.ExportError: HTTP export failed: network error`.
- Langfuse is disabled by default and enabled only with `LANGFUSE_ENABLED=true` plus both keys. Endpoint, environment, release and content limit are environment-configured; secrets stay in ignored `.env` files.

## Verification
- Provider response fixtures cover usage parsing.
- Redaction, truncation and hashing require unit tests.
- Run `cargo test`, `cargo check`, and `git diff --check` for observability changes.
