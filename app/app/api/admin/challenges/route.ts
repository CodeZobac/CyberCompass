import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

export async function GET(request: NextRequest) {
  const searchParams: Record<string, string> = {};
  for (const key of ['category_id', 'status']) {
    const value = request.nextUrl.searchParams.get(key);
    if (value) searchParams[key] = value;
  }
  return proxyJson({ method: 'GET', path: '/api/v1/admin/challenges', searchParams, requireAdmin: true });
}

export async function POST(request: NextRequest) {
  return proxyJson({ method: 'POST', path: '/api/v1/admin/challenges', body: await request.json(), requireAdmin: true });
}
