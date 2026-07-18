# Task Completion Checklist

Follow this checklist before proposing any code changes or completing a task.

## Verification Checklist

1. **Static Analysis & Linting**:
   - Run the linter inside the app directory to ensure no style violations exist:
     ```bash
     cd app && npm run lint
     ```
2. **Type Checking**:
   - Run the TypeScript compiler without emitting output files to ensure type correctness:
     ```bash
     cd app && npx tsc --noEmit
     ```
3. **Production Compilation**:
   - Validate that the project builds without errors:
     ```bash
     cd app && npm run build
     ```
4. **Localization Compatibility**:
   - If UI changes were made, verify that text is loaded via `next-intl` translation keys and that changes exist in both `/app/messages/en.json` and `/app/messages/pt.json`.
5. **Offline Support**:
   - If database writes were changed or new entity types were introduced, ensure that offline queues (`idb` keys or local state) are updated and synchronized correctly in `/app/lib/services/offline-sync.ts`.
