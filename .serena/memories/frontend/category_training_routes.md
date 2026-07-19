# Category Training Routes

## Shared experience
- `app/app/components/ListChallenges.tsx` owns the shared threat-dossier landing experience for deepfakes, disinformation, cyberbullying, and catfishing. Route pages pass a `categorySlug` and user ID instead of duplicating banners or visual configuration.
- Category accents are stable: deepfakes blue, disinformation amber, cyberbullying red/coral, and catfishing emerald.
- Disinformation and cyberbullying simulations are the dominant hero action. Disinformation preserves its sign-in requirement; the secondary action scrolls to conventional case files.
- Deepfakes and catfishing use challenge training as the primary hero action.
- Each page includes a category mission brief, three learning skills, device progress, and numbered case-file cards.

## Data and routing
- The deprecated `getChallengesByCategorySlug` server helper returns empty data and must not be reintroduced on these pages.
- `ListChallenges` loads through the browser-facing Next.js handler at `/api/challenges?category=<slug>&locale=<locale>`, which proxies the Rust database service.
- Locale-aware simulation links omit the English prefix and retain the locale prefix for other languages.

## Challenge interaction
- `app/app/components/RenderChallenge.tsx` is a matching case-file experience with A-D answer markers, category accents, progress context, result debrief, and existing AI feedback.
- Completing a selected one-case exercise returns to the category case list rather than routing to the application home page.
- User progress persistence, real-time broadcasts, offline support, and migration hooks remain intact.

## Localization
- Shared UI and category-specific learning copy live under `challengeHub` in both `app/messages/en.json` and `app/messages/pt.json`.
- `next-intl` message catalogs cannot contain arrays; repeated skills use `skill1`, `skill2`, and `skill3` keys.

## Verification
- `cd app && npx tsc --noEmit`
- `cd app && jq empty messages/en.json messages/pt.json`
- `cd app && git diff --check`
