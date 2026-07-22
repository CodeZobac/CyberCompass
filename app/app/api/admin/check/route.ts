import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function GET() {
  return proxyJson(
    { method: 'GET', path: '/api/v1/admin/check' },
    (data) => snakeToCamelKeys(data),
  );
}
