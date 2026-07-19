import { NextResponse } from 'next/server';
import { proxyToBackend, snakeToCamelKeys } from '@lib/backendProxy';

export async function GET() {
  const response = await proxyToBackend({ method: 'GET', path: '/api/v1/simulations/active' });
  if (response.status === 204) return new NextResponse(null, { status: 204 });
  return NextResponse.json(snakeToCamelKeys(await response.json()), { status: response.status });
}
