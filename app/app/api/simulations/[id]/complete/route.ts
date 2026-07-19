import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function PUT(request: NextRequest, { params }: { params: Promise<{ id: string }> }) {
  const [{ id }, body] = await Promise.all([params, request.json()]);
  return proxyJson(
    { method: 'PUT', path: `/api/v1/simulations/${id}/complete`, body },
    (data) => snakeToCamelKeys(data),
  );
}
