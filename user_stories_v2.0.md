# User Stories V2.0 - CyberCompass

> **Architecture Context:** CyberCompass V2.0 migrates from a Next.js monolith to a three-tier architecture:
> - **Frontend:** Next.js 15 (UI rendering, routing, `next-intl` i18n, React Query)
> - **Backend API:** Rust service (Axum + Utoipa + SQLx for Supabase/PostgreSQL)
> - **AI Microservice:** ZeroClaw runtime (Rust-based autonomous agent, WebSocket streaming)

---

## US-1: Multi-Role Cyberbullying Simulation Agent

As a user learning about cyberbullying, I need an interactive simulation with a multi-role AI agent that alternates between victim, attacker, and mediator roles, so I can practice intervention strategies in realistic scenarios with strategic human-in-the-loop moments.

**Acceptance Criteria:**
- Agent switches seamlessly between 3 distinct roles (victim, attacker, mediator)
- Conversation pauses at critical moments for user intervention input
- User responses are evaluated and educational feedback is provided
- Emotional intensity adapts based on user progress and responses
- Scenario difficulty scales with user competency
- Conversation memory maintained throughout simulation via ZeroClaw's `Memory` trait
- Multiple cyberbullying scenarios available (social media, gaming, messaging)
- Real-time sentiment analysis of user interventions

**Tech Stack:**
- **AI Orchestration:** ZeroClaw runtime with custom `Tool` implementations for role transitions, registered via `Registry::register_tool()`. Each role (victim, attacker, mediator) is modeled as a distinct system prompt configuration within ZeroClaw's `Provider` layer.
- **Communication:** WebSocket channel between Next.js frontend and ZeroClaw. The frontend opens a persistent WS connection; ZeroClaw streams `TextDelta` events back in real-time for a typing-effect UI.
- **State & Memory:** ZeroClaw's built-in `Memory` trait (`Registry::set_memory()`) persists conversation context across simulation turns. Simulation metadata (scenario ID, difficulty level) is stored via the Rust backend's SQLx layer.
- **Backend Integration:** Axum endpoint (`POST /api/v1/simulations`) creates simulation sessions. Progress is persisted to Supabase via SQLx with Utoipa-annotated OpenAPI docs.
- **Frontend:** Next.js React components consume WebSocket messages via a custom `useWebSocket` hook with React Query for session metadata.

**Context:** Interactive simulations provide safe environments for users to practice ethical decision-making and cyberbullying intervention strategies without real-world consequences.

---

## US-2: Progress and Choice Persistence

Como utilizador, quero que o meu progresso e as minhas escolhas sejam guardadas, so que possa continuar a minha jornada de aprendizagem e ver a minha evolução ao longo do tempo.

**Acceptance Criteria:**
- User authentication and session management
- Progress tracking across all cybersecurity challenges
- Choice history with timestamps and outcomes
- Resume functionality for incomplete simulations
- Cross-device synchronization of user data
- Export functionality for progress reports
- Secure data encryption for sensitive information
- Offline capability with sync when reconnected

**Tech Stack:**
- **Backend API:** Rust Axum service handles all data persistence. Routes annotated with `#[utoipa::path]` macros expose OpenAPI-documented endpoints:
  - `GET /api/v1/progress` — retrieve user progress
  - `POST /api/v1/progress` — record challenge completion
  - `POST /api/v1/progress/sync` — merge offline progress
- **Database:** SQLx (compile-time checked queries) connecting to Supabase PostgreSQL. Replaces the current `@supabase/supabase-js` client. All tables (`user_challenge_progress`, `anonymous_progress`, `progress_sync_log`) are accessed via typed Rust structs.
- **Authentication:** NextAuth.js on the frontend issues JWTs. The Rust backend validates JWT signatures using `jsonwebtoken` crate and extracts user claims for authorization. Replaces the custom `SupabaseAdapter`.
- **Offline Sync:** React Query with `@tanstack/query-sync-storage-persister` on the frontend caches mutations in IndexedDB (`idb-keyval`). On reconnection, batched sync requests are sent to the Rust backend's `/progress/sync` endpoint.
- **Frontend:** Next.js pages fetch progress data via React Query hooks targeting the Rust backend URL.

**Context:** Persistent progress tracking enables personalized learning paths and helps users understand their development over time, increasing engagement and learning effectiveness.

---

## US-3: Ethical Development Summary and Improvement Areas

Como utilizador, quero ver um resumo do meu desenvolvimento ético e áreas para melhoria, para que possa entender o meu progresso e focar nas competências que preciso de desenvolver.

**Acceptance Criteria:**
- Comprehensive dashboard showing ethical development metrics
- Visual progress charts and competency radar
- Identification of strength and improvement areas
- Personalized recommendations for skill development
- Historical trend analysis over time
- Comparison with anonymized peer benchmarks
- Actionable insights and learning path suggestions
- Gamification elements (badges, achievements, levels)

**Tech Stack:**
- **Backend API:** Rust Axum service computes analytics server-side. Endpoints:
  - `GET /api/v1/profile/analytics` — aggregated metrics, category scores, streaks
  - `GET /api/v1/profile/achievements` — earned badges and levels
  - `GET /api/v1/profile/share` — generate shareable profile links
- **Database:** SQLx queries against `user_challenge_progress`, `user_achievements`, and `challenges` tables. Aggregation (per-category accuracy, completion rates) computed in SQL for performance.
- **AI-Powered Recommendations:** ZeroClaw processes analytics data via a dedicated WebSocket event (`analyze_progress`) and returns personalized learning path suggestions streamed back to the frontend in real-time.
- **Frontend:** Recharts library for data visualization (radar charts, bar charts, progress arcs). React Query fetches analytics from the Rust backend. Framer Motion animates dashboard transitions.
- **Swagger UI:** All analytics endpoints are documented via Utoipa and browsable at `/swagger-ui` on the Rust backend.

**Context:** Self-reflection and progress awareness are crucial for ethical development. Users need clear feedback on their growth to maintain motivation and identify areas requiring additional focus.

---

## US-4: Interactive Deepfake Detection Challenge

As a user learning about deepfakes, I need an interactive challenge where I analyze audio/video content to determine if it's authentic or artificially generated, so I can develop skills to identify fabricated realities in real-world scenarios.

**Acceptance Criteria:**
- Present users with audio clips (voice deepfakes) and video content for analysis
- Users must identify content as "Real" or "Deepfake" within time constraints
- AI provides detailed feedback highlighting detection clues and techniques
- Progressive difficulty levels from obvious to sophisticated deepfakes
- Educational tooltips explaining deepfake creation methods and red flags
- Real-time confidence scoring based on user's detection accuracy
- Integration with user's own voice/image for personalized deepfake examples
- Post-analysis breakdown of key indicators missed or correctly identified

**Tech Stack:**
- **AI Orchestration:** ZeroClaw runtime with custom `Tool` implementations registered via `Registry::register_tool()` for:
  - Media analysis tools that inspect audio/video metadata
  - Adaptive difficulty tools that query the user's historical accuracy from the Rust backend
- **Communication:** WebSocket streaming from ZeroClaw to the frontend. After a user submits their "Real" or "Deepfake" verdict, ZeroClaw streams detailed feedback as `TextDelta` events (visible as a typing animation). An `isFinished` flag signals completion.
- **Backend API:** Rust Axum endpoints manage challenge content and scoring:
  - `GET /api/v1/challenges?category=deepfakes&locale=pt` — fetch challenge set with i18n
  - `POST /api/v1/challenges` — submit verdict, compute score
- **Database:** SQLx queries against `challenges`, `challenges_i18n`, `challenge_options`, and `challenge_options_i18n` tables for localized content retrieval. Compile-time verified queries ensure type safety.
- **Frontend:** Next.js components for media playback (Web Audio API, HTML5 video). Timer UI with Framer Motion animations. React Query for challenge data fetching.

**Context:** Deepfake technology is increasingly sophisticated and prevalent. Users need practical experience identifying fabricated content to protect themselves from misinformation and fraud.

---

## US-5: Viral Disinformation Social Media Simulation

As a user learning about disinformation, I need a simulated social media environment with fake posts and misleading information, so I can practice identifying and avoiding engagement with disinformation to prevent algorithm amplification.

**Acceptance Criteria:**
- Realistic social media interface with fabricated posts containing disinformation
- Dynamic comment threads with varying opinions and fact-checking attempts
- User must identify disinformation and choose appropriate actions (scroll past, report, etc.)
- AI tracks user engagement patterns and provides feedback on algorithm impact
- Multiple disinformation scenarios (health, politics, conspiracy theories, etc.)
- Timer-based challenges to simulate real scrolling behavior
- Educational content about how social media algorithms amplify content
- Scoring based on speed of disinformation detection and appropriate response

**Tech Stack:**
- **AI Orchestration:** ZeroClaw runtime generates dynamic social media posts and comment threads. Multiple `Provider` configurations allow switching between Ollama (local) and Gemini (cloud) models for content generation. ZeroClaw's `Memory` trait tracks the user's engagement choices across the simulation for algorithm impact scoring.
- **Communication:** WebSocket channel streams newly generated posts and comments in real time. The frontend sends user interaction events (`scroll_past`, `report`, `like`, `share`) back through the WebSocket; ZeroClaw processes these to update the simulated algorithm state.
- **Backend API:** Rust Axum endpoints handle scenario management and persistent scoring:
  - `GET /api/v1/challenges?category=disinformation` — fetch scenario metadata
  - `POST /api/v1/simulations/disinformation` — create simulation session
  - `GET /api/v1/simulations/:id/results` — retrieve final analysis
- **Database:** SQLx manages simulation sessions, user interaction logs, and scoring data in Supabase PostgreSQL.
- **Frontend:** Custom social media feed UI built with TailwindCSS and Framer Motion scroll animations. React components render posts dynamically from WebSocket messages.

**Context:** Social media algorithms amplify engaging content, including disinformation. Users need to understand how their engagement choices affect information spread and learn to identify and avoid disinformation quickly.

---

## US-6: Catfishing Detection Chat Simulation

As a user learning about catfishing, I need an interactive chat simulation where I communicate with a suspicious profile that exhibits red flags, so I can develop skills to identify potential catfishing attempts and protect myself online.

**Acceptance Criteria:**
- Realistic chat interface with AI-generated suspicious profile and conversations
- Profile inconsistencies (young photo vs. outdated language/references)
- Progressive red flag revelation through natural conversation flow
- User can ask probing questions and analyze responses for inconsistencies
- AI provides real-time subtle hints and post-chat detailed analysis
- Multiple catfishing scenarios (romance, friendship, business, etc.)
- Educational prompts about safe online communication practices
- Decision points where users choose how to respond to suspicious behavior

**Tech Stack:**
- **AI Orchestration:** ZeroClaw runtime manages character persona consistency via its `Memory` trait, which persists the catfish character's backstory, personality traits, and planted inconsistencies across conversation turns. Custom `Tool` implementations allow the agent to:
  - Query the user's probing effectiveness score from the Rust backend
  - Dynamically reveal red flags based on conversation depth
- **Communication:** Bidirectional WebSocket channel for real-time chat. ZeroClaw streams character responses as `TextDelta` events. The frontend sends user messages as WebSocket events. Post-chat analysis is streamed as a separate `analysis_complete` event with a detailed breakdown.
- **Backend API:** Rust Axum endpoints manage chat sessions and catfishing scenario configurations:
  - `POST /api/v1/simulations/catfishing` — initialize chat session with scenario parameters
  - `GET /api/v1/simulations/:id/analysis` — retrieve post-chat red flag analysis
- **Database:** SQLx stores chat session metadata, scenario templates, and user performance scores in Supabase PostgreSQL.
- **Frontend:** Next.js chat interface with TailwindCSS styling. Framer Motion for message bubble animations. `useWebSocket` custom hook manages connection lifecycle and reconnection.

**Context:** Catfishing is a prevalent online threat that can lead to emotional manipulation, financial fraud, and identity theft. Users need practical experience identifying inconsistencies and red flags in online communications.

---

## US-7: Admin Panel for Challenge & Question Management

Como administrador, quero poder criar, gerir e aprovar dilemas éticos e suas respostas, para que o conteúdo educativo esteja sempre atualizado e de alta qualidade.

**Acceptance Criteria:**
- Admin authentication with role-based access (admin vs. regular user)
- CRUD operations for challenge categories, challenges, and options
- Approval workflow for community-submitted questions (`pending_challenges` table)
- Multilingual content management (English and Portuguese)
- Bulk import/export of challenge data
- Preview mode for unpublished challenges

**Tech Stack:**
- **Backend API:** Rust Axum service with admin-guarded endpoints. JWT claims include an `admin` role verified by middleware. Endpoints:
  - `GET /api/v1/admin/questions` — list pending submissions
  - `POST /api/v1/admin/questions/:id/approve` — approve and migrate to live challenges
  - `CRUD /api/v1/admin/users` — manage admin user roles
- **Database:** SQLx manages the `admin_users`, `pending_challenges`, `challenges`, `challenges_i18n`, `challenge_options`, and `challenge_options_i18n` tables. Transactions ensure atomicity when approving a question (insert challenge + i18n + options + options_i18n + delete pending).
- **OpenAPI Docs:** All admin endpoints documented via Utoipa `#[utoipa::path]` macros and browsable at `/swagger-ui`.
- **Frontend:** Next.js admin pages under `app/[locale]/admin/` with React Hook Form for data entry and React Query for server state management.

**Context:** A robust admin panel ensures the educational content remains current, accurate, and community-driven while maintaining quality control through an approval workflow.

---

## US-8: Internationalization and Multilingual AI Responses

Como utilizador, quero que a plataforma e as respostas de IA estejam disponíveis em Português e Inglês, para que possa aprender na minha língua materna.

**Acceptance Criteria:**
- Full UI localization via `next-intl` (English and Portuguese)
- AI feedback responses match the user's selected locale
- Challenge content served in the correct language via i18n database tables
- Language switching without page reload
- Date, number, and currency formatting respects locale

**Tech Stack:**
- **Frontend:** `next-intl` v4 with translation JSON files in `/app/messages/en.json` and `/app/messages/pt.json`. Locale is derived from the `[locale]` route parameter.
- **Backend API:** Rust Axum endpoints accept a `locale` query parameter (or `Accept-Language` header). SQLx queries join against `challenges_i18n` and `challenge_options_i18n` tables to serve localized content.
- **AI Service:** ZeroClaw receives the `locale` field in WebSocket messages and injects locale-specific system prompt instructions (e.g., "Your entire response MUST be in Portuguese") into the LLM provider call.

**Context:** Multilingual support is essential for an educational platform targeting Portuguese and English-speaking audiences, ensuring accessibility and engagement across language barriers.
