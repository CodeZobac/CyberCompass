export interface AdminStatus {
  isAdmin: boolean;
  isRootAdmin: boolean;
  canManageAdmins: boolean;
}

export interface AdminCategory {
  id: string;
  name: string;
  slug: string;
  description: string | null;
}

export interface AdminChallengeOption {
  id?: string;
  is_correct: boolean;
  translations: { en: string; pt: string };
}

export interface AdminChallenge {
  id: string;
  category_id: string;
  difficulty: number;
  order_index: number;
  is_published: boolean;
  published_at: string | null;
  translations: {
    en: { title: string; description: string | null };
    pt: { title: string; description: string | null };
  };
  options: AdminChallengeOption[];
}

export interface PendingQuestion {
  id: string;
  title: string;
  description: string | null;
  submitted_language: 'en' | 'pt';
  options: Array<{ content: string; is_correct: boolean }>;
  assigned_category_id: string | null;
  status: 'pending' | 'rejected';
  submitted_at: string;
  reviewed_at: string | null;
  submitted_by_user: { name: string | null; email: string | null };
  assigned_category: { name: string | null; slug: string | null };
}

export async function adminFetch<T>(url: string, init?: RequestInit): Promise<T> {
  const response = await fetch(url, {
    ...init,
    headers: init?.body ? { 'Content-Type': 'application/json', ...init.headers } : init?.headers,
  });
  const data = (await response.json().catch(() => ({}))) as T & { error?: string };
  if (!response.ok) throw new Error(data.error || `Request failed (${response.status})`);
  return data;
}

export function localizedAdminPath(locale: string, suffix = ''): string {
  const prefix = locale === 'en' ? '' : `/${locale}`;
  return `${prefix}/admin${suffix}`;
}
