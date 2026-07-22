import { proxyJson } from '@lib/backendProxy';

export async function GET() {
  return proxyJson({ method: 'GET', path: '/api/v1/admin/overview', requireAdmin: true });
}
