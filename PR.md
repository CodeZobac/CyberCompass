# Pull Request: Admin Content Management and Community Questions

## Branch

`US-7/Admin-Panel-for-Challenge-&-Question-Management`

## Summary

This branch completes the administrator workflow for managing CyberCompass challenge content and refreshes the community question submission experience. Administrators can manage categories, bilingual challenges and answer options, preview drafts, publish content, review community submissions, and manage administrator roles through the relocated Rust database service.

The browser continues to use Next.js route handlers under `/api/admin/*`; those handlers now proxy the versioned Rust API under `/api/v1/admin/*`.

## Architecture and Public Interfaces

- JWT claims now include a `user` or `admin` role. Administrative proxies resolve current database membership before issuing a short-lived admin token.
- Rust admin middleware validates the signed role, issuer, audience, and expiration. Handlers also recheck `admin_users`, so role revocation takes effect immediately.
- New versioned admin resources cover overview metrics, categories, challenges, pending questions, approval/rejection, and administrator users.
- All public admin handlers and schemas are registered with Utoipa and remain browsable at `/swagger-ui`.
- The final root administrator cannot be demoted or removed.

## Challenge and Approval Workflow

- Administrators can create, read, update, publish/unpublish, preview, and permanently delete challenges with nested answer options.
- English and Portuguese challenge and option content is required; difficulty is constrained to 1–5 and exactly one option must be correct.
- Public challenge endpoints exclude drafts, while the admin API returns both draft and published content.
- Approval locks the pending submission and transactionally creates the challenge, EN/PT translations, options, and option translations before deleting the pending row.
- Rejected submissions remain available as review history with reviewer and timestamp.
- Category labels remain localized through the application message catalogs rather than a database translation table.
- Bulk import/export remains intentionally deferred.

## Frontend Experience

- The localized admin area now has a shared access guard, real overview metrics, neo-brutalist navigation, React Query server state, and React Hook Form data entry.
- `/admin/challenges` includes category management, bilingual challenge editing, publication controls, and an integrated EN/PT preview.
- `/admin/questions` supports translation, category/difficulty assignment, approval, and rejection.
- `/admin/users` supports root and administrator-management permissions.
- `/submit-question` now uses the shared warm-paper neo-brutalist design, localized editorial guidance, accessible submission feedback, and an explicit locale passed to server-side translations.

## Database Migration

- `011_admin_content_management.sql` adds draft/publication state and indexes, migrates existing challenges as published, normalizes legacy review states, and adjusts foreign-key deletion behavior for category, option, and administrator management.
- Migration 011 has been applied successfully to the configured live database.
- Challenge and category deletion is intentionally permanent and may cascade to associated progress.

## Configuration

The Next.js application and database service must share their JWT signing configuration:

```env
NEXTAUTH_SECRET=replace-with-a-secure-secret
JWT_SECRET=replace-with-the-same-secure-secret
JWT_ISSUER=cybercompass-web
JWT_AUDIENCE=cybercompass-api
```

Secrets remain in ignored environment files and are never committed.

## Verification

| Check | Result |
|---|---:|
| `cd app && npx tsc --noEmit` | Passed |
| `jq empty app/messages/en.json app/messages/pt.json` | Passed |
| `cd backend/database-service && cargo test` | 10 passed |
| `cd backend/database-service && cargo check` | Passed with existing dead-code warnings |
| `git diff --check` | Passed |

The live migration was run by the project owner. Automated database-backed transaction tests were not run locally because no local PostgreSQL server was available.

## Logical Commits

- `feat(content): deliver admin management and community submissions`

## Reviewer Notes

- Confirm regular users receive `403` from protected admin resources and administrators can access draft content.
- Exercise challenge create/edit/publish/delete in both locales and confirm drafts remain absent from the public catalog.
- Approve and reject representative pending submissions and verify approval removes only the successfully migrated pending row.
- Verify `/pt/submit-question` renders Portuguese editorial and form copy while `/submit-question` remains English.
