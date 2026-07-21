'use client';

import React, { useEffect, useMemo, useState } from 'react';
import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { useSession } from 'next-auth/react';
import { useTranslations } from 'next-intl';
import {
  ArrowRight,
  Bot,
  Check,
  ChevronLeft,
  Fish,
  MessageSquareMore,
  Newspaper,
  LogIn,
  ScanSearch,
  ShieldCheck,
  Sparkles,
} from 'lucide-react';
import { Challenge } from '@lib/types';
import { RenderChallenge } from '@/components/RenderChallenge';
import { useProgressPersistence, useProgressBroadcast } from '@lib/hooks/useProgressPersistence';
import { useRealtimeProgress, useRealtimeBroadcast } from '@lib/hooks/useRealtimeProgress';
import { useAutoMigration } from '@lib/hooks/useProgressMigration';
import { SyncSpinner } from './ui/progress-indicator';

type CategorySlug = 'deepfakes' | 'disinformation' | 'cyberbullying' | 'catfishing';

interface CategoryDesign { icon: typeof Bot; accent: string; soft: string; action: typeof Bot; simulation?: boolean; requiresAuth?: boolean }

const categoryDesign: Record<CategorySlug, CategoryDesign> = {
  deepfakes: { icon: Bot, accent: 'bg-blue-300', soft: 'bg-blue-100', action: ScanSearch },
  disinformation: { icon: Newspaper, accent: 'bg-amber-300', soft: 'bg-amber-100', action: Newspaper, simulation: true, requiresAuth: true },
  cyberbullying: { icon: ShieldCheck, accent: 'bg-red-300', soft: 'bg-red-100', action: MessageSquareMore, simulation: true },
  catfishing: { icon: Fish, accent: 'bg-emerald-300', soft: 'bg-emerald-100', action: ScanSearch },
};

interface ListChallengesProps {
  challenges?: Challenge[];
  userId?: string;
  categorySlug: CategorySlug;
}

export default function ListChallenges({ challenges: initialChallenges = [], userId, categorySlug }: ListChallengesProps) {
  const [challenges, setChallenges] = useState(initialChallenges);
  const [selectedChallenge, setSelectedChallenge] = useState<Challenge | null>(null);
  const [isLoading, setIsLoading] = useState(initialChallenges.length === 0);
  const [loadFailed, setLoadFailed] = useState(false);
  const params = useParams();
  const router = useRouter();
  const locale = (params?.locale as string) || 'en';
  const { data: session } = useSession();
  const t = useTranslations('challengeHub');
  const design = categoryDesign[categorySlug];
  const CategoryIcon = design.icon;
  const ActionIcon = design.action;

  const { getCategoryProgress, isChallengeCompleted, isAuthenticated } = useProgressPersistence();
  useRealtimeProgress();
  useRealtimeBroadcast();
  useProgressBroadcast();
  const { triggerAutoMigration, isMigrating } = useAutoMigration();

  useEffect(() => {
    if (session?.user?.id && !isAuthenticated) triggerAutoMigration(session.user.id);
  }, [session?.user?.id, isAuthenticated, triggerAutoMigration]);

  useEffect(() => {
    if (initialChallenges.length > 0) return;
    const controller = new AbortController();
    setIsLoading(true);
    setLoadFailed(false);
    fetch(`/api/challenges?category=${categorySlug}&locale=${locale}`, { signal: controller.signal })
      .then(async response => {
        if (!response.ok) throw new Error(`Challenge request failed: ${response.status}`);
        return response.json();
      })
      .then(data => setChallenges(Array.isArray(data?.challenges) ? data.challenges : []))
      .catch(error => {
        if (error instanceof Error && error.name !== 'AbortError') setLoadFailed(true);
      })
      .finally(() => setIsLoading(false));
    return () => controller.abort();
  }, [categorySlug, initialChallenges.length, locale]);

  const challengeIds = useMemo(() => challenges.map(challenge => challenge.id), [challenges]);
  const categoryProgress = getCategoryProgress(challengeIds);
  const completedCount = challengeIds.filter(id => isChallengeCompleted(id)).length;
  const localePrefix = locale === 'en' ? '' : `/${locale}`;
  const simulationHref = design.simulation
    ? design.requiresAuth && !session
      ? '/auth/signin'
      : `${localePrefix}/${categorySlug}/simulation`
    : null;

  const scrollToChallenges = () => document.getElementById('case-files')?.scrollIntoView({ behavior: 'smooth' });
  const openChallenge = (challenge: Challenge) => {
    if (session?.user?.id) {
      setSelectedChallenge(challenge);
      return;
    }
    const callbackUrl = `${localePrefix}/${categorySlug}`;
    router.push(`/auth/signin?callbackUrl=${encodeURIComponent(callbackUrl)}&locale=${locale}`);
  };

  if (selectedChallenge) {
    return (
      <div className="min-h-screen bg-[#f7f5ef] px-4 py-8 sm:px-6 lg:py-12">
        <div className="mx-auto max-w-6xl">
          <button onClick={() => setSelectedChallenge(null)} className="mb-7 inline-flex items-center gap-2 border-2 border-black bg-white px-4 py-3 font-black uppercase shadow-[4px_4px_0_0_#000] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none">
            <ChevronLeft className="size-5" /> {t('backToCases')}
          </button>
          <RenderChallenge challenges={[selectedChallenge]} userId={userId} categorySlug={categorySlug} onComplete={() => setSelectedChallenge(null)} />
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-[#f7f5ef] text-black">
      <section className="border-b-4 border-black px-4 py-8 sm:px-6 lg:py-12">
        <div className="mx-auto grid max-w-7xl overflow-hidden border-4 border-black bg-white shadow-[10px_10px_0_0_#000] lg:grid-cols-[1.35fr_.65fr]">
          <div className={`${design.accent} border-b-4 border-black p-6 sm:p-9 lg:border-b-0 lg:border-r-4 lg:p-12`}>
            <div className="mb-7 flex items-center gap-3">
              <div className="grid size-14 place-items-center border-3 border-black bg-white shadow-[4px_4px_0_0_#000]"><CategoryIcon className="size-7" /></div>
              <p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('fieldGuide')}</p>
            </div>
            <h1 className="max-w-4xl text-4xl font-black uppercase leading-[.95] sm:text-6xl lg:text-7xl">{t(`categories.${categorySlug}.title`)}</h1>
            <p className="mt-6 max-w-2xl text-lg font-bold leading-relaxed sm:text-xl">{t(`categories.${categorySlug}.description`)}</p>
            <div className="mt-8 flex flex-col gap-3 sm:flex-row">
              {simulationHref ? (
                <Link href={simulationHref} className="inline-flex items-center justify-center gap-3 border-3 border-black bg-black px-6 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#fff] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none">
                  <ActionIcon className="size-5" /> {design.requiresAuth && !session ? t('signInToSimulate') : t('startSimulation')} <ArrowRight className="size-5" />
                </Link>
              ) : (
                <button onClick={scrollToChallenges} className="inline-flex items-center justify-center gap-3 border-3 border-black bg-black px-6 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#fff] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none">
                  <ActionIcon className="size-5" /> {t('startTraining')} <ArrowRight className="size-5" />
                </button>
              )}
              {simulationHref && <button onClick={scrollToChallenges} className="border-3 border-black bg-white px-6 py-4 font-black uppercase transition hover:bg-black hover:text-white">{t('browseCases')}</button>}
            </div>
          </div>

          <aside className="flex flex-col justify-between p-6 sm:p-9">
            <div>
              <p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('missionBrief')}</p>
              <h2 className="mt-3 text-2xl font-black uppercase">{t(`categories.${categorySlug}.mission`)}</h2>
              <ul className="mt-6 space-y-4">
                {[0, 1, 2].map(index => <li key={index} className="flex gap-3 font-bold"><span className={`${design.accent} grid size-7 shrink-0 place-items-center border-2 border-black`}><Check className="size-4 stroke-[4]" /></span>{t(`categories.${categorySlug}.skill${index + 1}`)}</li>)}
              </ul>
            </div>
            <div className="mt-8 border-3 border-black bg-[#f7f5ef] p-4">
              <div className="flex items-end justify-between"><span className="font-mono text-xs font-black uppercase tracking-wider">{t('fieldProgress')}</span><strong className="text-2xl">{completedCount}/{challenges.length}</strong></div>
              <div className="mt-3 h-4 border-2 border-black bg-white"><div className={`${design.accent} h-full border-r-2 border-black transition-all`} style={{ width: `${Math.min(categoryProgress, 100)}%` }} /></div>
              <div className="mt-3 flex items-center gap-2 text-xs font-bold uppercase">{isMigrating && <SyncSpinner />}{isMigrating ? t('syncing') : t('progressSaved')}</div>
            </div>
          </aside>
        </div>
      </section>

      <section id="case-files" className="px-4 py-12 sm:px-6 lg:py-16">
        <div className="mx-auto max-w-7xl">
          <div className="mb-8 flex flex-col justify-between gap-3 border-b-4 border-black pb-5 sm:flex-row sm:items-end">
            <div><p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('practiceLibrary')}</p><h2 className="mt-2 text-3xl font-black uppercase sm:text-5xl">{t('caseFiles')}</h2></div>
            <p className="font-bold">{t('available', { count: challenges.length })}</p>
          </div>

          {isLoading ? <div className="grid gap-5 md:grid-cols-2 lg:grid-cols-3">{[0,1,2].map(i => <div key={i} className="h-64 animate-pulse border-3 border-black bg-white shadow-[6px_6px_0_0_#000]" />)}</div> : loadFailed ? (
            <div className="border-3 border-black bg-red-100 p-6 font-bold shadow-[6px_6px_0_0_#000]">{t('loadFailed')}</div>
          ) : challenges.length === 0 ? (
            <div className="border-3 border-black bg-white p-8 shadow-[6px_6px_0_0_#000]"><Sparkles className="size-8"/><h3 className="mt-4 text-2xl font-black uppercase">{t('emptyTitle')}</h3><p className="mt-2 font-semibold">{t('emptyDescription')}</p></div>
          ) : (
            <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
              {challenges.map((challenge, index) => {
                const complete = isChallengeCompleted(challenge.id);
                const difficulty = challenge.difficulty === 1 ? 'easy' : challenge.difficulty === 2 ? 'medium' : 'hard';
                const description = challenge.i18n?.[locale]?.description || challenge.description;
                return <button key={challenge.id} onClick={() => openChallenge(challenge)} className="group flex min-h-72 flex-col border-3 border-black bg-white text-left shadow-[7px_7px_0_0_#000] transition hover:translate-x-1.5 hover:translate-y-1.5 hover:shadow-none">
                  <div className={`${design.soft} flex items-center justify-between border-b-3 border-black px-5 py-3`}><span className="font-mono text-sm font-black">CASE {String(index + 1).padStart(2, '0')}</span><span className="border-2 border-black bg-white px-2 py-1 text-xs font-black uppercase">{t(`difficulty.${difficulty}`)}</span></div>
                  <div className="flex flex-1 flex-col p-5"><h3 className="text-2xl font-black uppercase leading-tight">{challenge.i18n?.[locale]?.title || challenge.title}</h3>{description && <p className="mt-4 line-clamp-3 font-semibold leading-relaxed text-zinc-700">{description}</p>}<div className="mt-auto flex items-center justify-between border-t-2 border-black pt-5"><span className={`inline-flex items-center gap-2 text-xs font-black uppercase ${complete ? 'text-emerald-700' : ''}`}>{!session?.user?.id && <LogIn className="size-4" />}{session?.user?.id ? (complete ? t('completed') : t('ready')) : t('signInToOpen')}</span><span className={`${design.accent} grid size-10 place-items-center border-2 border-black transition group-hover:bg-black group-hover:text-white`}><ArrowRight className="size-5" /></span></div></div>
                </button>;
              })}
            </div>
          )}
        </div>
      </section>
    </div>
  );
}
