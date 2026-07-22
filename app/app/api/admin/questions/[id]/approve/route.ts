import { NextRequest } from 'next/server';
import { proxyJson, camelToSnakeKeys } from '@lib/backendProxy';

export async function POST(
  request: NextRequest,
  { params }: { params: Promise<{ id: string }> },
) {
  const { id } = await params;
  const body = await request.json();
  return proxyJson({
    method: 'POST',
    path: `/api/v1/admin/questions/${id}/approve`,
    body: camelToSnakeKeys(body),
    requireAdmin: true,
  });
}
