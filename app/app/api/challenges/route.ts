import { NextRequest } from 'next/server';
import { proxyJson, camelToSnakeKeys, snakeToCamelKeys, getBackendToken } from '@lib/backendProxy';

/* eslint-disable @typescript-eslint/no-explicit-any */

function transformChallenges(data: any): any {
  const challenges = (data.challenges || []).map((c: any) => {
    const locale = c.locale || 'en';
    return {
      id: c.id,
      category_id: c.category_id,
      title: c.localized_title || c.title,
      description: c.localized_description || c.description,
      difficulty: c.difficulty,
      order_index: c.order_index,
      created_at: c.created_at,
      updated_at: c.updated_at,
      i18n: {
        [locale]: {
          title: c.localized_title || c.title,
          description: c.localized_description || c.description,
        },
      },
      options: (c.options || []).map((opt: any) => ({
        id: opt.id,
        challenge_id: opt.challenge_id,
        content: opt.localized_content || opt.content,
        is_correct: opt.is_correct,
        created_at: opt.created_at,
        updated_at: opt.updated_at,
        i18n: {
          [opt.locale || locale]: {
            content: opt.localized_content || opt.content,
          },
        },
      })),
    };
  });
  return { challenges };
}

export async function GET(request: NextRequest) {
  const searchParams: Record<string, string> = {};
  const category = request.nextUrl.searchParams.get('category');
  const locale = request.nextUrl.searchParams.get('locale');
  if (category) searchParams.category = category;
  if (locale) searchParams.locale = locale;

  const isAuthenticated = Boolean(await getBackendToken());
  return proxyJson(
    {
      method: 'GET',
      path: isAuthenticated ? '/api/v1/challenges' : '/api/v1/challenges/catalog',
      searchParams,
      requireAuth: isAuthenticated,
    },
    transformChallenges,
  );
}

export async function POST(request: NextRequest) {
  const body = await request.json();
  return proxyJson(
    { method: 'POST', path: '/api/challenges', body: camelToSnakeKeys(body) },
    (data) => snakeToCamelKeys(data),
  );
}
