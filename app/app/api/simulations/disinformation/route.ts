import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  const body = await request.json();
  return proxyJson(
    { method: 'POST', path: '/api/v1/simulations/disinformation', body },
    (data) => snakeToCamelKeys(data),
  );
}
