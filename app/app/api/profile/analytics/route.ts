import { proxyJson, transformAnalytics } from '@lib/backendProxy';

export async function GET() {
  return proxyJson(
    { method: 'GET', path: '/api/profile/analytics' },
    (data) => transformAnalytics(data as Record<string, unknown>) as Record<string, unknown>,
  );
}
