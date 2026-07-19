# Cyber Compass Core Memory

Cyber Compass is an educational platform for cyber ethics built as a Next.js monolith with an external Ollama/Gemini AI service and Supabase database.

## Source Map
- `/app`: Main Next.js 15 application codebase.
  - `/app/app`: Next.js App Router routes and page components.
    - `/app/app/[locale]`: Localized UI routes (using `next-intl`).
    - `/app/app/api`: Server-side API endpoints (AI feedback, auth, progress).
  - `/app/components`: Reusable UI components.
  - `/app/lib`: Backend-facing libraries and utility modules (Supabase, Gemini, auth).
  - `/app/messages`: JSON files containing English/Portuguese translations.
- `/implementations`: Documentation for specific features and implementations.
- `/docker-compose.yml`: Defines the local environment (Next.js web service and Ollama AI service).
- `/Makefile`: Project orchestration for setup and environment.
- `/Modelfile`: Configuration for building the custom AI model locally.

## Project Invariants
- **Monolithic Architecture**: The `/app` directory contains both Next.js frontend pages and server-side API routes that directly interface with database & AI.
- **AI Service**: Originally designed around Ollama, now aliased/integrated with Google Gemini API via `/app/lib/gemini.ts`.
- **Database**: Supabase PostgreSQL with custom NextAuth adapter (`SupabaseAdapter`).
- **Multilingual Support**: English (`en`) and Portuguese (`pt`).

## Project Documentation Maps
For detailed guides, consult the following memories:
- **Tech Stack & Environment Setup**: `mem:project/tech_stack`
- **Suggested Commands & Workflows**: `mem:project/suggested_commands`
- **Codebase Conventions & Design Patterns**: `mem:project/conventions`
- **Verification & Task Completion**: `mem:project/task_completion`
- **Mandatory AI observability architecture, Langfuse integration, privacy and provider usage**: `mem:architecture/ai_observability`