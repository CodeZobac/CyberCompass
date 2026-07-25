import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function GET(request: NextRequest) {
  const locale = request.nextUrl.searchParams.get('locale') || 'en';
  return proxyJson(
    {
      method: 'GET',
      path: '/api/v1/challenges',
      searchParams: { category: 'deepfakes', locale },
      requireAuth: true,
    },
    (data) => snakeToCamelKeys(data),
  );
}

export async function POST(request: NextRequest) {
  const body = await request.json();
  return proxyJson(
    {
      method: 'POST',
      path: '/api/v1/challenges',
      body,
      requireAuth: true,
    },
    (data) => snakeToCamelKeys(data),
  );
}
