import { createHmac } from 'crypto';
import { NextResponse } from 'next/server';
import { cookies } from 'next/headers';
import { getToken } from 'next-auth/jwt';

const BACKEND_URL = process.env.BACKEND_URL || 'http://localhost:8080';
const JWT_SECRET =
  process.env.NEXTAUTH_SECRET || process.env.JWT_SECRET || 'change-me-in-production';

function signJwt(payload: Record<string, unknown>): string {
  const header = { alg: 'HS256', typ: 'JWT' };
  const now = Math.floor(Date.now() / 1000);
  const fullPayload = { ...payload, iat: now, exp: now + 3600 };

  const encodedHeader = Buffer.from(JSON.stringify(header)).toString('base64url');
  const encodedPayload = Buffer.from(JSON.stringify(fullPayload)).toString('base64url');
  const data = `${encodedHeader}.${encodedPayload}`;
  const signature = createHmac('sha256', JWT_SECRET).update(data).digest('base64url');
  return `${data}.${signature}`;
}

function snakeToCamelStr(s: string): string {
  return s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
}

function camelToSnakeStr(s: string): string {
  return s.replace(/[A-Z]/g, (c) => '_' + c.toLowerCase());
}

export function snakeToCamelKeys(obj: unknown): unknown {
  if (Array.isArray(obj)) return obj.map(snakeToCamelKeys);
  if (obj !== null && typeof obj === 'object') {
    return Object.fromEntries(
      Object.entries(obj as Record<string, unknown>).map(([k, v]) => [
        snakeToCamelStr(k),
        snakeToCamelKeys(v),
      ]),
    );
  }
  return obj;
}

export function camelToSnakeKeys(obj: unknown): unknown {
  if (Array.isArray(obj)) return obj.map(camelToSnakeKeys);
  if (obj !== null && typeof obj === 'object') {
    return Object.fromEntries(
      Object.entries(obj as Record<string, unknown>).map(([k, v]) => [
        camelToSnakeStr(k),
        camelToSnakeKeys(v),
      ]),
    );
  }
  return obj;
}

/* eslint-disable @typescript-eslint/no-explicit-any */
export function transformAnalytics(data: Record<string, any>): Record<string, unknown> {
  const sd = data.streak_data ?? {};
  const pc = data.peer_comparison ?? {};
  return {
    totalChallenges: data.total_challenges,
    completedChallenges: data.completed_challenges,
    completionRate: data.completion_rate,
    averageScore: data.average_score,
    ethicalDevelopmentScore: data.ethical_development_score,
    categoryBreakdown: (data.category_breakdown ?? []).map((c: Record<string, any>) => ({
      category: c.category,
      categoryId: c.category_id,
      completed: c.completed,
      total: c.total,
      accuracy: c.accuracy,
      averageDifficulty: c.average_difficulty,
    })),
    recentActivity: (data.recent_activity ?? []).map((r: Record<string, any>) => ({
      date: r.date,
      challengesCompleted: r.challenges_completed,
      score: r.score,
    })),
    achievements: data.achievements ?? [],
    weakAreas: (data.weak_areas ?? []).map((w: Record<string, any>) => ({
      category: w.category,
      accuracy: w.accuracy,
      recommendedChallenges: w.recommended_challenges ?? [],
    })),
    streakData: {
      currentStreak: sd.current_streak ?? 0,
      longestStreak: sd.longest_streak ?? 0,
      lastActiveDate: sd.last_active_date ?? '',
    },
    peerComparison: {
      rank: pc.rank ?? 0,
      percentile: pc.percentile ?? 0,
      averagePeerScore: pc.average_peer_score ?? 0,
    },
  };
}
/* eslint-enable @typescript-eslint/no-explicit-any */

export async function getBackendToken(): Promise<string | null> {
  const cookieStore = await cookies();

  // next-auth v4 session cookie name (non-production = no __Secure- prefix)
  const cookieName =
    process.env.NODE_ENV === 'production'
      ? '__Secure-next-auth.session-token'
      : 'next-auth.session-token';

  const sessionCookie = cookieStore.get(cookieName)?.value;
  if (!sessionCookie) return null;

  const token = await getToken({
    req: {
      cookies: { [cookieName]: sessionCookie },
      headers: {},
    } as Parameters<typeof getToken>[0]['req'],
    secret: process.env.NEXTAUTH_SECRET!,
    cookieName,
  });

  if (!token?.sub) return null;
  return signJwt({
    sub: token.sub,
    email: (token.email as string) ?? undefined,
    name: (token.name as string) ?? undefined,
  });
}

export async function getSessionUserId(): Promise<string | null> {
  const cookieStore = await cookies();
  const cookieName =
    process.env.NODE_ENV === 'production'
      ? '__Secure-next-auth.session-token'
      : 'next-auth.session-token';
  const sessionCookie = cookieStore.get(cookieName)?.value;
  if (!sessionCookie) return null;
  const token = await getToken({
    req: {
      cookies: { [cookieName]: sessionCookie },
      headers: {},
    } as Parameters<typeof getToken>[0]['req'],
    secret: process.env.NEXTAUTH_SECRET!,
    cookieName,
  });
  return token?.sub ?? null;
}

export function unauthorized(): NextResponse {
  return NextResponse.json({ error: 'Authentication required' }, { status: 401 });
}

interface ProxyOptions {
  method: string;
  path: string;
  body?: unknown;
  searchParams?: Record<string, string>;
  headers?: Record<string, string>;
}

export async function proxyToBackend({
  method,
  path,
  body,
  searchParams,
  headers,
}: ProxyOptions): Promise<Response> {
  const url = new URL(`${BACKEND_URL}${path}`);
  if (searchParams) {
    for (const [k, v] of Object.entries(searchParams)) {
      url.searchParams.set(k, v);
    }
  }

  const requestHeaders: Record<string, string> = {
    'Content-Type': 'application/json',
    ...headers,
  };

  const token = await getBackendToken();
  if (token) {
    requestHeaders['Authorization'] = `Bearer ${token}`;
  }

  return fetch(url.toString(), {
    method,
    headers: requestHeaders,
    body: body !== undefined ? JSON.stringify(body) : undefined,
  });
}

export async function proxyJson(
  opts: ProxyOptions,
  transform?: (data: unknown) => unknown,
): Promise<NextResponse> {
  const token = await getBackendToken();
  if (!token) return unauthorized();

  const response = await proxyToBackend(opts);
  const data = await response.json();
  const transformed = transform ? transform(data) : data;
  return NextResponse.json(transformed, { status: response.status });
}
