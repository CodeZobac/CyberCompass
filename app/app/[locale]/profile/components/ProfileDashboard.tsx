'use client';

import { useState } from 'react';
import Link from 'next/link';
import { useParams } from 'next/navigation';
import { useSession } from 'next-auth/react';
import { useTranslations } from 'next-intl';
import {
  ArrowRight, Award, BarChart3, Bot, CalendarDays, CheckCircle2,
  ChevronDown, Download, Fish, Flame, Medal, Newspaper, Share2,
  ShieldCheck, Sparkles, Target, X,
} from 'lucide-react';
import { useProfileAnalytics } from '@lib/hooks/profile/useProfileAnalytics';
import { useAchievements } from '@lib/hooks/profile/useAchievements';
import { useExport } from '@lib/hooks/profile/useExport';

interface ProfileDashboardProps { userId: string }

const categoryVisuals = {
  deepfakes: { icon: Bot, color: 'bg-blue-300' },
  disinformation: { icon: Newspaper, color: 'bg-amber-300' },
  cyberbullying: { icon: ShieldCheck, color: 'bg-red-300' },
  catfishing: { icon: Fish, color: 'bg-emerald-300' },
};

function categorySlug(name: string) {
  const normalized = name.toLowerCase().replace(/\s+/g, '-');
  return normalized in categoryVisuals ? normalized as keyof typeof categoryVisuals : 'deepfakes';
}

export function ProfileDashboard({ userId }: ProfileDashboardProps) {
  const { data: analytics, isLoading, error } = useProfileAnalytics(userId);
  const { data: achievements = [], isLoading: achievementsLoading } = useAchievements(userId);
  const exportMutation = useExport();
  const { data: session } = useSession();
  const params = useParams();
  const locale = (params?.locale as string) || 'en';
  const prefix = locale === 'en' ? '' : `/${locale}`;
  const t = useTranslations('profileRecord');
  const [showShare, setShowShare] = useState(false);
  const [shareStatus, setShareStatus] = useState<'idle' | 'loading' | 'copied' | 'error'>('idle');

  if (isLoading) return <div className="space-y-7"><div className="h-72 animate-pulse border-4 border-black bg-white shadow-[8px_8px_0_0_#000]"/><div className="grid gap-5 md:grid-cols-3">{[0,1,2].map(i => <div key={i} className="h-32 animate-pulse border-3 border-black bg-white"/>)}</div></div>;

  if (error) return <div className="border-4 border-black bg-red-200 p-7 shadow-[8px_8px_0_0_#000]"><h1 className="text-2xl font-black uppercase">{t('errorTitle')}</h1><p className="mt-2 font-semibold">{t('errorDescription')}</p></div>;
  if (!analytics) return <div className="border-4 border-black bg-amber-200 p-7 shadow-[8px_8px_0_0_#000]"><h1 className="text-2xl font-black uppercase">{t('emptyTitle')}</h1><p className="mt-2 font-semibold">{t('emptyDescription')}</p><Link href={`${prefix}/deepfakes`} className="mt-5 inline-flex items-center gap-2 border-3 border-black bg-black px-5 py-3 font-black uppercase text-white">{t('startTraining')} <ArrowRight className="size-5"/></Link></div>;

  const firstName = session?.user?.name?.split(' ')[0] || t('explorer');
  const focus = [...analytics.categoryBreakdown].sort((a, b) => a.accuracy - b.accuracy)[0];
  const focusSlug = focus ? categorySlug(focus.category) : 'deepfakes';
  const FocusIcon = categoryVisuals[focusSlug].icon;
  const dateLocale = locale === 'pt' ? 'pt-PT' : 'en-GB';
  const totalActivities = analytics.totalActivities ?? analytics.completedChallenges ?? 0;
  const completedSimulations = analytics.completedSimulations ?? 0;
  const learningScore = analytics.averageLearningScore ?? analytics.averageScore ?? 0;
  const visibleActivity = analytics.recentActivity.filter(activity => (activity.activitiesCompleted ?? activity.challengesCompleted ?? 0) > 0).slice(0, 3);
  const milestoneName = (item: typeof achievements[number]) => {
    const key = typeof item.metadata?.key === 'string' ? item.metadata.key : '';
    return ['first_simulation', 'strong_simulation_score', 'signal_guardian'].includes(key)
      ? t(`milestoneNames.${key}`)
      : item.achievement_name;
  };

  const generateShareLink = async () => {
    setShareStatus('loading');
    try {
      const response = await fetch('/api/profile/share', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ expiresInDays: 30 }) });
      if (!response.ok) throw new Error('share failed');
      const data = await response.json();
      await navigator.clipboard.writeText(data.shareUrl);
      setShareStatus('copied');
    } catch { setShareStatus('error'); }
  };

  return (
    <div className="space-y-9">
      <section className="grid overflow-hidden border-4 border-black bg-white shadow-[10px_10px_0_0_#000] lg:grid-cols-[1.35fr_.65fr]">
        <div className="border-b-4 border-black bg-blue-300 p-6 sm:p-9 lg:border-b-0 lg:border-r-4 lg:p-11">
          <div className="flex items-center gap-4">
            <div className="grid size-16 place-items-center border-3 border-black bg-white text-2xl font-black shadow-[4px_4px_0_0_#000]">{firstName.charAt(0).toUpperCase()}</div>
            <div><p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('eyebrow')}</p><p className="mt-1 font-bold text-zinc-700">{session?.user?.email}</p></div>
          </div>
          <h1 className="mt-8 text-4xl font-black uppercase leading-[.95] sm:text-6xl">{t('welcome', { name: firstName })}</h1>
          <p className="mt-5 max-w-2xl text-lg font-bold leading-relaxed">{t('summary')}</p>
        </div>
        <div className="flex flex-col justify-between p-6 sm:p-9">
          <div><p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('nextStep')}</p><div className="mt-4 flex items-center gap-3"><span className={`${categoryVisuals[focusSlug].color} grid size-12 place-items-center border-3 border-black`}><FocusIcon className="size-6"/></span><h2 className="text-2xl font-black uppercase">{focus?.category || t('beginJourney')}</h2></div><p className="mt-4 font-semibold leading-relaxed text-zinc-700">{focus ? t('focusDescription', { accuracy: focus.accuracy.toFixed(0) }) : t('beginDescription')}</p></div>
          <Link href={`${prefix}/${focusSlug}`} className="mt-7 inline-flex items-center justify-center gap-2 border-3 border-black bg-black px-5 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#9ca3af] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none">{t('continueTraining')} <ArrowRight className="size-5"/></Link>
        </div>
      </section>

      <section aria-label={t('headlineStats')} className="grid gap-5 md:grid-cols-3">
        <Metric icon={CheckCircle2} color="bg-emerald-300" value={String(totalActivities)} label={t('completed')} detail={t('activityMix', { simulations: completedSimulations, challenges: analytics.completedChallenges })}/>
        <Metric icon={Target} color="bg-amber-300" value={`${learningScore.toFixed(0)}%`} label={t('learningScore')} detail={t('acrossTraining')}/>
        <Metric icon={Flame} color="bg-red-300" value={String(analytics.streakData.currentStreak)} label={t('streak')} detail={t('bestStreak', { count: analytics.streakData.longestStreak })}/>
      </section>

      <section>
        <div className="mb-5 flex items-end justify-between border-b-4 border-black pb-4"><div><p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('skillsMap')}</p><h2 className="mt-2 text-3xl font-black uppercase sm:text-4xl">{t('categoryProgress')}</h2></div><span className="hidden font-bold sm:block">{analytics.completedChallenges}/{analytics.totalChallenges}</span></div>
        <div className="grid gap-5 md:grid-cols-2">
          {analytics.categoryBreakdown.map(category => {
            const slug = categorySlug(category.category); const visual = categoryVisuals[slug]; const Icon = visual.icon;
            const completion = category.total ? Math.round(category.completed / category.total * 100) : 0;
            return <Link key={category.categoryId} href={`${prefix}/${slug}`} className="group border-3 border-black bg-white p-5 shadow-[6px_6px_0_0_#000] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none"><div className="flex items-center justify-between"><div className="flex items-center gap-3"><span className={`${visual.color} grid size-11 place-items-center border-2 border-black`}><Icon className="size-5"/></span><h3 className="text-xl font-black uppercase">{category.category}</h3></div><ArrowRight className="size-5 transition group-hover:translate-x-1"/></div><div className="mt-5 flex justify-between text-xs font-black uppercase"><span>{t('completionValue', { value: completion })}</span><span>{t('accuracyValue', { value: category.accuracy.toFixed(0) })}</span></div><div className="mt-2 h-4 border-2 border-black bg-[#f7f5ef]"><div className={`${visual.color} h-full border-r-2 border-black`} style={{ width: `${completion}%` }}/></div>{category.simulationsCompleted > 0 && <div className="mt-3 inline-flex border-2 border-black bg-[#f7f5ef] px-2 py-1 font-mono text-[10px] font-black uppercase">{t('simulationRecord', { count: category.simulationsCompleted, score: (category.latestSimulationScore ?? 0).toFixed(0) })}</div>}</Link>;
          })}
        </div>
      </section>

      <section className="grid gap-7 lg:grid-cols-[1.3fr_.7fr]">
        <div className="border-3 border-black bg-white p-5 shadow-[7px_7px_0_0_#000] sm:p-7">
          <div className="flex items-center justify-between"><div><p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('learningLog')}</p><h2 className="mt-2 text-2xl font-black uppercase">{t('recentActivity')}</h2></div><CalendarDays className="size-7"/></div>
          {visibleActivity.length === 0 ? <p className="mt-7 border-t-2 border-black pt-5 font-semibold text-zinc-600">{t('noActivity')}</p> : <div className="mt-6 divide-y-2 divide-black border-y-2 border-black">{visibleActivity.map((activity, index) => <div key={`${activity.date}-${index}`} className="grid grid-cols-[1fr_auto] gap-4 py-4"><div><p className="font-black">{new Date(`${activity.date}T12:00:00`).toLocaleDateString(dateLocale, { day: 'numeric', month: 'short', year: 'numeric' })}</p><p className="mt-1 text-sm font-semibold text-zinc-600">{t('activityBreakdown', { simulations: activity.simulationsCompleted ?? 0, challenges: activity.challengesCompleted ?? 0 })}</p></div><span className="self-center border-2 border-black bg-blue-100 px-3 py-1 font-black">{(activity.score ?? 0).toFixed(0)}%</span></div>)}</div>}
        </div>

        <div className="border-3 border-black bg-amber-200 p-5 shadow-[7px_7px_0_0_#000] sm:p-7">
          <div className="flex items-center justify-between"><div><p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('milestones')}</p><h2 className="mt-2 text-2xl font-black uppercase">{t('achievements')}</h2></div><Medal className="size-7"/></div>
          {achievementsLoading ? <div className="mt-6 h-28 animate-pulse border-2 border-black bg-white/60"/> : achievements.length === 0 ? <div className="mt-6"><Award className="size-9"/><p className="mt-3 font-black">{t('noAchievements')}</p><p className="mt-1 text-sm font-semibold">{t('achievementHint')}</p></div> : <div className="mt-6 space-y-3">{achievements.slice(0, 3).map(item => <div key={item.id} className="flex items-center gap-3 border-2 border-black bg-white p-3"><Sparkles className="size-5 shrink-0"/><span className="text-sm font-black uppercase">{milestoneName(item)}</span></div>)}</div>}
        </div>
      </section>

      <details className="group border-3 border-black bg-white shadow-[6px_6px_0_0_#000]">
        <summary className="flex cursor-pointer list-none items-center justify-between p-5 font-black uppercase sm:p-6"><span className="flex items-center gap-3"><BarChart3 className="size-6"/>{t('detailedAnalytics')}</span><ChevronDown className="size-5 transition group-open:rotate-180"/></summary>
        <div className="border-t-3 border-black p-5 sm:p-6"><p className="font-semibold text-zinc-700">{t('trendDescription')}</p><div className="mt-6 grid gap-3">{analytics.recentActivity.slice(0, 8).map((activity, index) => <div key={`${activity.date}-trend-${index}`} className="grid grid-cols-[90px_1fr_48px] items-center gap-3 text-sm font-bold"><span>{new Date(activity.date).toLocaleDateString(dateLocale, { day: 'numeric', month: 'short' })}</span><div className="h-5 border-2 border-black bg-[#f7f5ef]"><div className="h-full border-r-2 border-black bg-blue-300" style={{ width: `${Math.min(100, Math.max(0, activity.score))}%` }}/></div><span className="text-right">{activity.score.toFixed(0)}%</span></div>)}</div>{analytics.recentActivity.length === 0 && <p className="mt-5 font-bold">{t('noTrend')}</p>}</div>
      </details>

      <section className="flex flex-col justify-between gap-4 border-t-4 border-black pt-6 sm:flex-row sm:items-center"><div><h2 className="text-xl font-black uppercase">{t('takeItWithYou')}</h2><p className="mt-1 font-semibold text-zinc-600">{t('shareDescription')}</p></div><div className="flex flex-wrap gap-3"><button onClick={() => exportMutation.mutate('pdf')} disabled={exportMutation.isPending} className="inline-flex items-center gap-2 border-2 border-black bg-white px-4 py-3 font-black uppercase shadow-[3px_3px_0_0_#000] disabled:opacity-50"><Download className="size-5"/>{t('exportPdf')}</button><button onClick={() => setShowShare(true)} className="inline-flex items-center gap-2 border-2 border-black bg-black px-4 py-3 font-black uppercase text-white shadow-[3px_3px_0_0_#999]"><Share2 className="size-5"/>{t('share')}</button></div></section>

      {showShare && <div className="fixed inset-0 z-50 grid place-items-center bg-black/60 p-4" role="dialog" aria-modal="true" aria-labelledby="share-title"><div className="w-full max-w-md border-4 border-black bg-[#f7f5ef] p-6 shadow-[10px_10px_0_0_#60a5fa]"><div className="flex items-start justify-between gap-4"><div><p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('privateByDefault')}</p><h2 id="share-title" className="mt-2 text-3xl font-black uppercase">{t('shareProgress')}</h2></div><button onClick={() => { setShowShare(false); setShareStatus('idle'); }} aria-label={t('close')} className="grid size-10 place-items-center border-2 border-black bg-white"><X/></button></div><p className="mt-5 font-semibold leading-relaxed">{t('privacyDescription')}</p><button onClick={generateShareLink} disabled={shareStatus === 'loading'} className="mt-6 inline-flex w-full items-center justify-center gap-2 border-3 border-black bg-blue-300 px-5 py-4 font-black uppercase shadow-[4px_4px_0_0_#000] disabled:opacity-60"><Share2 className="size-5"/>{shareStatus === 'loading' ? t('generating') : shareStatus === 'copied' ? t('copied') : t('createLink')}</button>{shareStatus === 'error' && <p className="mt-4 border-2 border-black bg-red-200 p-3 font-bold">{t('shareError')}</p>}</div></div>}
    </div>
  );
}

function Metric({ icon: Icon, color, value, label, detail }: { icon: typeof Target; color: string; value: string; label: string; detail: string }) {
  return <div className="flex items-center gap-4 border-3 border-black bg-white p-5 shadow-[5px_5px_0_0_#000]"><span className={`${color} grid size-12 shrink-0 place-items-center border-2 border-black`}><Icon className="size-6"/></span><div><p className="text-3xl font-black">{value}</p><p className="font-black uppercase">{label}</p><p className="text-xs font-semibold text-zinc-600">{detail}</p></div></div>;
}
