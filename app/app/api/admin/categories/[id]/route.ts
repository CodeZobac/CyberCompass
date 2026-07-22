import { NextRequest } from 'next/server';
import { proxyJson } from '@lib/backendProxy';

type Context = { params: Promise<{ id: string }> };

export async function GET(_request: NextRequest, { params }: Context) {
  const { id } = await params;
  return proxyJson({ method: 'GET', path: `/api/v1/admin/categories/${id}`, requireAdmin: true });
}

export async function PUT(request: NextRequest, { params }: Context) {
  const { id } = await params;
  return proxyJson({ method: 'PUT', path: `/api/v1/admin/categories/${id}`, body: await request.json(), requireAdmin: true });
}

export async function DELETE(_request: NextRequest, { params }: Context) {
  const { id } = await params;
  return proxyJson({ method: 'DELETE', path: `/api/v1/admin/categories/${id}`, requireAdmin: true });
}
