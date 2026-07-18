import { NextRequest } from 'next/server';
import { proxyJson, camelToSnakeKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  const body = await request.json();
  const { sessionId, anonymousProgress } = body as Record<string, unknown>;

  const transformedBody = {
    session_id: sessionId,
    anonymous_progress: (anonymousProgress as unknown[] || []).map((item) =>
      camelToSnakeKeys(item),
    ),
  };

  return proxyJson(
    { method: 'POST', path: '/api/progress/migrate', body: transformedBody },
    (data: unknown) => {
      // Convert details[].challenge_id → challengeId etc.
      const d = data as Record<string, unknown>;
      const details = (d.details as Record<string, unknown>[] || []).map((detail) => ({
        challengeId: detail.challenge_id,
        status: detail.status,
        reason: detail.reason,
      }));
      return {
        migrated: d.migrated,
        conflicts: d.conflicts,
        failed: d.failed,
        details,
      };
    },
  );
}
