# Shared Navigation and Footer Design

## Header strategy
- The shared header is a sticky warm-paper neo-brutalist bar with a 4px black divider, compact animated mark, black CyberCompass wordmark, and visible desktop primary navigation.
- Desktop primary links are Challenges, Disinformation, Cyberbullying, and Submit Question. All shared links use the current `next-intl` locale prefix (`en` remains unprefixed).
- The avatar dropdown is an account identity card, not the main site navigation. It uses a 4px black border, square corners, offset shadow, yellow identity header, and Lucide icons inside colored square tiles.
- Signed-in account actions are Profile, My Quests, Submit Question, conditional Admin Panel, Contact Support, and a visually isolated red Sign Out action. Signed-out users receive the same card treatment with a single sign-in action.
- Use Lucide icons for shared navigation/account visuals; do not reintroduce mismatched IntentUI icons or reuse a generic settings icon for unrelated actions.
- The language switcher uses the same square border/shadow and paper/yellow surfaces.

## Footer strategy
- The footer is a light field-guide composition on warm paper: brand card, yellow challenge directory, blue educational field note, and a compact utility strip.
- The CyberCompass wordmark is the only footer brand image. The ETIC/Erasmus `logo-footer.jpg` is intentionally not rendered.
- Do not show placeholder social-media buttons or dead `#` links. Use real locale-aware challenge/submit routes and the configured contact email.
- Preserve English and Portuguese strings under `header.*` and `footer.fieldGuide.*`.

## Verification
- `cd app && npx tsc --noEmit`
- `jq empty app/messages/en.json app/messages/pt.json`
- `git diff --check`
