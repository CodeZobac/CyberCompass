import { NextRequest } from 'next/server';
import { proxyJson, transformAnalytics } from '@lib/backendProxy';

export async function GET(
  _request: NextRequest,
  { params }: { params: Promise<{ token: string }> },
) {
  const { token } = await params;
  return proxyJson(
    { method: 'GET', path: `/api/profile/shared/${token}` },
    (data: unknown) => {
      const d = data as Record<string, unknown>;
      return {
        ...d,
        analytics: transformAnalytics(d.analytics as Record<string, unknown>),
      };
    },
  );
}
