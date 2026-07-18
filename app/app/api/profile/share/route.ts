import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  const body = await request.json();
  return proxyJson(
    { method: 'POST', path: '/api/profile/share', body },
    (data) => snakeToCamelKeys(data),
  );
}

export async function GET() {
  return proxyJson({ method: 'GET', path: '/api/profile/share' });
}

export async function DELETE(request: NextRequest) {
  const body = await request.json();
  return proxyJson({ method: 'DELETE', path: '/api/profile/share', body });
}
