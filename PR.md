# Pull Request: Decouple AI Service and Database Communication from the Monolith

## 📝 Description

This Pull Request delivers a fully decoupled service-oriented architecture for the **Cyber Compass** platform, migrating database communication and AI evaluation workloads from the Next.js monolith into dedicated microservices located inside the `backend/` directory.

In addition to the service migration, this PR includes:
- **Migration `003_users_id_to_text.sql`** to support text-based user identifiers (e.g. Clerk/Supabase Auth) across all database handlers and Next.js proxy endpoints.
- **SQLx Build Fix**: Added `.sqlx` directory rules to `.gitignore` and untracked pre-generated query cache files that caused build failures across local and CI environments.
- **Next.js API Layer Refactoring**: Built a unified `backendProxy.ts` helper to transparently forward Next.js API route requests directly to the Rust Database Microservice.
- **Frontend & UI Component Decoupling**: Updated real-time progress hooks, analytics, achievements, authentication helpers, localized strings (`en.json`/`pt.json`), and UI components (`Dashboard.tsx`, `AIFeedback.tsx`).
- **Security Audit Cleanup**: Upgraded `next-auth` to `v4.24.11` and enforced dependency overrides, eliminating all security vulnerabilities (`0 vulnerabilities`).

---

## 🏗️ Architecture Overview

The platform is now organized into three decoupled tiers:

1. **Frontend App (Next.js 15 / React 19)**
   - Responsible for UI rendering, Next.js page routing, internationalization (`next-intl`), and client state.
   - API endpoints act as thin proxies forwarding incoming requests to the Rust database microservice.
2. **Database Microservice (`backend/database-service`)**
   - Built with **Rust, Axum, and SQLx**.
   - Handles database operations, admin management, progress tracking, analytics, and user profile management.
3. **AI Microservice (`backend/ai-service`)**
   - Powered by **ZeroClaw** using **WebSockets** for real-time streaming of AI evaluations and feedback.

---

## 🛠️ Detailed Key Changes

### 1. Database Schema & Migrations
- **`002_add_not_null_constraints.sql`**: Enforces `NOT NULL` constraints on timestamp and status columns to match Rust struct definitions.
- **`003_users_id_to_text.sql`**: Converts `users.id` column type from `UUID` to `TEXT`, enabling compatibility with text-based user identifiers across all endpoints and models.

### 2. Rust Database Service (`backend/database-service`)
- **Handlers Updated**: Refactored `admin.rs`, `analytics.rs`, `challenges.rs`, `profile.rs`, and `progress.rs` to handle string user IDs and simplified request body deserialization.
- **Auth Middleware**: Configured `Auth` extractor with `#[async_trait]` compatibility for `axum-core 0.4.5`.
- **Warning & Type Fixes**: Resolved all compilation warnings, unused imports, and lifetime parameter mismatches.

### 3. Next.js API Routes & Proxy Client (`app/`)
- **Backend Proxy Client**: Added `app/lib/backendProxy.ts` to centralize headers, error propagation, and HTTP forwarding to the Rust database service.
- **API Route Migration**: Updated `api/admin/*`, `api/challenges/*`, `api/profile/*`, `api/progress/*`, and `api/questions/*` to route requests via the backend proxy.
- **Deprecated Endpoint Cleanup**: Removed monolithic `app/app/api/ai-feedback/route.ts` (replaced by direct ZeroClaw WebSocket connection).

### 4. Frontend UI & Hooks Integration
- **`Dashboard.tsx` & `AIFeedback.tsx`**: Refactored UI components to consume streamable AI WebSocket events and microservice-backed API endpoints.
- **Hooks & Auth**: Updated `useRealtimeProgress`, `useAchievements`, `useProfileAnalytics`, `challenges.ts`, and `auth.ts`.
- **Localization**: Added missing translation keys to `en.json` and `pt.json`.

### 5. Build, Git & DevOps Enhancements
- **`.gitignore` & `.sqlx` Fix**: Added `.sqlx/` rules to `.gitignore` and untracked cached queries to fix environment compilation failures.
- **Makefiles**: Updated root [`Makefile`](file:///home/cabozzz/dev/CyberCompass/Makefile) and [`backend/Makefile`](file:///home/cabozzz/dev/CyberCompass/backend/Makefile) with clean targets for running database microservice, AI microservice, and frontend concurrently.
- **Container Orchestration**: Updated `docker-compose.yml` for unified microservice execution.

---

## 🛡️ Security Audit & Vulnerability Fixes

- Upgraded `next-auth` to `^4.24.11` (resolving peer conflicts with React 19 / Next.js 15).
- Enforced strict dependency overrides in `package.json` for `jose`, `jsonwebtoken`, `nodemailer`, `postcss`, `typeorm`, `uuid`, and `xml2js`.
- **Status**: `npm audit` reports **0 vulnerabilities**.

---

## 🚦 Verification and Status

| Component | Status | Command / Test |
| :--- | :--- | :--- |
| **`backend/database-service`** | ✅ Passed (0 errors) | `cargo check` |
| **`backend/ai-service`** | ✅ Passed (0 errors) | `cargo check` |
| **Next.js Frontend Type Check** | ✅ Passed (0 errors) | `npx tsc --noEmit` |
| **Security Audit** | ✅ Passed (0 vulnerabilities) | `npm audit` |
| **Git Working Tree** | ✅ Clean | `git status` |
