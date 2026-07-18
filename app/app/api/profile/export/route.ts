import { NextRequest, NextResponse } from 'next/server';
import {
  proxyToBackend,
  getBackendToken,
  unauthorized,
  transformAnalytics,
} from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  const token = await getBackendToken();
  if (!token) return unauthorized();

  const body = await request.json() as Record<string, unknown>;
  const format = (body.format as string) || 'json';

  const response = await proxyToBackend({
    method: 'POST',
    path: '/api/profile/export',
    body,
  });

  if (format === 'json') {
    const headers = new Headers();
    const cd = response.headers.get('content-disposition');
    if (cd) headers.set('content-disposition', cd);
    headers.set('content-type', 'application/json');
    const text = await response.text();
    return new NextResponse(text, { status: response.status, headers });
  }

  const data = (await response.json()) as Record<string, unknown>;
  const inner = (data.data as Record<string, unknown>) ?? {};
  const transformed = {
    ...data,
    data: {
      ...inner,
      analytics: transformAnalytics(inner.analytics as Record<string, unknown>),
    },
  };
  return NextResponse.json(transformed, { status: response.status });
}
