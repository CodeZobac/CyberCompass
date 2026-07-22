import { createHmac } from 'crypto';
import { NextResponse } from 'next/server';
import { cookies } from 'next/headers';
import { getToken } from 'next-auth/jwt';

const BACKEND_URL = process.env.BACKEND_URL || 'http://localhost:8080';
const JWT_SECRET = process.env.NEXTAUTH_SECRET || process.env.JWT_SECRET;

function signJwt(payload: Record<string, unknown>): string {
  if (!JWT_SECRET) {
    throw new Error('NEXTAUTH_SECRET or JWT_SECRET must be configured');
  }
  const header = { alg: 'HS256', typ: 'JWT' };
  const now = Math.floor(Date.now() / 1000);
  const fullPayload = {
    ...payload,
    iss: process.env.JWT_ISSUER || 'cybercompass-web',
    aud: process.env.JWT_AUDIENCE || 'cybercompass-api',
    iat: now,
    exp: now + 300,
  };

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
    totalActivities: data.total_activities ?? data.completed_challenges ?? 0,
    completedSimulations: data.completed_simulations ?? 0,
    completionRate: data.completion_rate,
    averageScore: data.average_score,
    averageLearningScore: data.average_learning_score ?? data.average_score ?? 0,
    ethicalDevelopmentScore: data.ethical_development_score,
    categoryBreakdown: (data.category_breakdown ?? []).map((c: Record<string, any>) => ({
      category: c.category,
      categoryId: c.category_id,
      completed: c.completed,
      total: c.total,
      accuracy: c.accuracy,
      averageDifficulty: c.average_difficulty,
      simulationsCompleted: c.simulations_completed ?? 0,
      averageSimulationScore: c.average_simulation_score ?? undefined,
      latestSimulationScore: c.latest_simulation_score ?? undefined,
    })),
    recentActivity: (data.recent_activity ?? []).map((r: Record<string, any>) => ({
      date: r.date,
      challengesCompleted: r.challenges_completed,
      simulationsCompleted: r.simulations_completed ?? 0,
      activitiesCompleted: r.activities_completed ?? r.challenges_completed ?? 0,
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
    simulationSummaries: (data.simulation_summaries ?? []).map((summary: Record<string, any>) => ({
      simulationType: summary.simulation_type,
      completed: summary.completed,
      averageScore: summary.average_score,
      bestScore: summary.best_score,
      latestScore: summary.latest_score,
      latestCompletedAt: summary.latest_completed_at,
    })),
  };
}
/* eslint-enable @typescript-eslint/no-explicit-any */

export async function getBackendToken(requireAdmin = false): Promise<string | null> {
  const cookieStore = await cookies();

  // next-auth v4 session cookie name (non-production = no __Secure- prefix)
  const cookieName = 'next-auth.session-token';

  const sessionCookie = cookieStore.get(cookieName)?.value;
  if (!sessionCookie) return null;

  const token = await getToken({
    req: {
      cookies: { [cookieName]: sessionCookie },
      headers: {},
    } as unknown as Parameters<typeof getToken>[0]['req'],
    secret: process.env.NEXTAUTH_SECRET!,
    cookieName,
  });

  if (!token?.sub) return null;
  const identity = {
    sub: token.sub,
    email: (token.email as string) ?? undefined,
    name: (token.name as string) ?? undefined,
  };
  const userToken = signJwt({ ...identity, role: 'user' });

  if (!requireAdmin) return userToken;

  try {
    const response = await fetch(`${BACKEND_URL}/api/v1/admin/check`, {
      headers: { Authorization: `Bearer ${userToken}` },
      cache: 'no-store',
    });
    if (!response.ok) return null;
    const status = (await response.json()) as { is_admin?: boolean };
    if (!status.is_admin) return null;
    return signJwt({ ...identity, role: 'admin' });
  } catch {
    return null;
  }
}

export async function getSessionUserId(): Promise<string | null> {
  const cookieStore = await cookies();
  const cookieName = 'next-auth.session-token';
  const sessionCookie = cookieStore.get(cookieName)?.value;
  if (!sessionCookie) return null;
  const token = await getToken({
    req: {
      cookies: { [cookieName]: sessionCookie },
      headers: {},
    } as unknown as Parameters<typeof getToken>[0]['req'],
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
  requireAuth?: boolean;
  requireAdmin?: boolean;
}

export async function proxyToBackend({
  method,
  path,
  body,
  searchParams,
  headers,
  requireAdmin,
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

  const token = await getBackendToken(requireAdmin);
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
  if (opts.requireAuth !== false) {
    const userId = await getSessionUserId();
    if (!userId) return unauthorized();
  }

  try {
    const response = await proxyToBackend(opts);
    const rawBody = await response.text();
    let data: unknown;
    try {
      data = rawBody ? JSON.parse(rawBody) : {};
    } catch {
      console.error(
        `Backend returned a non-JSON response for ${opts.method} ${opts.path}:`,
        rawBody.slice(0, 500),
      );
      return NextResponse.json(
        { error: response.ok ? 'Backend returned an invalid response' : 'Backend request failed' },
        { status: response.ok ? 502 : response.status },
      );
    }
    const transformed = transform ? transform(data) : data;
    return NextResponse.json(transformed, { status: response.status });
  } catch (error) {
    console.error(`Backend request failed for ${opts.method} ${opts.path}:`, error);
    return NextResponse.json(
      { error: 'Backend service is unavailable' },
      { status: 502 },
    );
  }
}
