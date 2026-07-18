# Technology Stack

This document details the software, frameworks, and tools used in the Cyber Compass project.

## Core Stack
- **Frontend Client**: Next.js 15.3.8, React 19.0.0.
- **Language**: TypeScript 5, JavaScript (ESNext).
- **Styling & UI**: TailwindCSS 4, Radix UI primitive components, Framer Motion 12, Lucide React icons, and IntentUI (Justd UI / Buoucoding).

## Decoupled Backend Microservices
- **Database Service (`backend/database-service`)**:
  - **Language**: Rust
  - **Framework**: Axum (HTTP web framework), Utoipa (OpenAPI/Swagger docs).
  - **Database Client**: SQLx (type-safe compile-time checked queries connecting to Supabase PostgreSQL).
- **AI Microservice (`backend/ai-service`)**:
  - **Language**: Rust
  - **Framework**: ZeroClaw AI agent runtime using WebSockets for real-time streaming feedback.

## Database
- **Database Engine**: Supabase (PostgreSQL).
- **Schema & Migrations**: `/backend/database-service/migrations/`.
  - `001_initial.sql`: Set up initial schema.
  - `002_add_not_null_constraints.sql`: Added NOT NULL constraints to defaults columns to align with compile-time type-safety in Rust.

## Authentication
- **Framework**: NextAuth.js v4.24.11 on frontend.
- **Backend Middleware**: Custom JWT signature verification using the `jsonwebtoken` crate in Rust (`backend/database-service/src/middleware/mod.rs`).

## AI Integration
- **Local Dev Model**: Ollama (`ollama/ollama:latest`) running a customized version of `ALIENTELLIGENCE/psychologistv2`.
- **Cloud Model**: Google Gemini API.
- **Integration Layer**: ZeroClaw engine inside `backend/ai-service`.

## Internationalization & State Management
- **Internationalization**: `next-intl` v4.0.2. Locales: English (`en`) and Portuguese (`pt`). Translation JSON files reside in `/app/messages`.
- **State Management / Client Querying**: TanStack React Query v5.80.6 with offline sync capabilities (`@tanstack/query-sync-storage-persister`, `idb`, `idb-keyval`).
