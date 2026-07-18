import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function GET() {
  return proxyJson(
    { method: 'GET', path: '/api/admin/check' },
    (data) => snakeToCamelKeys(data),
  );
}
