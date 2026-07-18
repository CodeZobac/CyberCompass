import { NextRequest, NextResponse } from 'next/server';
import { proxyToBackend, camelToSnakeKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  const body = await request.json();
  const response = await proxyToBackend({
    method: 'POST',
    path: '/api/progress/beacon',
    body: camelToSnakeKeys(body),
  });
  const data = await response.json();
  return NextResponse.json(data, { status: response.status });
}
