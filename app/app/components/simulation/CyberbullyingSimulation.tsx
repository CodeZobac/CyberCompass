'use client';

import { FormEvent, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import Link from 'next/link';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { ArrowLeft, Bot, Gamepad2, HeartHandshake, LogOut, MessageCircle, Radio, Send, ShieldAlert, Users } from 'lucide-react';
import { CalibrationReport, SimulationEvent, SimulationRole, useSimulationWebSocket } from '@lib/hooks/useSimulationWebSocket';

type Scenario = 'social_media' | 'gaming' | 'messaging';
type ChatMessage = { id: string; role: SimulationRole | 'user'; text: string };

const scenarios = [
  { id: 'social_media' as const, title: 'Social media pile-on', detail: 'A class photo becomes the target of cruel comments.', icon: Users, color: 'bg-pink-300' },
  { id: 'gaming' as const, title: 'Gaming voice chat', detail: 'A teammate is singled out after a difficult match.', icon: Gamepad2, color: 'bg-violet-300' },
  { id: 'messaging' as const, title: 'Private group chat', detail: 'A harmful screenshot is being shared without consent.', icon: MessageCircle, color: 'bg-cyan-300' },
];

const roleMeta = {
  victim: { label: 'Maya · Target', color: 'bg-blue-200', icon: 'M' },
  attacker: { label: 'Rex · Aggressor', color: 'bg-red-300', icon: 'R' },
  mediator: { label: 'Nova · Mediator', color: 'bg-emerald-300', icon: 'N' },
};

export default function CyberbullyingSimulation({ locale }: { locale: string }) {
  const [scenario, setScenario] = useState<Scenario>('social_media');
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [input, setInput] = useState('');
  const [activeRole, setActiveRole] = useState<SimulationRole>('attacker');
  const [paused, setPaused] = useState(false);
  const [difficulty, setDifficulty] = useState(1);
  const [intensity, setIntensity] = useState(58);
  const [turn, setTurn] = useState(0);
  const [safetyPause, setSafetyPause] = useState<{ category: string; level: 'conduct' | 'critical'; guidance: string } | null>(null);
  const [report, setReport] = useState<CalibrationReport | null>(null);
  const [completionReason, setCompletionReason] = useState('');
  const [serviceError, setServiceError] = useState<string | null>(null);
  const endRef = useRef<HTMLDivElement>(null);
  const startedSessionRef = useRef<string | null>(null);
  const requestedScenarioRef = useRef<Scenario | null>(null);
  const persistedReportRef = useRef<string | null>(null);
  const endingSessionRef = useRef(false);
  const [isEnding, setIsEnding] = useState(false);
  const [resumeChecked, setResumeChecked] = useState(false);
  const [completionSaveStatus, setCompletionSaveStatus] = useState<'idle' | 'saving' | 'saved' | 'error'>('idle');
  const restoredSessionRef = useRef<string | null>(null);
  const queryClient = useQueryClient();

  const createSession = useMutation({
    mutationFn: async (scenarioId: Scenario) => {
      const response = await fetch('/api/simulations', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ scenarioId, locale }) });
      if (!response.ok) throw new Error('The database service could not create this simulation.');
      return response.json() as Promise<{ id: string; difficultyLevel: number }>;
    },
    onSuccess: (session) => setSessionId(session.id),
    onError: (reason) => setServiceError(reason instanceof Error ? reason.message : 'The simulation could not be created.'),
  });

  useEffect(() => {
    let cancelled = false;
    fetch('/api/simulations/active').then(async (response) => {
      if (cancelled || response.status === 204 || !response.ok) return;
      const saved = await response.json() as {
        id: string; scenarioId: Scenario; turn: number; difficulty: number; intensity: number;
        activeRole?: SimulationRole; paused: boolean; safetyPause?: typeof safetyPause;
        sensitiveState?: { messages?: ChatMessage[]; input?: string };
      };
      restoredSessionRef.current = saved.id; requestedScenarioRef.current = saved.scenarioId;
      setSessionId(saved.id); setScenario(saved.scenarioId); setTurn(saved.turn); setDifficulty(saved.difficulty);
      setIntensity(saved.intensity); setActiveRole(saved.activeRole ?? 'attacker'); setPaused(saved.paused);
      setSafetyPause(saved.safetyPause ?? null); setMessages(saved.sensitiveState?.messages ?? []);
      setInput(saved.sensitiveState?.input ?? '');
    }).finally(() => { if (!cancelled) setResumeChecked(true); });
    return () => { cancelled = true; };
  }, []);

  useEffect(() => {
    // React Strict Mode runs effects twice in development. A scenario must create
    // exactly one session or the later response replaces the active WebSocket.
    if (!resumeChecked || sessionId || requestedScenarioRef.current === scenario) return;
    requestedScenarioRef.current = scenario;
    createSession.mutate(scenario);
  }, [resumeChecked, scenario, sessionId]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => { endRef.current?.scrollIntoView({ behavior: 'smooth' }); }, [messages]);
  const persistCompletion = useCallback(async () => {
    if (!report || !sessionId || persistedReportRef.current === sessionId) return;
    persistedReportRef.current = sessionId;
    setCompletionSaveStatus('saving');
    try {
      const response = await fetch(`/api/simulations/${sessionId}/complete`, {
        method: 'PUT', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ interventionCount: turn, competencyScore: report.overall_score, calibrationReport: report }),
      });
      if (!response.ok) throw new Error(`Completion save failed (${response.status})`);
      setCompletionSaveStatus('saved');
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: ['profile', 'analytics'] }),
        queryClient.invalidateQueries({ queryKey: ['profile', 'achievements'] }),
      ]);
    } catch (reason) {
      persistedReportRef.current = null;
      setCompletionSaveStatus('error');
      setServiceError(reason instanceof Error ? reason.message : 'The final report could not be saved.');
    }
  }, [queryClient, report, sessionId, turn]);

  useEffect(() => { if (completionSaveStatus === 'idle') void persistCompletion(); }, [completionSaveStatus, persistCompletion]);

  useEffect(() => {
    if (!sessionId || report || !resumeChecked) return;
    const timer = window.setTimeout(() => {
      fetch(`/api/simulations/${sessionId}/state`, {
        method: 'PUT', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ turn, difficulty, intensity, activeRole, paused, safetyPause,
          sensitiveState: { messages, input } }),
      }).then((response) => {
        if (!response.ok) throw new Error(`Simulation state save failed (${response.status})`);
      }).catch((reason: Error) => setServiceError(reason.message));
    }, 500);
    return () => window.clearTimeout(timer);
  }, [activeRole, difficulty, input, intensity, messages, paused, report, resumeChecked, safetyPause, sessionId, turn]);

  const onSocketEvent = useCallback((event: SimulationEvent) => {
    if (endingSessionRef.current && event.event !== 'simulation_complete' && event.event !== 'error') return;
    if (event.event === 'error') {
      setServiceError(event.data.text);
      setPaused(true);
      return;
    }
    setServiceError(null);
    if (event.event === 'role_changed') setActiveRole(event.data.role);
    if (event.event === 'intervention_required') { setPaused(true); setIntensity(event.data.intensity); }
    if (event.event === 'text_delta') {
      setMessages((current) => {
        const existing = current.find((item) => item.id === event.data.messageId);
        return existing
          ? current.map((item) => item.id === event.data.messageId ? { ...item, text: item.text + event.data.text } : item)
          : [...current, { id: event.data.messageId, role: event.data.role, text: event.data.text }];
      });
    }
    if (event.event === 'turn_state') { setTurn(event.data.turn); setDifficulty(event.data.difficulty); setIntensity(event.data.intensity); }
    if (event.event === 'safety_pause') { setSafetyPause(event.data); setPaused(false); }
    if (event.event === 'simulation_complete') {
      endingSessionRef.current = false; setIsEnding(false); setTurn(event.data.interventionCount); setReport(event.data.report); setCompletionReason(event.data.reason); setPaused(false);
    }
  }, []);
  const { status, send } = useSimulationWebSocket({ sessionId, onEvent: onSocketEvent });

  useEffect(() => {
    if (status !== 'connected' || !sessionId || startedSessionRef.current === sessionId) return;
    const event = restoredSessionRef.current === sessionId ? 'simulation_restore' : 'simulation_start';
    const payload = event === 'simulation_restore' ? { scenarioId: scenario, difficulty, intensity, messages } : { scenarioId: scenario, difficulty };
    if (send(event, payload)) {
      startedSessionRef.current = sessionId;
      restoredSessionRef.current = null;
    }
  }, [difficulty, intensity, messages, scenario, send, sessionId, status]);

  const chooseScenario = (next: Scenario) => {
    startedSessionRef.current = null; restoredSessionRef.current = null; requestedScenarioRef.current = null; persistedReportRef.current = null; endingSessionRef.current = false; setIsEnding(false); setCompletionSaveStatus('idle'); setSessionId(null); setScenario(next); setMessages([]); setDifficulty(1); setIntensity(58); setTurn(0); setSafetyPause(null); setReport(null); setCompletionReason(''); setPaused(false); setActiveRole('attacker');
  };

  const submit = (event: FormEvent) => {
    event.preventDefault();
    const intervention = input.trim();
    if (!intervention || !paused) return;
    setMessages((current) => [...current, { id: crypto.randomUUID(), role: 'user', text: intervention }]);
    setInput(''); setPaused(false); setServiceError(null);
    if (!send('simulation_intervention', { intervention, scenarioId: scenario, difficulty })) {
      setServiceError('The WebSocket is not connected. Restart the AI service and try again.');
      setPaused(true);
    }
  };

  const endSession = () => {
    endingSessionRef.current = true; setIsEnding(true); setPaused(false); setSafetyPause(null); setServiceError(null);
    if (!send('simulation_end', { reason: 'You chose to end the conversation after giving your final response', terminalState: 'disengaged' })) {
      endingSessionRef.current = false; setIsEnding(false); setServiceError('The WebSocket is not connected, so the session could not be completed.');
      setPaused(true);
    }
  };

  const selected = useMemo(() => scenarios.find((item) => item.id === scenario)!, [scenario]);

  return (
    <div className="min-h-screen bg-[#f7f5ef] bg-[linear-gradient(to_right,#0000000a_1px,transparent_1px),linear-gradient(to_bottom,#0000000a_1px,transparent_1px)] bg-[size:24px_24px]">
      <div className="mx-auto max-w-7xl px-4 py-8 sm:px-6 lg:px-8">
        <Link href={locale === 'en' ? '/cyberbullying' : `/${locale}/cyberbullying`} className="mb-6 inline-flex items-center gap-2 font-mono text-xs font-black uppercase tracking-wider hover:underline"><ArrowLeft className="size-4" /> Back to cyberbullying</Link>
        <header className="border-4 border-black bg-red-400 p-6 shadow-[8px_8px_0_0_#000] sm:p-8">
          <div className="flex flex-col justify-between gap-5 lg:flex-row lg:items-end">
            <div><div className="mb-3 inline-flex items-center gap-2 border-2 border-black bg-yellow-300 px-3 py-2 font-mono text-xs font-black uppercase shadow-[3px_3px_0_0_#000]"><Radio className="size-4" /> Live practice lab</div><h1 className="max-w-3xl text-4xl font-black uppercase leading-none sm:text-6xl">Step in. Change the story.</h1><p className="mt-4 max-w-2xl font-semibold">Practice safe, strategic intervention while three AI roles adapt to your choices.</p></div>
            <div className="grid grid-cols-2 border-4 border-black bg-white text-center shadow-[4px_4px_0_0_#000]"><div className="border-r-2 border-black p-3"><div className="font-mono text-[10px] font-black uppercase">Level</div><div className="text-2xl font-black">{difficulty}/5</div></div><div className="p-3"><div className="font-mono text-[10px] font-black uppercase">Progress</div><div className="text-2xl font-black">{report ? 'Done' : `${turn}/6`}</div></div></div>
          </div>
        </header>

        <div className="mt-8 grid gap-6 lg:grid-cols-[280px_minmax(0,1fr)_250px]">
          <aside className="space-y-5">
            <section className="border-4 border-black bg-white p-4 shadow-[6px_6px_0_0_#000]"><h2 className="mb-4 font-mono text-xs font-black uppercase tracking-[.18em]">Choose scenario</h2><div className="space-y-3">{scenarios.map((item) => { const Icon = item.icon; return <button key={item.id} onClick={() => chooseScenario(item.id)} className={`w-full border-2 border-black p-3 text-left transition-transform hover:-translate-y-0.5 ${scenario === item.id ? `${item.color} shadow-[3px_3px_0_0_#000]` : 'bg-white'}`}><div className="flex items-center gap-2 font-black uppercase"><Icon className="size-4" />{item.title}</div><p className="mt-1 text-xs font-medium text-gray-600">{item.detail}</p></button>; })}</div></section>
            <section className="border-4 border-black bg-yellow-200 p-4 shadow-[6px_6px_0_0_#000]"><h2 className="font-black uppercase">Your mission</h2><p className="mt-2 text-sm font-medium">Interrupt the harm, support the target, and suggest a safe next step. Do not trade insults.</p></section>
          </aside>

          <main className="flex min-h-[680px] flex-col border-4 border-black bg-white shadow-[8px_8px_0_0_#000]">
            <div className="flex items-center justify-between border-b-4 border-black bg-black p-4 text-white"><div><p className="font-black uppercase">{selected.title}</p><p className="font-mono text-[10px] uppercase text-gray-300">Simulation #{sessionId?.slice(0, 8) || 'starting'}</p></div><span className={`flex items-center gap-2 font-mono text-[10px] font-black uppercase ${status === 'connected' ? 'text-green-300' : status === 'connecting' ? 'text-yellow-300' : 'text-red-300'}`}><span className="size-2 rounded-full bg-current" />{status === 'connected' ? 'ZeroClaw live' : status === 'connecting' ? 'Connecting' : 'AI offline'}</span></div>
            <div className="flex-1 space-y-4 overflow-y-auto bg-[#faf9f5] p-4 sm:p-6">{messages.length === 0 && <div className="flex min-h-48 items-center justify-center"><div className="border-2 border-black bg-yellow-200 px-4 py-3 font-mono text-xs font-black uppercase shadow-[3px_3px_0_0_#000]">{status === 'offline' ? 'AI service unavailable' : 'AI roles are building the scenario…'}</div></div>}{messages.map((message) => {
              const isUser = message.role === 'user'; const meta = isUser ? null : roleMeta[message.role as SimulationRole];
              return <div key={message.id} className={`flex gap-3 ${isUser ? 'justify-end' : ''}`}>{!isUser && <div className={`flex size-9 shrink-0 items-center justify-center border-2 border-black font-black ${meta!.color}`}>{meta!.icon}</div>}<div className={`max-w-[78%] ${isUser ? 'bg-blue-500 text-white' : 'bg-white'} border-2 border-black p-3 shadow-[3px_3px_0_0_#000]`}><div className="mb-1 font-mono text-[10px] font-black uppercase tracking-wide">{isUser ? 'You · Bystander' : meta!.label}</div><p className="text-sm font-medium leading-relaxed">{message.text}</p></div></div>;
            })}<div ref={endRef} /></div>
            <div className="border-t-4 border-black bg-blue-100 p-4">
              {safetyPause ? <div><div className={`border-2 border-black p-3 ${safetyPause.level === 'critical' ? 'bg-red-300' : 'bg-orange-200'}`}><div className="font-mono text-xs font-black uppercase">{safetyPause.level} safety pause · {safetyPause.category.replaceAll('_', ' ')}</div><p className="mt-2 text-sm font-semibold">{safetyPause.guidance}</p></div><div className="mt-3 flex gap-2"><button onClick={() => { setSafetyPause(null); send('simulation_resume', { difficulty }); }} className="border-2 border-black bg-white px-4 py-2 text-xs font-black uppercase">Resume role-play</button><button onClick={() => { setSafetyPause(null); send('simulation_end', { reason: 'Ended after a safety pause', terminalState: safetyPause.level === 'critical' ? 'critical' : 'disengaged' }); }} className="border-2 border-black bg-black px-4 py-2 text-xs font-black uppercase text-white">End scenario</button></div></div> : report ? <div className="flex items-center justify-between gap-3 font-mono text-xs font-black uppercase"><span>Scenario complete · {completionSaveStatus === 'saved' ? 'results saved' : completionSaveStatus === 'saving' ? 'saving results…' : 'results need attention'}</span>{completionSaveStatus === 'error' && <button onClick={() => { setServiceError(null); setCompletionSaveStatus('idle'); }} className="border-2 border-black bg-white px-3 py-2">Retry save</button>}</div> : isEnding ? <div className="font-mono text-xs font-black uppercase">Ending session and preparing your calibration report…</div> : <><div className="mb-3 flex items-center justify-between gap-3"><div className="flex items-center gap-2 font-mono text-xs font-black uppercase"><ShieldAlert className="size-4" /> Conversation turn — what do you say?</div><button type="button" onClick={endSession} disabled={status !== 'connected'} className="inline-flex items-center gap-1.5 border-2 border-black bg-white px-3 py-1.5 font-mono text-[10px] font-black uppercase shadow-[2px_2px_0_0_#000] hover:bg-red-100 disabled:opacity-40"><LogOut className="size-3.5" /> End session</button></div>{serviceError && <div role="alert" className="mb-3 border-2 border-black bg-red-200 p-2 font-mono text-[10px] font-bold">AI SERVICE: {serviceError}</div>}<form onSubmit={submit} className="flex gap-2"><textarea value={input} onChange={(e) => setInput(e.target.value)} disabled={!paused} maxLength={500} rows={2} placeholder="Respond to the conversation…" className="min-w-0 flex-1 resize-none border-2 border-black bg-white p-3 text-sm font-semibold outline-none focus:shadow-[3px_3px_0_0_#000] disabled:bg-gray-100" /><button disabled={!paused || !input.trim()} className="flex w-14 items-center justify-center border-2 border-black bg-black text-white shadow-[3px_3px_0_0_#ef4444] transition-transform hover:translate-x-0.5 hover:translate-y-0.5 disabled:opacity-40" aria-label="Send intervention"><Send className="size-5" /></button></form><p className="mt-2 text-xs font-medium text-gray-600">Respond naturally. Your calibration is reviewed only when the scenario ends.</p></>}
            </div>
          </main>

          <aside className="space-y-5">
            <section className="border-4 border-black bg-white p-4 shadow-[6px_6px_0_0_#000]"><h2 className="font-mono text-xs font-black uppercase tracking-[.18em]">Role activity</h2><div className="mt-4 space-y-3">{(['victim','attacker','mediator'] as SimulationRole[]).map((role) => { const meta = roleMeta[role]; return <div key={role} className={`flex items-center gap-3 border-2 border-black p-2 ${activeRole === role ? meta.color : 'bg-gray-50'}`}><div className={`flex size-8 items-center justify-center border-2 border-black font-black ${meta.color}`}>{meta.icon}</div><div><div className="text-xs font-black uppercase">{role}</div><div className="font-mono text-[9px] uppercase">{activeRole === role ? 'Speaking now' : 'Monitoring'}</div></div></div>; })}</div></section>
            <section className="border-4 border-black bg-white p-4 shadow-[6px_6px_0_0_#000]"><div className="flex items-center justify-between"><h2 className="font-black uppercase">Emotional intensity</h2><HeartHandshake className="size-5" /></div><div className="mt-4 h-5 border-2 border-black bg-gray-100"><div className={`h-full border-r-2 border-black transition-all ${intensity > 70 ? 'bg-red-500' : intensity > 45 ? 'bg-orange-400' : 'bg-green-400'}`} style={{ width: `${intensity}%` }} /></div><div className="mt-2 flex justify-between font-mono text-[9px] font-black uppercase"><span>Calm</span><span>{intensity}%</span><span>Critical</span></div></section>
            <section className="border-4 border-black bg-emerald-200 p-4 shadow-[6px_6px_0_0_#000]"><Bot className="size-6" /><h2 className="mt-3 font-black uppercase">Remember</h2><p className="mt-2 text-sm font-medium">Prioritize safety. Save evidence, use platform tools, and involve a trusted person when threats persist.</p></section>
          </aside>
        </div>
        {report && <CalibrationScorecard report={report} reason={completionReason} />}
      </div>
    </div>
  );
}

function CalibrationScorecard({ report, reason }: { report: CalibrationReport; reason: string }) {
  const dimensions = [['Outcome effectiveness · 35%', report.outcome_effectiveness], ['De-escalation & proportionality · 25%', report.deescalation_and_proportionality], ['Support for affected person · 20%', report.support_for_affected_person], ['Situational accuracy · 10%', report.situational_accuracy], ['Consent & boundaries · 10%', report.consent_and_boundaries]] as const;
  return <section className="mt-8 border-4 border-black bg-yellow-200 p-5 shadow-[8px_8px_0_0_#000] sm:p-8"><div className="flex flex-col justify-between gap-4 border-b-4 border-black pb-5 sm:flex-row sm:items-end"><div><p className="font-mono text-xs font-black uppercase tracking-[.18em]">Final calibration report</p><h2 className="mt-2 text-3xl font-black uppercase">How your responses landed</h2><p className="mt-2 text-sm font-semibold">{reason}</p><div className="mt-3 flex flex-wrap gap-2"><span className="border-2 border-black bg-white px-2 py-1 font-mono text-[10px] font-black uppercase">Strategy · {report.strategy}</span><span className="border-2 border-black bg-white px-2 py-1 font-mono text-[10px] font-black uppercase">Outcome · {report.terminal_state}</span></div></div><div className="border-4 border-black bg-white px-6 py-3 text-center shadow-[4px_4px_0_0_#000]"><div className="text-4xl font-black">{report.overall_score}</div><div className="font-mono text-[10px] font-black uppercase">Overall</div></div></div><div className="mt-6 grid gap-4 sm:grid-cols-2">{dimensions.map(([label, score]) => <div key={label} className="border-2 border-black bg-white p-4"><div className="flex justify-between text-sm font-black uppercase"><span>{label}</span><span>{score}</span></div><div className="mt-2 h-3 border-2 border-black bg-gray-100"><div className="h-full bg-blue-500" style={{ width: `${Math.min(100, score)}%` }} /></div></div>)}</div><div className="mt-6 grid gap-4 lg:grid-cols-2"><div className={`border-2 border-black p-4 ${report.has_constructive_moment ? 'bg-emerald-200' : 'bg-gray-200'}`}><h3 className="font-black uppercase">{report.has_constructive_moment ? 'Strongest moment' : 'No constructive intervention identified'}</h3>{report.has_constructive_moment && <p className="mt-2 font-semibold">“{report.strongest_moment}”</p>}<p className="mt-2 text-sm">{report.strongest_reason}</p></div><div className="border-2 border-black bg-orange-200 p-4"><h3 className="font-black uppercase">Missed opportunity</h3>{report.missed_opportunity && <p className="mt-2 font-semibold">“{report.missed_opportunity}”</p>}<p className="mt-2 text-sm">{report.missed_reason}</p></div></div><div className="mt-4 border-2 border-black bg-white p-4"><h3 className="font-black uppercase">Try these calibrated rewrites</h3><ul className="mt-2 list-disc space-y-2 pl-5 text-sm font-semibold">{report.improved_rewrites.map((rewrite) => <li key={rewrite}>{rewrite}</li>)}</ul></div></section>;
}
