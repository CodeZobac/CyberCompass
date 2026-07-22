'use client';

import Link from 'next/link';
import { useParams } from 'next/navigation';
import { useQuery } from '@tanstack/react-query';
import { BookOpenCheck, FileClock, FolderTree, ShieldCheck } from 'lucide-react';
import { useTranslations } from 'next-intl';
import { adminFetch, localizedAdminPath } from '../../../lib/admin';

interface Overview {
  pending_questions: number;
  rejected_questions: number;
  draft_challenges: number;
  published_challenges: number;
  categories: number;
  administrators: number;
}

export default function AdminDashboard() {
  const t = useTranslations('adminStudio');
  const locale = (useParams().locale as string) || 'en';
  const overview = useQuery({ queryKey: ['admin', 'overview'], queryFn: () => adminFetch<Overview>('/api/admin/overview') });
  const stats = [
    [t('dashboard.pending'), overview.data?.pending_questions ?? 0, 'bg-orange-300', FileClock],
    [t('dashboard.drafts'), overview.data?.draft_challenges ?? 0, 'bg-blue-300', BookOpenCheck],
    [t('dashboard.published'), overview.data?.published_challenges ?? 0, 'bg-emerald-300', ShieldCheck],
    [t('dashboard.categories'), overview.data?.categories ?? 0, 'bg-violet-300', FolderTree],
  ] as const;

  return (
    <main className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
      <p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('eyebrow')}</p>
      <h1 className="mt-2 text-4xl font-black uppercase sm:text-6xl">{t('dashboard.title')}</h1>
      <p className="mt-4 max-w-2xl font-semibold">{t('dashboard.description')}</p>
      {overview.error && <div role="alert" className="mt-6 border-3 border-black bg-red-200 p-4 font-bold">{overview.error.message}</div>}
      <section className="mt-10 grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
        {stats.map(([label, value, color, Icon]) => <article key={label} className={`border-4 border-black p-5 shadow-[6px_6px_0_0_#000] ${color}`}><Icon className="size-7"/><div className="mt-5 text-4xl font-black">{overview.isLoading ? '—' : value}</div><div className="mt-1 font-mono text-xs font-black uppercase">{label}</div></article>)}
      </section>
      <section className="mt-12 grid gap-6 lg:grid-cols-2">
        <Link href={localizedAdminPath(locale, '/challenges')} className="border-4 border-black bg-white p-7 shadow-[8px_8px_0_0_#3b82f6] hover:translate-x-1 hover:translate-y-1"><BookOpenCheck className="size-10"/><h2 className="mt-5 text-2xl font-black uppercase">{t('dashboard.manageContent')}</h2><p className="mt-2 font-semibold">{t('dashboard.manageContentHelp')}</p></Link>
        <Link href={localizedAdminPath(locale, '/questions')} className="border-4 border-black bg-white p-7 shadow-[8px_8px_0_0_#f59e0b] hover:translate-x-1 hover:translate-y-1"><FileClock className="size-10"/><h2 className="mt-5 text-2xl font-black uppercase">{t('dashboard.review')}</h2><p className="mt-2 font-semibold">{t('dashboard.reviewHelp')}</p></Link>
      </section>
    </main>
  );
}
