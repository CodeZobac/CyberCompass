import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

export async function PUT(
  request: NextRequest,
  { params }: { params: Promise<{ id: string }> },
) {
  const { id } = await params;
  const body = await request.json();
  return proxyJson({ method: 'PUT', path: `/api/v1/admin/users/${id}`, body, requireAdmin: true });
}

export async function DELETE(
  _request: NextRequest,
  { params }: { params: Promise<{ id: string }> },
) {
  const { id } = await params;
  return proxyJson({ method: 'DELETE', path: `/api/v1/admin/users/${id}`, requireAdmin: true });
}
