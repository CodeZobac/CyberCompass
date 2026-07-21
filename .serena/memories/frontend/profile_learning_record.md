# Profile Learning Record

## Information architecture
- The authenticated `/[locale]/profile` page uses the shared `Header` and light field-guide `Footer` around a warm-paper page shell.
- `ProfileDashboard` presents analytics as a personal learning record rather than an admin dashboard: identity/welcome hero, one recommended next step, three headline metrics, category progress, recent activity, compact achievements, collapsible detailed trends, and secondary export/share actions.
- The visible headline metrics are completed challenges, average accuracy, and current streak. The former ethical-development score is intentionally not displayed because it can overstate what training analytics measure.
- Focus recommendations choose the category with the lowest recorded accuracy and link to its locale-aware training route.

## Visual and interaction rules
- Profile category colors/icons match category routes: deepfakes blue/Bot, disinformation amber/Newspaper, cyberbullying red/ShieldCheck, catfishing emerald/Fish.
- Use Lucide icons rather than emoji badges. Strong borders and offset shadows are reserved for major containers and actions.
- Recent activity is limited to three visible entries. Additional recent accuracy is progressively disclosed through a native `details` panel instead of multiple redundant pie/radar/bar charts.
- Achievements show at most three compact milestones in the main view.
- PDF export remains a direct secondary action. Share-link creation is in a privacy-focused modal, generates a 30-day link through `/api/profile/share`, and copies it to the clipboard.

## Localization and existing contracts
- New copy lives under `profileRecord` in English and Portuguese message catalogs. Dates use `en-GB` or `pt-PT` according to the active locale.
- Existing hooks remain the data boundary: `useProfileAnalytics`, `useAchievements`, and `useExport`. No backend contract changes were introduced.
- Category route links preserve non-English locale prefixes.

## Verification
- `cd app && npx tsc --noEmit`
- `cd app && npm run lint -- --file app/'[locale]'/profile/page.tsx --file app/'[locale]'/profile/components/ProfileDashboard.tsx`
- `jq empty app/messages/en.json app/messages/pt.json`
- `git diff --check`
