import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest, { params }: { params: Promise<{ id: string }> }) {
  const [{ id }, body] = await Promise.all([params, request.json()]);
  return proxyJson(
    { method: 'POST', path: `/api/v1/simulations/${id}/interactions`, body },
    (data) => snakeToCamelKeys(data),
  );
}
