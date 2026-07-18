import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function GET() {
  return proxyJson(
    { method: 'GET', path: '/api/progress' },
    (data) => snakeToCamelKeys(data),
  );
}
