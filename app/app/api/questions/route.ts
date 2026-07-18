import { NextRequest } from 'next/server';
import { proxyJson, camelToSnakeKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  const body = await request.json();
  return proxyJson({
    method: 'POST',
    path: '/api/challenges/submit',
    body: camelToSnakeKeys(body),
  });
}
