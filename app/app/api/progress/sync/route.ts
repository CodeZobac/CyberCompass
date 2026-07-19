import { NextRequest } from 'next/server';
import { camelToSnakeKeys, proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  return proxyJson(
    { method: 'POST', path: '/api/v1/progress/sync', body: camelToSnakeKeys(await request.json()) },
    snakeToCamelKeys,
  );
}
