import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

export async function GET() {
  return proxyJson({ method: 'GET', path: '/api/v1/admin/users', requireAdmin: true });
}

export async function POST(request: NextRequest) {
  const body = await request.json();
  return proxyJson({ method: 'POST', path: '/api/v1/admin/users', body, requireAdmin: true });
}
