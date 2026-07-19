import { NextRequest, NextResponse } from 'next/server';
import { camelToSnakeKeys, proxyToBackend } from '@lib/backendProxy';

export async function PUT(request: NextRequest, { params }: { params: Promise<{ id: string }> }) {
  const [{ id }, body] = await Promise.all([params, request.json()]);
  const response = await proxyToBackend({ method: 'PUT', path: `/api/v1/simulations/${id}/state`, body: camelToSnakeKeys(body) });
  if (response.status === 204) return new NextResponse(null, { status: 204 });
  return NextResponse.json(await response.json(), { status: response.status });
}
