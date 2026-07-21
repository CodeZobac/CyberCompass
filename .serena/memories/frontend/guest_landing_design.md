# Guest Landing Page Design

## Purpose and routing
- `app/app/[locale]/page.tsx` renders `Body` only for signed-out visitors; authenticated users continue to receive `Dashboard`.
- The guest landing page lives in `app/app/components/Body.tsx` and preserves locale-aware category links (`en` unprefixed, other locales prefixed).
- The primary guest journey is an in-page jump to the mission directory, then a direct link into one of the four category field guides. A secondary hero action links to `/auth/signin`.

## Visual and content contract
- The page uses the shared warm-paper neo-brutalist identity: 4px black dividers, offset shadows, square panels, uppercase headings, mono eyebrows, and high-contrast blue/yellow/red/green accents.
- The hero includes a CSS/Lucide compass illustration; it does not introduce a new bitmap asset or mismatched icon family.
- Content is structured as hero/mission brief, three learning principles, four case-file cards, a three-step learning method, and a final mission CTA.
- Do not restore fabricated animated usage statistics, soft gradient/rounded-card styling, placeholder file icons, or the challenge-selection modal. Landing actions should route directly to meaningful content.
- Guest landing copy is under `landing.*` in both `app/messages/en.json` and `app/messages/pt.json`.
- CyberCompass is explicitly presented as an online training platform. The landing principle strip says online access keeps progress current, and `landing.connection.*` supplies the localized connection-required screen.

## Verification
- `cd app && npx tsc --noEmit`
- `jq empty app/messages/en.json app/messages/pt.json`
- `git diff --check`
