import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function POST(_request: Request, { params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return proxyJson(
    { method: 'POST', path: `/api/v1/admin/deepfake-packs/${encodeURIComponent(id)}/publish`, requireAdmin: true },
    snakeToCamelKeys,
  );
}
