# US-7 Admin Content Management

## Architecture
- Browser-facing administration remains under Next.js `/api/admin/*`; every route proxies to the Rust database service under `/api/v1/admin/*`.
- The localized admin UI is under `app/app/[locale]/admin/` and uses a shared client-side session/admin guard, TanStack React Query, React Hook Form, next-intl, and the neo-brutalist design system.
- `backend/database-service/src/handlers/admin_content.rs` owns category/challenge CRUD, overview metrics, pending-question review, validation, and approval transactions.
- Swagger UI remains at `/swagger-ui`; all v1 admin handlers are registered with Utoipa.

## Authorization
- Backend JWT claims include optional `role`; ordinary tokens resolve to `user`.
- Next.js administrative proxies first call `GET /api/v1/admin/check` with a short-lived user token, then issue a short-lived signed token with `role=admin` only when the database confirms membership.
- Rust `admin_role_middleware` requires that claim. Every handler also rechecks `admin_users`, so revoked roles take effect immediately.
- Root/can-manage permissions still govern administrator CRUD. The final root administrator cannot be demoted or deleted.
- `NEXTAUTH_SECRET` or `JWT_SECRET` is mandatory in the web service and must match database-service `JWT_SECRET`; issuer/audience must also match.

## Data and API contracts
- Migration 011 adds `challenges.is_published` and `published_at`; existing challenges are published during migration. Public challenge queries only return published rows.
- Migration 011 makes category deletion clear pending assignments, makes replaced option references become NULL, and allows administrator deletion without destroying rejected-question audit records.
- Categories remain canonical/monolingual in PostgreSQL. Learner-facing category localization stays in `app/messages/en.json` and `pt.json`.
- Challenge admin payloads contain `category_id`, difficulty 1-5, nonnegative `order_index`, `is_published`, required `en`/`pt` title content, and at least two bilingual options with exactly one correct answer.
- Manual challenges default to drafts in the UI. Admin reads include drafts; public catalogs exclude them. Preview is local to the admin editor and never records progress.
- Approval locks a pending row and atomically inserts the published challenge, EN/PT challenge translations, options, EN/PT option translations, then deletes the pending row. Failure rolls back and preserves the submission.
- Rejection retains the pending row with reviewer and timestamp. Legacy approved pending rows are removed by migration 011.
- Hard deletes are intentional: deleting categories/challenges follows PostgreSQL cascades and can remove associated progress.
- Bulk import/export was explicitly deferred.

## Verification
- `cd app && npx tsc --noEmit`
- `jq empty app/messages/en.json app/messages/pt.json`
- `cd backend/database-service && cargo test && cargo check`
- `git diff --check`
- Unit tests cover bilingual challenge validation, correct-option invariants, and difficulty bounds.
- Database-backed transaction execution requires PostgreSQL; no local server was available during this implementation.