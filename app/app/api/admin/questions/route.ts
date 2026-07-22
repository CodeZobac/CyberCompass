import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

export async function GET(request: NextRequest) {
  const searchParams: Record<string, string> = {};
  const status = request.nextUrl.searchParams.get('status');
  if (status) searchParams.status = status;

  return proxyJson({ method: 'GET', path: '/api/v1/admin/questions', searchParams, requireAdmin: true });
}
