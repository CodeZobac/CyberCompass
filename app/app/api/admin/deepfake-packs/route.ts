import { NextRequest } from 'next/server';
import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function GET() {
  return proxyJson(
    { method: 'GET', path: '/api/v1/admin/deepfake-packs', requireAdmin: true },
    snakeToCamelKeys,
  );
}

export async function POST(request: NextRequest) {
  return proxyJson(
    { method: 'POST', path: '/api/v1/admin/deepfake-packs', body: await request.json(), requireAdmin: true },
    snakeToCamelKeys,
  );
}
