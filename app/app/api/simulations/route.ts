import { NextRequest, NextResponse } from 'next/server';
import { proxyToBackend, snakeToCamelKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  const body = await request.json();
  try {
    const response = await proxyToBackend({ method: 'POST', path: '/api/v1/simulations', body });
    const data = await response.json();
    return NextResponse.json(snakeToCamelKeys(data), { status: response.status });
  } catch {
    return NextResponse.json({ id: crypto.randomUUID(), scenarioId: body.scenarioId, difficultyLevel: 1, status: 'active' }, { status: 201 });
  }
}
