import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

export async function GET() {
  return proxyJson({ method: 'GET', path: '/api/profile/achievements' });
}

export async function POST(request: NextRequest) {
  const body = await request.json();
  return proxyJson({ method: 'POST', path: '/api/profile/achievements', body });
}
