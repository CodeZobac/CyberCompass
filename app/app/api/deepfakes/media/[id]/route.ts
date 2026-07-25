import { NextResponse } from 'next/server';
import { proxyToBackend } from '@lib/backendProxy';

export async function GET(_request: Request, { params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const response = await proxyToBackend({
    method: 'GET',
    path: `/api/v1/deepfake-media/${encodeURIComponent(id)}`,
  });
  const location = response.headers.get('location');
  if (!location) {
    return NextResponse.json({ error: 'Media is unavailable' }, { status: response.status || 502 });
  }
  return NextResponse.redirect(location, { status: 307 });
}
