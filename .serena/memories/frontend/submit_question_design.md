# Submit Question Experience

## Visual contract
- `app/app/[locale]/submit-question/page.tsx` uses the shared Header/Footer on a warm-paper background.
- The page has a yellow editorial hero, a human-review note, and three neo-brutalist process cards explaining submission, review, and publication.
- `SubmitQuestionForm` is a white field worksheet with 4px black borders, offset shadows, uppercase mono labels, high-contrast yellow/blue/green accents, and a sticky quality checklist on large screens.
- Use Lucide icons; avoid gradients, rounded cards, emoji, or soft gray form styling.

## Behavior and accessibility
- The browser contract remains `POST /api/questions` with `language`, `title`, `description`, `category`, four `options`, and zero-based `correctAnswer`.
- Categories remain catfishing, cyberbullying, deepfakes, and disinformation.
- Inputs enforce useful client-side length limits, all values are trimmed for validation, and exactly one correct answer must be selected.
- Correct-answer selection uses a visually strong radio-card treatment while retaining native radio semantics.
- Submission feedback uses an `aria-live` status region; service failures remain visible and are never queued offline.
- All copy, placeholders, category labels, workflow notes, and tips live under `submitQuestion` in both EN/PT message catalogs.
- The page passes its `[locale]` route parameter explicitly to server-side `getTranslations`, guaranteeing Portuguese copy at `/pt/submit-question` and English at `/submit-question`.

## Verification
- `cd app && npx tsc --noEmit`
- `jq empty app/messages/en.json app/messages/pt.json`
- `git diff --check`