'use client';

import Link from 'next/link';
import { useTranslations } from 'next-intl';
import {
  ArrowRight,
  BarChart3,
  Bot,
  Check,
  Flame,
  Fish,
  Newspaper,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Target,
  Trophy,
  type LucideIcon,
} from 'lucide-react';
import { useProfileAnalytics } from '@lib/hooks/profile/useProfileAnalytics';

interface DashboardProps {
  userId: string;
  firstName: string;
  locale: string;
}

interface CategoryMeta {
  slug: string;
  icon: LucideIcon;
  panelClass: string;
  accentClass: string;
}

const categories: CategoryMeta[] = [
  {
    slug: 'deepfakes',
    icon: Bot,
    panelClass: 'bg-blue-100',
    accentClass: 'bg-blue-500',
  },
  {
    slug: 'disinformation',
    icon: Newspaper,
    panelClass: 'bg-amber-100',
    accentClass: 'bg-amber-400',
  },
  {
    slug: 'cyberbullying',
    icon: ShieldCheck,
    panelClass: 'bg-red-100',
    accentClass: 'bg-red-400',
  },
  {
    slug: 'catfishing',
    icon: Fish,
    panelClass: 'bg-emerald-100',
    accentClass: 'bg-emerald-400',
  },
];

function getCategorySlug(category: string): string {
  const normalized = category
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();
  const compact = normalized.replace(/\s+/g, '');

  if (compact.includes('deepfake')) return 'deepfakes';
  if (compact.includes('disinform')) return 'disinformation';
  if (compact.includes('cyberbull')) return 'cyberbullying';
  if (compact.includes('catfish')) return 'catfishing';

  return normalized.replace(/\s+/g, '-');
}

function getLocalizedPath(locale: string, path: string): string {
  return locale === 'en' ? path : `/${locale}${path}`;
}

function DashboardSkeleton() {
  return (
    <div className="mx-auto max-w-7xl animate-pulse space-y-6 px-4 py-8 sm:px-6 lg:px-8">
      <div className="h-72 border-4 border-black bg-blue-100 shadow-[8px_8px_0_0_#000]" />
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {[0, 1, 2, 3].map((item) => (
          <div key={item} className="h-32 border-4 border-black bg-white shadow-[4px_4px_0_0_#000]" />
        ))}
      </div>
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1.7fr)_minmax(280px,0.8fr)]">
        <div className="h-96 border-4 border-black bg-white shadow-[8px_8px_0_0_#000]" />
        <div className="h-96 border-4 border-black bg-yellow-100 shadow-[8px_8px_0_0_#000]" />
      </div>
    </div>
  );
}

export default function Dashboard({ userId, firstName, locale }: DashboardProps) {
  const t = useTranslations('dashboard');
  const profileT = useTranslations('profileRecord');
  const { data: analytics, isLoading, isRefetching, error, refetch } = useProfileAnalytics(userId);

  if (isLoading) {
    return <DashboardSkeleton />;
  }

  if (error || !analytics) {
    return (
      <section className="mx-auto flex min-h-[65vh] max-w-7xl items-center px-4 py-12 sm:px-6 lg:px-8">
        <div className="w-full border-4 border-black bg-red-100 p-6 shadow-[8px_8px_0_0_#000] sm:p-10">
          <div className="mb-6 flex size-14 items-center justify-center border-4 border-black bg-white">
            <BarChart3 className="size-7" aria-hidden="true" />
          </div>
          <p className="mb-2 font-mono text-xs font-black uppercase tracking-[0.2em]">{t('eyebrow')}</p>
          <h1 className="max-w-2xl text-3xl font-black uppercase leading-tight sm:text-5xl">
            {t('error.title')}
          </h1>
          <p className="mt-4 max-w-xl text-base font-medium text-gray-700">{t('error.description')}</p>
          <button
            type="button"
            onClick={() => refetch()}
            disabled={isRefetching}
            className="mt-7 inline-flex items-center gap-2 border-2 border-black bg-black px-5 py-3 text-sm font-black uppercase tracking-wide text-white transition-transform hover:-translate-y-0.5 disabled:cursor-wait disabled:opacity-60"
          >
            <RefreshCw className={`size-4 ${isRefetching ? 'animate-spin' : ''}`} aria-hidden="true" />
            {t('error.retry')}
          </button>
        </div>
      </section>
    );
  }

  const totalActivities = analytics.totalActivities ?? analytics.completedChallenges ?? 0;
  const learningScore = analytics.averageLearningScore ?? analytics.averageScore ?? 0;
  const score = Number.isFinite(learningScore)
    ? Math.max(0, Math.min(100, learningScore))
    : 0;
  const weakestArea = [...analytics.weakAreas].sort((a, b) => a.accuracy - b.accuracy)[0];
  const latestAchievement = analytics.achievements[0];
  const recentActivity = analytics.recentActivity.slice(-7);
  const maxDailyActivities = Math.max(1, ...recentActivity.map((activity) => activity.activitiesCompleted ?? activity.challengesCompleted ?? 0));
  const profilePath = getLocalizedPath(locale, '/profile');

  return (
    <div
      id="dashboard"
      className="min-h-screen bg-[#f7f5ef] bg-[linear-gradient(to_right,#0000000a_1px,transparent_1px),linear-gradient(to_bottom,#0000000a_1px,transparent_1px)] bg-[size:24px_24px]"
    >
      <div className="mx-auto max-w-7xl px-4 py-8 sm:px-6 sm:py-12 lg:px-8">
        <section className="relative overflow-hidden border-4 border-black bg-blue-500 p-6 text-white shadow-[8px_8px_0_0_#000] sm:p-10 lg:p-12">
          <div className="absolute -right-16 -top-20 size-64 rounded-full border-[32px] border-white/15" />
          <div className="absolute -bottom-16 right-36 size-36 rotate-12 border-[20px] border-black/10" />

          <div className="relative grid items-center gap-8 lg:grid-cols-[minmax(0,1fr)_220px]">
            <div>
              <div className="mb-5 inline-flex items-center gap-2 border-2 border-black bg-yellow-300 px-3 py-2 font-mono text-xs font-black uppercase tracking-[0.18em] text-black shadow-[3px_3px_0_0_#000]">
                <Sparkles className="size-4" aria-hidden="true" />
                {t('eyebrow')}
              </div>
              <h1 className="max-w-3xl text-4xl font-black uppercase leading-[0.95] tracking-tight sm:text-6xl lg:text-7xl">
                {t('greeting', { name: firstName || t('explorer') })}
              </h1>
              <p className="mt-5 max-w-2xl text-base font-semibold leading-relaxed text-blue-50 sm:text-lg">
                {t('intro')}
              </p>
              <div className="mt-8 flex flex-col gap-3 sm:flex-row">
                <Link
                  href={getLocalizedPath(locale, weakestArea ? `/${getCategorySlug(weakestArea.category)}` : '/deepfakes')}
                  className="inline-flex items-center justify-center gap-2 border-2 border-black bg-black px-6 py-3.5 text-sm font-black uppercase tracking-wide text-white shadow-[4px_4px_0_0_#fff] transition-all hover:translate-x-1 hover:translate-y-1 hover:shadow-none"
                >
                  {t('continueTraining')}
                  <ArrowRight className="size-4" aria-hidden="true" />
                </Link>
                <Link
                  href={profilePath}
                  className="inline-flex items-center justify-center gap-2 border-2 border-black bg-white px-6 py-3.5 text-sm font-black uppercase tracking-wide text-black shadow-[4px_4px_0_0_#000] transition-all hover:translate-x-1 hover:translate-y-1 hover:shadow-none"
                >
                  {t('viewProfile')}
                </Link>
              </div>
            </div>

            <div className="justify-self-start lg:justify-self-end">
              <div className="relative flex size-44 items-center justify-center rounded-full border-4 border-black bg-black shadow-[7px_7px_0_0_#facc15] sm:size-52">
                <div
                  className="flex size-[calc(100%_-_16px)] items-center justify-center rounded-full"
                  style={{ background: `conic-gradient(#facc15 ${score * 3.6}deg, #dbeafe 0deg)` }}
                >
                  <div className="flex size-[calc(100%_-_24px)] flex-col items-center justify-center rounded-full border-4 border-black bg-white text-black">
                    <span className="text-4xl font-black sm:text-5xl">{Math.round(score)}</span>
                    <span className="mt-1 max-w-24 text-center font-mono text-[10px] font-black uppercase leading-tight tracking-wider">
                      {t('scoreLabel')}
                    </span>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </section>

        <section aria-label={t('stats.label')} className="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <StatCard icon={Check} value={totalActivities.toString()} label={t('stats.completed')} color="bg-emerald-300" />
          <StatCard icon={Target} value={`${Math.round(analytics.completionRate)}%`} label={t('stats.completion')} color="bg-blue-200" />
          <StatCard icon={BarChart3} value={`${Math.round(learningScore)}%`} label={t('stats.accuracy')} color="bg-violet-200" />
          <StatCard icon={Flame} value={analytics.streakData.currentStreak.toString()} label={t('stats.streak')} suffix={t('stats.days')} color="bg-orange-300" />
        </section>

        <div className="mt-8 grid items-start gap-6 lg:grid-cols-[minmax(0,1.65fr)_minmax(300px,0.8fr)]">
          <section className="border-4 border-black bg-white p-5 shadow-[8px_8px_0_0_#000] sm:p-7">
            <div className="mb-6 flex flex-col justify-between gap-3 border-b-4 border-black pb-5 sm:flex-row sm:items-end">
              <div>
                <p className="font-mono text-xs font-black uppercase tracking-[0.2em] text-blue-600">{t('missions.eyebrow')}</p>
                <h2 className="mt-2 text-3xl font-black uppercase tracking-tight sm:text-4xl">{t('missions.title')}</h2>
              </div>
              <p className="max-w-sm text-sm font-medium text-gray-600">{t('missions.description')}</p>
            </div>

            <div className="grid gap-4 sm:grid-cols-2">
              {categories.map((category) => {
                const categoryAnalytics = analytics.categoryBreakdown.find(
                  (item) => getCategorySlug(item.category) === category.slug,
                );
                const completed = categoryAnalytics?.completed ?? 0;
                const total = categoryAnalytics?.total ?? 0;
                const progress = total > 0 ? Math.min(100, (completed / total) * 100) : 0;
                const accuracy = categoryAnalytics?.accuracy ?? 0;
                const Icon = category.icon;

                return (
                  <Link
                    key={category.slug}
                    href={getLocalizedPath(locale, `/${category.slug}`)}
                    className={`group flex min-h-56 flex-col border-4 border-black p-5 shadow-[5px_5px_0_0_#000] transition-all hover:translate-x-1 hover:translate-y-1 hover:shadow-none ${category.panelClass}`}
                  >
                    <div className="flex items-start justify-between gap-4">
                      <div className={`flex size-12 items-center justify-center border-2 border-black ${category.accentClass}`}>
                        <Icon className="size-6" aria-hidden="true" />
                      </div>
                      <ArrowRight className="size-6 -rotate-45 transition-transform group-hover:rotate-0" aria-hidden="true" />
                    </div>
                    <h3 className="mt-5 text-xl font-black uppercase">{t(`categories.${category.slug}.title`)}</h3>
                    <p className="mt-1 text-sm font-medium text-gray-700">{t(`categories.${category.slug}.description`)}</p>
                    <div className="mt-auto pt-5">
                      <div className="mb-2 flex items-center justify-between font-mono text-[11px] font-black uppercase tracking-wide">
                        <span>{t('missions.progress', { completed, total })}</span>
                        <span>{Math.round(accuracy)}% {t('missions.accuracy')}</span>
                      </div>
                      <div className="h-4 border-2 border-black bg-white">
                        <div className={`h-full border-r-2 border-black ${category.accentClass}`} style={{ width: `${progress}%` }} />
                      </div>
                      {(categoryAnalytics?.simulationsCompleted ?? 0) > 0 && (
                        <div className="mt-3 inline-flex border-2 border-black bg-white px-2 py-1 font-mono text-[10px] font-black uppercase">
                          {profileT('simulationRecord', { count: categoryAnalytics?.simulationsCompleted ?? 0, score: Math.round(categoryAnalytics?.latestSimulationScore ?? 0) })}
                        </div>
                      )}
                    </div>
                  </Link>
                );
              })}
            </div>
          </section>

          <div className="space-y-6">
            <section className="border-4 border-black bg-yellow-300 p-5 shadow-[8px_8px_0_0_#000] sm:p-7">
              <div className="flex size-12 items-center justify-center border-2 border-black bg-white">
                <Target className="size-6" aria-hidden="true" />
              </div>
              <p className="mt-5 font-mono text-xs font-black uppercase tracking-[0.2em]">{t('focus.eyebrow')}</p>
              <h2 className="mt-2 text-3xl font-black uppercase leading-none">{t('focus.title')}</h2>
              {weakestArea ? (
                <>
                  <div className="mt-6 border-2 border-black bg-white p-4">
                    <div className="flex items-center justify-between gap-3">
                      <span className="font-black uppercase">{weakestArea.category}</span>
                      <span className="border-2 border-black bg-red-200 px-2 py-1 font-mono text-xs font-black">{Math.round(weakestArea.accuracy)}%</span>
                    </div>
                    <p className="mt-3 text-sm font-medium text-gray-700">{t('focus.description')}</p>
                  </div>
                  <Link
                    href={getLocalizedPath(locale, `/${getCategorySlug(weakestArea.category)}`)}
                    className="mt-5 flex w-full items-center justify-between border-2 border-black bg-black px-4 py-3 text-sm font-black uppercase tracking-wide text-white transition-transform hover:-translate-y-0.5"
                  >
                    {t('focus.action')}
                    <ArrowRight className="size-4" aria-hidden="true" />
                  </Link>
                </>
              ) : (
                <div className="mt-6 border-2 border-black bg-white p-4">
                  <p className="font-black uppercase">{t('focus.allClear')}</p>
                  <p className="mt-2 text-sm font-medium text-gray-700">{t('focus.allClearDescription')}</p>
                </div>
              )}
            </section>

            <section className="border-4 border-black bg-violet-200 p-5 shadow-[8px_8px_0_0_#000] sm:p-7">
              <div className="flex items-center justify-between gap-4">
                <div className="flex size-12 items-center justify-center border-2 border-black bg-white">
                  <Trophy className="size-6" aria-hidden="true" />
                </div>
                <span className="border-2 border-black bg-white px-3 py-1 font-mono text-xs font-black uppercase">
                  {analytics.achievements.length} {t('badge.count')}
                </span>
              </div>
              <h2 className="mt-5 text-2xl font-black uppercase">{t('badge.title')}</h2>
              {latestAchievement ? (
                <div className="mt-4 border-2 border-black bg-white p-4">
                  <p className="font-black">{typeof latestAchievement.metadata?.key === 'string' && ['first_simulation', 'strong_simulation_score', 'signal_guardian'].includes(latestAchievement.metadata.key) ? profileT(`milestoneNames.${latestAchievement.metadata.key}`) : latestAchievement.achievement_name}</p>
                  <p className="mt-1 text-sm font-medium text-gray-600">
                    {latestAchievement.achievement_description || t('badge.earned')}
                  </p>
                </div>
              ) : (
                <p className="mt-3 text-sm font-semibold text-gray-700">{t('badge.empty')}</p>
              )}
            </section>
          </div>
        </div>

        <section className="mt-8 border-4 border-black bg-white p-5 shadow-[8px_8px_0_0_#000] sm:p-7">
          <div className="flex flex-col justify-between gap-4 border-b-4 border-black pb-5 sm:flex-row sm:items-end">
            <div>
              <p className="font-mono text-xs font-black uppercase tracking-[0.2em] text-emerald-700">{t('momentum.eyebrow')}</p>
              <h2 className="mt-2 text-3xl font-black uppercase tracking-tight">{t('momentum.title')}</h2>
              <p className="mt-2 text-sm font-medium text-gray-600">{t('momentum.description')}</p>
            </div>
            <Link href={profilePath} className="inline-flex items-center gap-2 self-start font-black uppercase underline decoration-2 underline-offset-4 sm:self-auto">
              {t('momentum.fullReport')}
              <ArrowRight className="size-4" aria-hidden="true" />
            </Link>
          </div>

          {recentActivity.length > 0 ? (
            <div className="mt-6 grid min-h-52 grid-cols-7 items-end gap-2 sm:gap-4">
              {recentActivity.map((activity) => {
                const activityCount = activity.activitiesCompleted ?? activity.challengesCompleted ?? 0;
                const barHeight = 24 + (activityCount / maxDailyActivities) * 112;
                const formattedDate = new Intl.DateTimeFormat(locale === 'pt' ? 'pt-PT' : 'en-US', {
                  weekday: 'short',
                  day: 'numeric',
                }).format(new Date(`${activity.date}T12:00:00`));

                return (
                  <div key={activity.date} className="flex h-full min-w-0 flex-col items-center justify-end gap-2">
                    <span className="font-mono text-[10px] font-black sm:text-xs">{activityCount}</span>
                    <div
                      className="w-full max-w-16 border-2 border-black bg-emerald-400 shadow-[3px_3px_0_0_#000]"
                      style={{ height: `${barHeight}px` }}
                      title={t('momentum.daySummary', {
                        count: activityCount,
                        score: Math.round(activity.score),
                      })}
                    />
                    <span className="truncate font-mono text-[9px] font-black uppercase sm:text-[11px]">{formattedDate}</span>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="mt-6 flex min-h-44 flex-col items-center justify-center border-2 border-dashed border-black bg-gray-50 p-6 text-center">
              <Flame className="size-9" aria-hidden="true" />
              <p className="mt-3 font-black uppercase">{t('momentum.empty')}</p>
              <p className="mt-1 text-sm font-medium text-gray-600">{t('momentum.emptyDescription')}</p>
            </div>
          )}
        </section>
      </div>
    </div>
  );
}

interface StatCardProps {
  icon: LucideIcon;
  value: string;
  label: string;
  color: string;
  suffix?: string;
}

function StatCard({ icon: Icon, value, label, color, suffix }: StatCardProps) {
  return (
    <div className={`border-4 border-black p-5 shadow-[5px_5px_0_0_#000] ${color}`}>
      <div className="flex items-start justify-between gap-3">
        <div>
          <div className="flex items-baseline gap-1">
            <span className="text-3xl font-black sm:text-4xl">{value}</span>
            {suffix && <span className="font-mono text-xs font-black uppercase">{suffix}</span>}
          </div>
          <p className="mt-1 font-mono text-[11px] font-black uppercase tracking-wider text-gray-800">{label}</p>
        </div>
        <div className="flex size-10 shrink-0 items-center justify-center border-2 border-black bg-white">
          <Icon className="size-5" aria-hidden="true" />
        </div>
      </div>
    </div>
  );
}
