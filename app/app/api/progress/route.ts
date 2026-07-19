import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys, camelToSnakeKeys } from '@lib/backendProxy';

export async function GET() {
  return proxyJson(
    { method: 'GET', path: '/api/v1/progress' },
    (data) => snakeToCamelKeys(data),
  );
}

export async function POST(request: NextRequest) {
  return proxyJson(
    { method: 'POST', path: '/api/v1/progress', body: camelToSnakeKeys(await request.json()) },
    snakeToCamelKeys,
  );
}
