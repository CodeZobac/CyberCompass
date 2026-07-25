import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function POST(request: NextRequest) {
  return proxyJson(
    { method: 'POST', path: '/api/v1/admin/deepfake-packs/uploads/finalize', body: await request.json(), requireAdmin: true },
    snakeToCamelKeys,
  );
}
