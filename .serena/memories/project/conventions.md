# Coding Conventions

Coding conventions and guidelines for Cyber Compass.

## TypeScript and Types
- **Strict Typing**: TypeScript is configured in strict mode. Explicit types are required for function arguments and return types. Avoid using `any`.
- **Path Aliases**:
  - Use `@/*` for code inside the `app/app/` subdirectory (e.g. components, providers).
  - Use `@lib/*` for files inside `app/lib/`.
  - Use `@utils/*` for files inside `app/utils/`.

## Next.js Project Structure
- **App Router**: Uses Next.js App Router. Pages are organized under `app/app/[locale]/` for localized routes.
- **Route Handlers**: API routes are under `app/app/api/` (e.g. `/api/challenges`, `/api/ai-feedback`). Use HTTP method exports (e.g. `export async function GET(...)`, `POST`).
- **State Hydration**: Force dynamic rendering where appropriate (e.g. `export const dynamic = 'force-dynamic'`) to prevent build-time static generation failures when database keys or environment variables are not loaded.

## Database & API Integration
- **Supabase Integration**: Import the supabase client from `@lib/supabase` (uses service role key).
- **Offline Sync & Storage**: Write operations should consider the local Sync layer (`/app/lib/services/offline-sync.ts`) to ensure offline compatibility for challenge progress and anonymous status.
- **Error Handling**: Wrap external API and database calls in `try/catch` blocks. Return informative JSON errors (`NextResponse.json({ error: ... }, { status: ... })`) from API routes.

## Internationalization (i18n)
- **Translations Directory**: Translation catalogs reside under `/app/messages/`. Ensure any new user-facing strings are added to both `en.json` and `pt.json`.
- **Locales**: Retrieve the current language context via Next.js route params `[locale]`. Always pass it to database queries requiring localized translations and to AI generation services.
