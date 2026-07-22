import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

export async function POST(_request: NextRequest, { params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return proxyJson({ method: 'POST', path: `/api/v1/admin/questions/${id}/reject`, requireAdmin: true });
}
