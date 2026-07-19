import { proxyJson, snakeToCamelKeys } from '@lib/backendProxy';

export async function GET(_request: Request, { params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return proxyJson(
    { method: 'GET', path: `/api/v1/simulations/${id}/results` },
    (data) => snakeToCamelKeys(data),
  );
}
