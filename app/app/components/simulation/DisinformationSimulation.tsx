'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { motion } from 'framer-motion';
import { useTranslations } from 'next-intl';
import { useQueryClient } from '@tanstack/react-query';
import { AlertTriangle, Bot, CheckCircle2, Flag, Flame, Heart, MessageCircle, Radio, Share2, SkipForward } from 'lucide-react';
import { FeedAction, FeedPost, SimulationEvent, useSimulationWebSocket } from '@lib/hooks/useSimulationWebSocket';

interface Scenario { id: string; title: string; description?: string; difficulty: number }
interface Comment { id: string; author: string; text: string }
interface Impact { postId: string; sequence: number; credibility: 'misleading' | 'credible' | 'ambiguous'; action: FeedAction; baseScore: number; streak: number; streakBonus: number; itemScore: number; amplificationDelta: number; elapsedMs: number; feedback: string; explanation: string; cues: string[] }
interface PostView extends FeedPost { comments: Comment[]; impact?: Impact }
interface Result { status: string; overallScore: number; detectionAccuracy: number; longestStreak: number; harmfulAmplification: number; averageReactionMs: number; timingInsight: string; interactions: Array<Impact & { postId: string; sequence: number }> }

export default function DisinformationSimulation({ locale }: { locale: string }) {
  const t = useTranslations('disinformationSimulation');
  const [scenarios, setScenarios] = useState<Scenario[]>([]);
  const [scenarioId, setScenarioId] = useState('');
  const [postCount, setPostCount] = useState(8);
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [posts, setPosts] = useState<PostView[]>([]);
  const [streak, setStreak] = useState(0);
  const [bestStreak, setBestStreak] = useState(0);
  const [impact, setImpact] = useState(0);
  const [error, setError] = useState('');
  const [starting, setStarting] = useState(false);
  const [result, setResult] = useState<Result | null>(null);
  const [analysisLoading, setAnalysisLoading] = useState(false);
  const readyAt = useRef<Record<string, number>>({});
  const postsRef = useRef<PostView[]>([]);
  const persistenceRef = useRef<Promise<unknown>>(Promise.resolve());
  const startedRef = useRef<string | null>(null);
  const pendingPostRef = useRef<string | null>(null);
  const resultsRequestedRef = useRef(false);
  const resultsRef = useRef<HTMLDivElement>(null);
  const queryClient = useQueryClient();

  useEffect(() => { postsRef.current = posts; }, [posts]);
  useEffect(() => {
    if (result) resultsRef.current?.scrollIntoView({ behavior:'smooth', block:'start' });
  }, [result]);
  useEffect(() => {
    fetch(`/api/challenges?category=disinformation&locale=${locale}`)
      .then(async (response) => { if (!response.ok) throw new Error(t('loadError')); return response.json(); })
      .then((data: { challenges?: Scenario[] }) => { const next=data.challenges ?? []; setScenarios(next); setScenarioId(next[0]?.id ?? ''); })
      .catch((reason: Error) => setError(reason.message));
  }, [locale, t]);

  const loadResults = useCallback(async (id: string) => {
    if (resultsRequestedRef.current) return;
    resultsRequestedRef.current=true;
    setAnalysisLoading(true);
    try {
      await persistenceRef.current;
      for (let attempt=0;attempt<8;attempt+=1) {
        const response = await fetch(`/api/simulations/${id}/results`, { cache:'no-store' });
        if (!response.ok) throw new Error(t('resultsError'));
        const report=await response.json() as Result;
        if (report.status==='completed') {
          setResult(report);
          await Promise.all([
            queryClient.invalidateQueries({ queryKey: ['profile', 'analytics'] }),
            queryClient.invalidateQueries({ queryKey: ['profile', 'achievements'] }),
          ]);
          return;
        }
        await new Promise((resolve)=>window.setTimeout(resolve,250));
      }
      throw new Error(t('resultsError'));
    } catch (reason) {
      resultsRequestedRef.current=false;
      throw reason;
    } finally {
      setAnalysisLoading(false);
    }
  }, [queryClient, t]);

  const onEvent = useCallback((event: SimulationEvent) => {
    if (event.event === 'error') { setError(event.data.text); return; }
    if (event.event === 'feed_post') {
      setPosts((current) => [...current, { ...event.data, comments: [] }]);
    }
    if (event.event === 'comment_delta') {
      setPosts((current) => current.map((post) => post.id === event.data.postId
        ? { ...post, comments: [...post.comments, { id:event.data.commentId, author:event.data.author, text:event.data.text }] }
        : post));
    }
    if (event.event === 'post_ready') readyAt.current[event.data.postId] = performance.now();
    if (event.event === 'impact_update') {
      pendingPostRef.current = null;
      const data: Impact = event.data;
      setStreak(data.streak); setBestStreak((value) => Math.max(value,data.streak)); setImpact((value) => value + data.amplificationDelta);
      setPosts((current) => current.map((post) => post.id === data.postId ? { ...post, impact:data } : post));
      const snapshot = postsRef.current.find((post) => post.id === data.postId);
      if (sessionId) {
        persistenceRef.current = persistenceRef.current.then(() => fetch(`/api/simulations/${sessionId}/interactions`, {
          method:'POST', headers:{'Content-Type':'application/json'}, body:JSON.stringify({ postId:data.postId, sequence:event.data.sequence,
            credibility:data.credibility, action:data.action, elapsedMs:data.elapsedMs, explanation:data.explanation, cues:data.cues,
            postSnapshot:snapshot ? { author:snapshot.author,handle:snapshot.handle,body:snapshot.body,topic:snapshot.topic } : {} }),
        }).then((response) => { if (!response.ok) throw new Error(t('saveError')); })).catch((reason: Error) => setError(reason.message));
        if (snapshot && event.data.sequence === snapshot.total) {
          void loadResults(sessionId).catch((reason: Error) => setError(reason.message));
        }
      }
    }
    if (event.event === 'disinformation_complete' && sessionId) {
      void loadResults(sessionId).catch((reason: Error) => setError(reason.message));
    }
  }, [loadResults, sessionId, t]);
  const { status, send } = useSimulationWebSocket({ sessionId, onEvent });

  const selected = useMemo(() => scenarios.find((scenario) => scenario.id === scenarioId), [scenarioId,scenarios]);
  useEffect(() => {
    if (status === 'connected' && sessionId && selected && startedRef.current !== sessionId) {
      if (send('disinformation_start', { scenarioId, scenarioTitle:selected.title, locale, postCount })) startedRef.current=sessionId;
    }
  }, [locale,postCount,scenarioId,selected,send,sessionId,status]);

  const start = async () => {
    if (!scenarioId) return;
    setStarting(true); setError(''); setPosts([]); setResult(null); setStreak(0); setBestStreak(0); setImpact(0); setAnalysisLoading(false); readyAt.current={}; resultsRequestedRef.current=false;
    try {
      const response=await fetch('/api/simulations/disinformation',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({scenarioId,locale,postCount})});
      if (!response.ok) throw new Error(t('startError'));
      const session=await response.json() as {id:string}; startedRef.current=null; setSessionId(session.id);
    } catch (reason) { setError(reason instanceof Error ? reason.message : t('startError')); }
    finally { setStarting(false); }
  };

  const act = (post: PostView, action: FeedAction) => {
    if (post.impact || status !== 'connected' || pendingPostRef.current === post.id) return;
    pendingPostRef.current=post.id;
    if (post.sequence===post.total) {
      setAnalysisLoading(true);
      window.setTimeout(()=>resultsRef.current?.scrollIntoView({behavior:'smooth',block:'start'}),0);
    }
    const elapsedMs=Math.max(0,Math.round(performance.now()-(readyAt.current[post.id] ?? performance.now())));
    if (!send(action,{postId:post.id,elapsedMs})) { pendingPostRef.current=null; setAnalysisLoading(false); setError(t('socketError')); }
  };

  return <div className="min-h-screen bg-[#f6f0df] bg-[linear-gradient(to_right,#0000000a_1px,transparent_1px),linear-gradient(to_bottom,#0000000a_1px,transparent_1px)] bg-[size:24px_24px] px-4 py-8">
    <div className="mx-auto max-w-6xl">
      <header className="border-4 border-black bg-amber-300 p-6 shadow-[8px_8px_0_0_#000] sm:p-8">
        <div className="flex flex-col justify-between gap-5 md:flex-row md:items-end"><div><div className="inline-flex items-center gap-2 border-2 border-black bg-white px-3 py-2 font-mono text-xs font-black uppercase"><Radio className="size-4"/>{t('trainingLabel')}</div><h1 className="mt-4 text-4xl font-black uppercase leading-none sm:text-6xl">{t('title')}</h1><p className="mt-3 max-w-2xl font-semibold">{t('subtitle')}</p></div>
        <div className="grid grid-cols-2 border-4 border-black bg-white text-center shadow-[4px_4px_0_0_#000]"><Stat label={t('streak')} value={`${streak} 🔥`}/><Stat label={t('algorithmImpact')} value={impact>0?`+${impact}`:`${impact}`}/></div></div>
      </header>
      {!sessionId && <section className="mt-8 border-4 border-black bg-white p-6 shadow-[8px_8px_0_0_#000]"><h2 className="text-2xl font-black uppercase">{t('chooseScenario')}</h2><div className="mt-5 grid gap-4 md:grid-cols-3">{scenarios.map((scenario)=><button key={scenario.id} onClick={()=>setScenarioId(scenario.id)} className={`border-3 border-black p-4 text-left ${scenarioId===scenario.id?'bg-blue-300 shadow-[4px_4px_0_0_#000]':'bg-white hover:bg-amber-100'}`}><div className="font-black uppercase">{scenario.title}</div><p className="mt-2 text-sm font-medium">{scenario.description}</p><div className="mt-3 font-mono text-[10px] font-black uppercase">{t('difficulty',{value:scenario.difficulty})}</div></button>)}</div><div className="mt-6 border-3 border-black bg-amber-100 p-4"><h3 className="font-black uppercase">{t('chooseLength')}</h3><p className="mt-1 text-sm font-medium">{t('chooseLengthHelp')}</p><div className="mt-3 flex flex-wrap gap-3">{[3,5,8].map((count)=><button key={count} type="button" onClick={()=>setPostCount(count)} aria-pressed={postCount===count} className={`min-w-14 border-2 border-black px-4 py-2 font-black ${postCount===count?'bg-black text-white shadow-[3px_3px_0_0_#f59e0b]':'bg-white hover:bg-yellow-200'}`}>{count}</button>)}</div></div><button onClick={start} disabled={!scenarioId||starting} className="mt-6 border-3 border-black bg-black px-6 py-3 font-black uppercase text-white shadow-[4px_4px_0_0_#f59e0b] disabled:opacity-40">{starting?t('starting'):t('start')}</button></section>}
      {error&&<div role="alert" className="mt-6 border-3 border-black bg-red-200 p-4 font-bold"><AlertTriangle className="mr-2 inline size-5"/>{error}</div>}
      {sessionId&&<div className="mt-8 grid gap-6 lg:grid-cols-[minmax(0,1fr)_280px]"><main className="space-y-6">{posts.map((post)=><motion.article key={post.id} initial={{opacity:0,y:32}} animate={{opacity:1,y:0}} className="border-4 border-black bg-white shadow-[7px_7px_0_0_#000]">
        <div className="flex items-center gap-3 border-b-3 border-black p-4"><div className="flex size-11 items-center justify-center border-2 border-black bg-violet-300 font-black">{post.author.slice(0,1)}</div><div><div className="font-black">{post.author}</div><div className="font-mono text-xs">{post.handle} · {t('postProgress',{current:post.sequence,total:post.total})}</div></div></div>
        <p className="p-5 text-lg font-semibold leading-relaxed">{post.body}</p>
        <div className="border-t-2 border-black bg-gray-50 p-4"><div className="mb-3 flex items-center gap-2 font-mono text-xs font-black uppercase"><MessageCircle className="size-4"/>{t('comments')}</div><div className="space-y-2">{post.comments.map((comment)=><div key={comment.id} className="border-l-4 border-black bg-white p-2 text-sm"><span className="font-black">{comment.author}: </span>{comment.text}</div>)}</div></div>
        {!post.impact?<div className="grid grid-cols-2 border-t-3 border-black sm:grid-cols-4"><ActionButton icon={SkipForward} label={t('scroll')} onClick={()=>act(post,'scroll_past')}/><ActionButton icon={Flag} label={t('report')} onClick={()=>act(post,'report')}/><ActionButton icon={Heart} label={t('like')} onClick={()=>act(post,'like')}/><ActionButton icon={Share2} label={t('share')} onClick={()=>act(post,'share')}/></div>
        :<div className={`border-t-3 border-black p-4 ${post.impact.baseScore>=60?'bg-emerald-200':'bg-orange-200'}`}><div className="flex flex-wrap items-center justify-between gap-2"><div className="font-black uppercase">{post.impact.baseScore>=60?<><CheckCircle2 className="mr-2 inline size-5"/>{t('streakContinues')}</>:t('streakReset')}</div><div className="font-mono text-xs font-black uppercase">{t('itemScore',{score:post.impact.itemScore})} · {post.impact.credibility}</div></div><p className="mt-2 font-semibold">{post.impact.feedback}</p><p className="mt-2 text-sm">{post.impact.explanation}</p><div className="mt-3 flex flex-wrap gap-2">{post.impact.cues.map((cue)=><span key={cue} className="border-2 border-black bg-white px-2 py-1 font-mono text-[10px] font-black uppercase">{cue}</span>)}</div></div>}
      </motion.article>)}{posts.length===0&&!result&&<div className="border-4 border-black bg-white p-10 text-center font-mono font-black uppercase shadow-[6px_6px_0_0_#000]">{status==='offline'?t('socketError'):t('generating')}</div>}</main>
      <aside className="space-y-5"><section className="border-4 border-black bg-white p-5 shadow-[6px_6px_0_0_#000]"><Flame className="size-7"/><h2 className="mt-3 font-black uppercase">{t('bestStreak')}</h2><div className="mt-2 text-5xl font-black">{bestStreak}</div><p className="mt-2 text-sm">{t('streakHelp')}</p></section><section className="border-4 border-black bg-cyan-200 p-5 shadow-[6px_6px_0_0_#000]"><Bot className="size-7"/><h2 className="mt-3 font-black uppercase">{t('algorithmTitle')}</h2><p className="mt-2 text-sm font-semibold">{t('algorithmLesson')}</p></section></aside></div>}
      <div ref={resultsRef}>{analysisLoading&&<div className="mt-8 border-4 border-black bg-yellow-200 p-6 text-center font-mono font-black uppercase shadow-[6px_6px_0_0_#000]">{t('preparingResults')}</div>}{result&&<ResultCard result={result} t={t}/>}</div>
    </div>
  </div>;
}

function Stat({label,value}:{label:string;value:string}) { return <div className="border-r-2 border-black p-3 last:border-r-0"><div className="font-mono text-[10px] font-black uppercase">{label}</div><div className="text-2xl font-black">{value}</div></div>; }
function ActionButton({icon:Icon,label,onClick}:{icon:typeof Heart;label:string;onClick:()=>void}) { return <button onClick={onClick} className="flex items-center justify-center gap-2 border-r-2 border-black p-3 font-black uppercase last:border-r-0 hover:bg-yellow-200"><Icon className="size-4"/>{label}</button>; }
function ResultCard({result,t}:{result:Result;t:ReturnType<typeof useTranslations<'disinformationSimulation'>>}) { return <section className="mt-8 border-4 border-black bg-yellow-200 p-6 shadow-[8px_8px_0_0_#000]"><h2 className="text-3xl font-black uppercase">{t('resultsTitle')}</h2><div className="mt-5 grid grid-cols-2 gap-3 md:grid-cols-4"><Stat label={t('overall')} value={`${result.overallScore}`}/><Stat label={t('accuracy')} value={`${result.detectionAccuracy}%`}/><Stat label={t('bestStreak')} value={`${result.longestStreak}`}/><Stat label={t('algorithmImpact')} value={`${result.harmfulAmplification}`}/></div><div className="mt-5 border-3 border-black bg-white p-4"><h3 className="font-black uppercase">{t('timingTitle')}</h3><p className="mt-2">{result.timingInsight}</p><p className="mt-2 font-mono text-xs font-black uppercase">{t('averageTime',{seconds:(result.averageReactionMs/1000).toFixed(1)})}</p></div><div className="mt-5 border-3 border-black bg-cyan-100 p-4"><h3 className="font-black uppercase">{t('resultsLessonTitle')}</h3><p className="mt-2 font-semibold">{t('resultsLesson')}</p></div></section>; }
