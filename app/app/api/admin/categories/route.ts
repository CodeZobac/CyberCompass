import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

export async function GET() {
  return proxyJson({ method: 'GET', path: '/api/v1/admin/categories', requireAdmin: true });
}

export async function POST(request: NextRequest) {
  return proxyJson({ method: 'POST', path: '/api/v1/admin/categories', body: await request.json(), requireAdmin: true });
}
