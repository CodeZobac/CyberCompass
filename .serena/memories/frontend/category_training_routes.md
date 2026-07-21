# Category Training Routes

## Shared experience
- `app/app/components/ListChallenges.tsx` owns the shared threat-dossier landing experience for deepfakes, disinformation, cyberbullying, and catfishing. Route pages pass a `categorySlug` and user ID instead of duplicating banners or visual configuration.
- Category accents are stable: deepfakes blue, disinformation amber, cyberbullying red/coral, and catfishing emerald.
- Disinformation and cyberbullying simulations are the dominant hero action. Disinformation preserves its sign-in requirement; the secondary action scrolls to conventional case files.
- Deepfakes and catfishing use challenge training as the primary hero action.
- Each page includes a category mission brief, three learning skills, device progress, and numbered case-file cards.

## Data and routing
- The deprecated `getChallengesByCategorySlug` server helper returns empty data and must not be reintroduced on these pages.
- `ListChallenges` loads through the browser-facing Next.js handler at `/api/challenges?category=<slug>&locale=<locale>`. For guests it proxies the public Rust `/api/v1/challenges/catalog` endpoint, which exposes localized title, description, difficulty, and ordering without answer options. For authenticated users it proxies the protected full challenge endpoint.
- Guest case cards remain visible, show a localized sign-in label, and route to `/auth/signin` with a validated callback to the current localized category. Only authenticated card clicks open `RenderChallenge`.
- `/auth/signin` exposes Google OAuth as the sole authentication method. It contains no local credential form or placeholder social-provider controls, and its single authentication button passes the validated callback URL to NextAuth. The standalone page owns English/Portuguese copy because it sits outside `[locale]`; entry points pass `locale` plus a localized callback, and the page can infer Portuguese from a `/pt` callback. The signed-out navbar account action must route to this page rather than invoking `signIn` directly. Keep this standalone client route on native `<img>`/inline SVG primitives rather than imported image/icon render components; this avoids the `ClientPageRoot` invalid-element runtime failure observed with the composite imports.
- Locale-aware simulation and sign-in callback paths omit the English prefix and retain the locale prefix for other languages.

## Challenge interaction
- `app/app/components/RenderChallenge.tsx` is a matching case-file experience with A-D answer markers, category accents, progress context, result debrief, and existing AI feedback.
- Completing a selected one-case exercise returns to the category case list rather than routing to the application home page.
- User progress persistence and real-time broadcasts remain intact, but training is online-only: failed progress submissions stay unanswered and show a retryable error instead of queuing. Legacy anonymous progress migration remains available when a guest signs in.

## Localization
- Shared UI and category-specific learning copy live under `challengeHub` in both `app/messages/en.json` and `app/messages/pt.json`.
- `next-intl` message catalogs cannot contain arrays; repeated skills use `skill1`, `skill2`, and `skill3` keys.

## Verification
- `cd app && npx tsc --noEmit`
- `cd app && jq empty messages/en.json messages/pt.json`
- `cd app && git diff --check`
