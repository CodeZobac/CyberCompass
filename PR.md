# Pull Request: Decouple AI Service and Database Communication from the Monolith

## 📝 Description

This Pull Request delivers a fully decoupled service-oriented architecture for the **Cyber Compass** platform, migrating the monolithic Next.js backend and AI capabilities into dedicated microservices located inside the `backend/` directory.

Additionally, this PR resolves **50 compilation errors and 8 compiler warnings** in the database service, and fixes **all 11 security vulnerabilities** in the Next.js frontend dependencies.

---

## 🏗️ Architecture Overview

The system is now decoupled into three primary tiers:
1. **Frontend App (Next.js)**: Responsible purely for UI rendering, routing, internationalization (`next-intl`), and client-side state.
2. **Database Microservice (`backend/database-service`)**: Built with **Rust, Axum, and SQLx** to handle secure database communication, session verification, and content queries.
3. **AI Microservice (`backend/ai-service`)**: Powered by **ZeroClaw**, using **WebSockets** for real-time bidirectional streaming of AI psychologist evaluations.

---

## 🛠️ Key Changes

### 1. Database Schema and Migrations
* Added migration `002_add_not_null_constraints.sql` to enforce `NOT NULL` constraints on columns with defaults (e.g., `created_at`, `updated_at`, `is_completed`) across all tables.
* This aligns the PostgreSQL database schema with Rust struct models, removing unwanted `Option<T>` wrappers and resolving SQLx compile-time query type mismatches.

### 2. Backend Compilation Resolutions
* **Lifetime Mismatches (E0195)**: Added `#[async_trait]` to `FromRequestParts<S> for Auth` in `middleware/mod.rs` to match the trait bounds of `axum-core 0.4.5`.
* **Trait Scope Fixes (E0599)**: Added `use axum::response::IntoResponse;` in `analytics.rs` so `.into_response()` resolves correctly.
* **SQLx Offline Cache**: Ran `cargo sqlx prepare` to generate the `.sqlx/` query cache so the database service compiles completely offline.
* **Type and Iterator Adjustments**:
  * Fixed options list type coercion in `admin.rs`.
  - Updated `option_is_correct` from `Option<bool>` to `bool` in `analytics.rs`.
  - Wrapped progress joins in `Some()` and iterated `body.items` by reference in `progress.rs` to avoid borrow checker errors.
* **Compiler Warning Cleanup**: Removed unused imports, wildcard imports, and unused modules in `challenges.rs`, `models/mod.rs`, and `main.rs`.

### 3. Frontend & Container Orchestration
* **WebSocket Integration**: Added a custom `useAIFeedback` hook in `app/lib/hooks/useAIFeedback.ts` to connect to ZeroClaw and process streaming `feedback_chunk` and `error` events.
* **Docker Compose**: Configured `docker-compose.yml` to orchestrate:
  - `web` (Next.js frontend)
  - `backend-service` (Rust database API)
  - `zeroclaw-service` (ZeroClaw AI WebSocket server)
  - `supabase-db` (Supabase Postgres local instance)

### 4. Dependency Security Audit & Resolution
* Upgraded `next-auth` to `^4.24.11` to replace the insecure legacy `v3.29.10` installation, fixing its direct vulnerabilities and resolving peer conflicts with React 19 / Next.js 15.
* Set dependency `overrides` in `package.json` to force patched versions of vulnerable transitive dependencies:
  * `jose` (resource exhaustion JWE flaw)
  * `jsonwebtoken` (token forgeability / RSA-to-HMAC flaws)
  * `nodemailer` (SMTP command injection, DoS, list-header flaws)
  * `postcss` (XSS via unescaped style tags)
  * `typeorm` (SQL injection flaws)
  * `uuid` (out-of-bounds bounds checks)
  * `xml2js` (prototype pollution)
* **Status**: `npm audit` now reports **0 vulnerabilities**.

### 5. Documentation & Serena Memories
* Updated `migration_plan.md` to reflect the completed status.
* Updated Serena memories `project/tech_stack` and `project/suggested_commands` to include the decoupled Rust stack details.

---

## 🚦 Verification and Testing

* **`backend/database-service`**: `cargo check` succeeds with `0` errors.
* **`backend/ai-service`**: `cargo check` succeeds with `0` errors.
* **SQLx Cache**: Verified query schemas against Supabase DB successfully using `cargo sqlx prepare`.
* **Frontend App**: `npx tsc --noEmit` checks types with `0` errors, and `npm audit` reports `0` security vulnerabilities.

