'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { AnimatePresence, motion } from 'framer-motion';
import { useTranslations } from 'next-intl';
import {
  AlertTriangle,
  ArrowRight,
  AudioLines,
  BrainCircuit,
  Check,
  CircleHelp,
  Image as ImageIcon,
  Mic,
  RotateCcw,
  ShieldCheck,
  Square,
  Timer,
  X,
} from 'lucide-react';
import { DeepfakeChallenge, DeepfakeChallengeSet, DeepfakeVerdictResult } from '@lib/deepfakes';
import { SimulationEvent, useSimulationWebSocket } from '@lib/hooks/useSimulationWebSocket';

interface Props {
  locale: string;
}

function nearestChallenge(
  challenges: DeepfakeChallenge[],
  attempted: Set<string>,
  targetDifficulty: number,
) {
  return challenges
    .filter(challenge => !attempted.has(challenge.id))
    .sort((left, right) => {
      const distance = Math.abs(left.difficulty - targetDifficulty) - Math.abs(right.difficulty - targetDifficulty);
      return distance || left.difficulty - right.difficulty || left.orderIndex - right.orderIndex;
    })[0] || null;
}

async function fetchChallenges(locale: string): Promise<DeepfakeChallengeSet> {
  const response = await fetch(`/api/deepfakes/challenges?locale=${encodeURIComponent(locale)}`, {
    cache: 'no-store',
  });
  if (!response.ok) throw new Error('challenge-load-failed');
  return response.json();
}

export default function DeepfakeDetectionChallenge({ locale }: Props) {
  const t = useTranslations('deepfakeChallenge');
  const runId = useMemo(() => crypto.randomUUID(), []);
  const [current, setCurrent] = useState<DeepfakeChallenge | null>(null);
  const [attempted, setAttempted] = useState<Set<string>>(new Set());
  const [selectedOptionId, setSelectedOptionId] = useState<string | null>(null);
  const [selectedIndicators, setSelectedIndicators] = useState<Set<string>>(new Set());
  const [result, setResult] = useState<DeepfakeVerdictResult | null>(null);
  const [confidence, setConfidence] = useState<number | null>(null);
  const [feedback, setFeedback] = useState('');
  const [personalFeedback, setPersonalFeedback] = useState('');
  const [feedbackStreaming, setFeedbackStreaming] = useState(false);
  const [secondsLeft, setSecondsLeft] = useState(0);
  const [timerStarted, setTimerStarted] = useState(false);
  const [personalError, setPersonalError] = useState('');
  const [recording, setRecording] = useState(false);
  const deadlineRef = useRef<number | null>(null);
  const mediaRecorderRef = useRef<MediaRecorder | null>(null);
  const mediaStreamRef = useRef<MediaStream | null>(null);
  const recordingChunksRef = useRef<Blob[]>([]);

  const challengeQuery = useQuery({
    queryKey: ['deepfake-challenges', locale],
    queryFn: () => fetchChallenges(locale),
  });

  useEffect(() => {
    const data = challengeQuery.data;
    if (!data || current) return;
    setConfidence(data.confidenceScore);
    setCurrent(nearestChallenge(data.challenges, new Set(), data.recommendedDifficulty));
  }, [challengeQuery.data, current]);

  const handleSocketEvent = useCallback((message: SimulationEvent) => {
    if (message.event !== 'text_delta' || !('channel' in message.data)) return;
    const { channel, text, isFinished } = message.data;
    if (channel === 'deepfake_feedback') {
      if (text) setFeedback(previous => previous + text);
      if (isFinished) setFeedbackStreaming(false);
    } else {
      if (text) setPersonalFeedback(previous => previous + text);
    }
  }, []);
  const { status: socketStatus, send } = useSimulationWebSocket({
    sessionId: runId,
    onEvent: handleSocketEvent,
  });

  const verdictMutation = useMutation({
    mutationFn: async (timedOut: boolean) => {
      if (!current) throw new Error('missing-challenge');
      const response = await fetch('/api/deepfakes/challenges', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          clientAttemptId: crypto.randomUUID(),
          challengeId: current.id,
          optionId: timedOut ? null : selectedOptionId,
          selectedIndicatorIds: [...selectedIndicators],
          elapsedMs: Math.max(0, current.media.timeLimitSeconds * 1000 - secondsLeft * 1000),
          timedOut,
          locale,
        }),
      });
      if (!response.ok) throw new Error('verdict-save-failed');
      return response.json() as Promise<DeepfakeVerdictResult>;
    },
    onSuccess: data => {
      setResult(data);
      setConfidence(data.confidenceScore);
      setAttempted(previous => new Set(previous).add(current!.id));
      setFeedback('');
      setFeedbackStreaming(true);
      if (!send('deepfake_feedback_request', { attemptId: data.attemptId, locale })) {
        setFeedback(data.deterministicSummary);
        setFeedbackStreaming(false);
      }
    },
  });

  const submitTimedOutRef = useRef<() => void>(() => undefined);
  submitTimedOutRef.current = () => {
    if (!verdictMutation.isPending && !result) verdictMutation.mutate(true);
  };

  useEffect(() => {
    if (!timerStarted || result || !current) return;
    const timer = window.setInterval(() => {
      const remaining = Math.max(0, Math.ceil(((deadlineRef.current || Date.now()) - Date.now()) / 1000));
      setSecondsLeft(remaining);
      if (remaining === 0) {
        window.clearInterval(timer);
        submitTimedOutRef.current();
      }
    }, 250);
    return () => window.clearInterval(timer);
  }, [current, result, timerStarted]);

  const startTimer = () => {
    if (!current || timerStarted) return;
    deadlineRef.current = Date.now() + current.media.timeLimitSeconds * 1000;
    setSecondsLeft(current.media.timeLimitSeconds);
    setTimerStarted(true);
  };

  const nextChallenge = () => {
    if (!challengeQuery.data || !result) return;
    const next = nearestChallenge(challengeQuery.data.challenges, attempted, result.nextDifficulty);
    setCurrent(next);
    setResult(null);
    setSelectedOptionId(null);
    setSelectedIndicators(new Set());
    setFeedback('');
    setTimerStarted(false);
    deadlineRef.current = null;
    if (next) setSecondsLeft(next.media.timeLimitSeconds);
  };

  const analyzeAudio = async (blob: Blob) => {
    if (blob.size > 25 * 1024 * 1024) throw new Error('file-too-large');
    const context = new AudioContext();
    try {
      const buffer = await context.decodeAudioData(await blob.arrayBuffer());
      if (buffer.duration > 60) throw new Error('audio-too-long');
      const samples = buffer.getChannelData(0);
      const stride = Math.max(1, Math.floor(samples.length / 50_000));
      let sumSquares = 0;
      let peak = 0;
      let crossings = 0;
      let previous = samples[0] || 0;
      let count = 0;
      for (let index = 0; index < samples.length; index += stride) {
        const sample = samples[index];
        sumSquares += sample * sample;
        peak = Math.max(peak, Math.abs(sample));
        if ((sample >= 0) !== (previous >= 0)) crossings += 1;
        previous = sample;
        count += 1;
      }
      const sent = send('personal_media_analysis_request', {
        locale,
        mediaKind: 'audio',
        features: {
          durationMs: Math.round(buffer.duration * 1000),
          sampleRate: buffer.sampleRate,
          channels: buffer.numberOfChannels,
          rms: Math.sqrt(sumSquares / Math.max(1, count)),
          peak,
          zeroCrossingRate: crossings / Math.max(1, count),
        },
      });
      if (!sent) throw new Error('ai-offline');
    } finally {
      await context.close();
    }
  };

  const analyzeImage = async (file: File) => {
    if (file.size > 10 * 1024 * 1024) throw new Error('file-too-large');
    const bitmap = await createImageBitmap(file);
    try {
      if (bitmap.width * bitmap.height > 12_000_000) throw new Error('image-too-large');
      const canvas = document.createElement('canvas');
      const scale = Math.min(1, 256 / Math.max(bitmap.width, bitmap.height));
      canvas.width = Math.max(1, Math.round(bitmap.width * scale));
      canvas.height = Math.max(1, Math.round(bitmap.height * scale));
      const context = canvas.getContext('2d', { willReadFrequently: true });
      if (!context) throw new Error('decode-failed');
      context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
      const pixels = context.getImageData(0, 0, canvas.width, canvas.height).data;
      let edgeTotal = 0;
      let noiseTotal = 0;
      let comparisons = 0;
      for (let y = 1; y < canvas.height; y += 1) {
        for (let x = 1; x < canvas.width; x += 1) {
          const index = (y * canvas.width + x) * 4;
          const left = index - 4;
          const above = index - canvas.width * 4;
          const luminance = (pixels[index] + pixels[index + 1] + pixels[index + 2]) / 765;
          const leftLum = (pixels[left] + pixels[left + 1] + pixels[left + 2]) / 765;
          const aboveLum = (pixels[above] + pixels[above + 1] + pixels[above + 2]) / 765;
          edgeTotal += Math.abs(luminance - leftLum);
          noiseTotal += Math.abs(luminance - (leftLum + aboveLum) / 2);
          comparisons += 1;
        }
      }
      const sent = send('personal_media_analysis_request', {
        locale,
        mediaKind: 'image',
        features: {
          width: bitmap.width,
          height: bitmap.height,
          aspectRatio: bitmap.width / bitmap.height,
          edgeDensity: edgeTotal / Math.max(1, comparisons),
          noiseEstimate: noiseTotal / Math.max(1, comparisons),
        },
      });
      if (!sent) throw new Error('ai-offline');
    } finally {
      bitmap.close();
    }
  };

  const analyzePersonalFile = async (file: File) => {
    setPersonalError('');
    setPersonalFeedback('');
    try {
      if (file.type.startsWith('audio/')) await analyzeAudio(file);
      else if (file.type.startsWith('image/')) await analyzeImage(file);
      else throw new Error('unsupported-file');
    } catch {
      setPersonalError(t('personalError'));
    }
  };

  const startRecording = async () => {
    setPersonalError('');
    setPersonalFeedback('');
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const recorder = new MediaRecorder(stream);
      mediaStreamRef.current = stream;
      mediaRecorderRef.current = recorder;
      recordingChunksRef.current = [];
      recorder.ondataavailable = event => {
        if (event.data.size) recordingChunksRef.current.push(event.data);
      };
      recorder.onstop = () => {
        const blob = new Blob(recordingChunksRef.current, { type: recorder.mimeType });
        mediaStreamRef.current?.getTracks().forEach(track => track.stop());
        mediaStreamRef.current = null;
        setRecording(false);
        void analyzeAudio(blob).catch(() => setPersonalError(t('personalError')));
      };
      recorder.start();
      setRecording(true);
      window.setTimeout(() => {
        if (recorder.state === 'recording') recorder.stop();
      }, 15_000);
    } catch {
      setPersonalError(t('microphoneError'));
    }
  };

  useEffect(() => () => {
    if (mediaRecorderRef.current?.state === 'recording') mediaRecorderRef.current.stop();
    mediaStreamRef.current?.getTracks().forEach(track => track.stop());
  }, []);

  if (challengeQuery.isPending) {
    return <div className="min-h-[60vh] bg-[#f7f5ef] p-8 font-black uppercase">{t('loading')}</div>;
  }
  if (challengeQuery.isError) {
    return <div role="alert" className="m-6 border-4 border-black bg-red-200 p-7 font-black shadow-[7px_7px_0_0_#000]">{t('loadFailed')}</div>;
  }
  if (challengeQuery.data?.challenges.length === 0) {
    return <div className="min-h-[60vh] bg-[#f7f5ef] p-8"><div className="border-4 border-black bg-amber-200 p-8 shadow-[8px_8px_0_0_#000]"><ShieldCheck className="size-12"/><h1 className="mt-4 text-4xl font-black uppercase">{t('preparingTitle')}</h1><p className="mt-3 max-w-3xl font-bold">{t('preparingBody')}</p></div></div>;
  }
  if (!current) {
    return <div className="min-h-[60vh] bg-[#f7f5ef] p-8"><div className="border-4 border-black bg-emerald-200 p-8 shadow-[8px_8px_0_0_#000]"><ShieldCheck className="size-12"/><h1 className="mt-4 text-4xl font-black uppercase">{t('completeTitle')}</h1><p className="mt-3 font-bold">{t('completeBody')}</p></div></div>;
  }

  const timerPercent = timerStarted ? secondsLeft / current.media.timeLimitSeconds * 100 : 100;
  return (
    <main className="min-h-screen bg-[#f7f5ef] px-4 py-8 text-black sm:px-6 lg:py-12">
      <div className="mx-auto max-w-7xl">
        <header className="mb-7 grid gap-5 border-4 border-black bg-blue-300 p-6 shadow-[9px_9px_0_0_#000] md:grid-cols-[1fr_auto] md:items-end">
          <div><p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('eyebrow')}</p><h1 className="mt-3 text-4xl font-black uppercase leading-none sm:text-6xl">{t('title')}</h1><p className="mt-4 max-w-3xl font-bold">{t('description')}</p></div>
          <div className="grid grid-cols-2 gap-3">
            <div className="border-3 border-black bg-white p-4"><p className="font-mono text-xs font-black uppercase">{t('confidence')}</p><motion.p key={confidence} initial={{ scale: .8 }} animate={{ scale: 1 }} className="text-3xl font-black">{confidence === null ? '—' : `${confidence}%`}</motion.p></div>
            <div className="border-3 border-black bg-white p-4"><p className="font-mono text-xs font-black uppercase">{t('connection')}</p><p className="mt-1 font-black uppercase">{socketStatus}</p></div>
          </div>
        </header>

        <div className="grid gap-7 lg:grid-cols-[minmax(0,1fr)_340px]">
          <section className="overflow-hidden border-4 border-black bg-white shadow-[9px_9px_0_0_#000]">
            <div className="flex flex-wrap items-center justify-between gap-3 border-b-4 border-black bg-blue-100 px-5 py-4">
              <span className="font-mono text-sm font-black uppercase">{t('difficulty', { level: current.difficulty })}</span>
              <span className="inline-flex items-center gap-2 border-2 border-black bg-white px-3 py-2 font-mono text-sm font-black"><Timer className="size-4"/>{timerStarted ? secondsLeft : current.media.timeLimitSeconds}s</span>
            </div>
            <motion.div className={`h-3 border-b-3 border-black ${timerPercent < 25 ? 'bg-red-500' : 'bg-blue-400'}`} animate={{ width: `${timerPercent}%` }} />
            <div className="p-5 sm:p-8">
              <h2 className="text-3xl font-black uppercase">{current.title}</h2>
              {current.description && <p className="mt-3 font-semibold text-zinc-700">{current.description}</p>}
              <div className="mt-6 overflow-hidden border-3 border-black bg-black">
                {current.media.kind === 'audio' ? (
                  <div className="bg-blue-200 p-8"><AudioLines className="mx-auto size-16"/><audio className="mt-6 w-full" controls preload="metadata" onPlay={startTimer} src={current.media.url}>{t('mediaUnsupported')}</audio></div>
                ) : (
                  <video className="aspect-video w-full bg-black" controls preload="metadata" onPlay={startTimer} src={current.media.url}>
                    {current.media.captionsUrl && <track kind="captions" srcLang={locale} src={current.media.captionsUrl} default />}
                    {t('mediaUnsupported')}
                  </video>
                )}
              </div>
              {current.media.transcript && <details className="mt-4 border-2 border-black bg-zinc-100 p-4"><summary className="cursor-pointer font-black uppercase">{t('transcript')}</summary><p className="mt-3 font-semibold">{current.media.transcript}</p></details>}

              <fieldset className="mt-7" disabled={Boolean(result) || verdictMutation.isPending}>
                <legend className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('verdictLegend')}</legend>
                <div className="mt-3 grid grid-cols-2 gap-3">
                  {current.options.map(option => <button type="button" key={option.id} onClick={() => setSelectedOptionId(option.id)} className={`border-3 border-black p-5 text-xl font-black uppercase transition ${selectedOptionId === option.id ? 'bg-blue-300 shadow-[5px_5px_0_0_#000]' : 'bg-white hover:bg-blue-100'}`}>{option.label}</button>)}
                </div>
              </fieldset>

              <fieldset className="mt-7" disabled={Boolean(result) || verdictMutation.isPending}>
                <legend className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('indicatorsLegend')}</legend>
                <div className="mt-3 space-y-3">
                  {current.indicators.map(indicator => {
                    const selected = selectedIndicators.has(indicator.id);
                    return <label key={indicator.id} className={`flex cursor-pointer items-start gap-3 border-2 border-black p-4 font-bold ${selected ? 'bg-amber-200' : 'bg-white'}`}><input type="checkbox" className="mt-1 size-5 accent-black" checked={selected} onChange={() => setSelectedIndicators(previous => { const next = new Set(previous); if (next.has(indicator.id)) next.delete(indicator.id); else next.add(indicator.id); return next; })}/><span className="flex-1">{indicator.label}</span><span title={indicator.tooltip} aria-label={indicator.tooltip} tabIndex={0}><CircleHelp className="size-5"/></span></label>;
                  })}
                </div>
              </fieldset>

              {!result && <button type="button" disabled={!selectedOptionId || !timerStarted || verdictMutation.isPending} onClick={() => verdictMutation.mutate(false)} className="mt-7 inline-flex items-center gap-2 border-3 border-black bg-black px-6 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#60a5fa] disabled:cursor-not-allowed disabled:bg-zinc-400">{verdictMutation.isPending ? t('submitting') : t('submit')}<ArrowRight className="size-5"/></button>}
              {verdictMutation.isError && <p role="alert" className="mt-4 border-3 border-black bg-red-200 p-4 font-bold">{t('submitFailed')}</p>}

              <AnimatePresence>
                {result && <motion.div initial={{ opacity: 0, y: 16 }} animate={{ opacity: 1, y: 0 }} className="mt-8 space-y-5">
                  <div className={`border-3 border-black p-5 ${result.isCorrect ? 'bg-emerald-200' : 'bg-red-200'}`}><div className="flex items-center gap-3">{result.isCorrect ? <Check className="size-8"/> : <X className="size-8"/>}<h3 className="text-2xl font-black uppercase">{result.isCorrect ? t('correct') : t('incorrect')}</h3></div><p className="mt-2 font-bold">{result.deterministicSummary}</p></div>
                  <Breakdown title={t('identified')} items={result.indicatorBreakdown.correctlyIdentified} tone="bg-emerald-100" empty={t('noneIdentified')}/>
                  <Breakdown title={t('missed')} items={result.indicatorBreakdown.missed} tone="bg-amber-100" empty={t('noneMissed')}/>
                  <Breakdown title={t('falsePositives')} items={result.indicatorBreakdown.falsePositives} tone="bg-red-100" empty={t('noneFalsePositives')}/>
                  <div className="border-3 border-black bg-blue-100 p-5"><div className="flex items-center gap-2"><BrainCircuit/><h3 className="font-black uppercase">{t('aiFeedback')}</h3></div><p aria-live="polite" className="mt-3 whitespace-pre-wrap font-semibold">{feedback || (feedbackStreaming ? t('thinking') : result.deterministicSummary)}{feedbackStreaming && <span className="ml-1 animate-pulse">▌</span>}</p></div>
                  <button type="button" onClick={nextChallenge} className="inline-flex items-center gap-2 border-3 border-black bg-black px-6 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#60a5fa]">{attempted.size >= (challengeQuery.data?.challenges.length || 0) ? t('finish') : t('next')}<ArrowRight className="size-5"/></button>
                </motion.div>}
              </AnimatePresence>
            </div>
          </section>

          <aside className="space-y-6">
            <section className="border-3 border-black bg-amber-200 p-5 shadow-[6px_6px_0_0_#000]"><AlertTriangle className="size-7"/><h2 className="mt-3 text-xl font-black uppercase">{t('fieldNote')}</h2><p className="mt-2 font-semibold">{t('fieldNoteBody')}</p></section>
            <section className="border-3 border-black bg-white p-5 shadow-[6px_6px_0_0_#000]">
              <h2 className="text-xl font-black uppercase">{t('personalTitle')}</h2><p className="mt-2 text-sm font-semibold">{t('personalBody')}</p>
              <div className="mt-4 grid gap-3">
                <label className="flex cursor-pointer items-center justify-center gap-2 border-2 border-black bg-blue-200 p-3 font-black uppercase"><ImageIcon className="size-5"/>{t('chooseFile')}<input className="sr-only" type="file" accept="audio/*,image/*" onChange={event => { const file = event.target.files?.[0]; if (file) void analyzePersonalFile(file); event.currentTarget.value = ''; }}/></label>
                {!recording ? <button type="button" onClick={startRecording} className="flex items-center justify-center gap-2 border-2 border-black bg-red-200 p-3 font-black uppercase"><Mic className="size-5"/>{t('recordVoice')}</button> : <button type="button" onClick={() => mediaRecorderRef.current?.stop()} className="flex items-center justify-center gap-2 border-2 border-black bg-red-400 p-3 font-black uppercase"><Square className="size-5"/>{t('stopRecording')}</button>}
              </div>
              <p className="mt-4 text-xs font-bold">{t('privacy')}</p>
              {personalError && <p role="alert" className="mt-3 border-2 border-black bg-red-100 p-3 text-sm font-bold">{personalError}</p>}
              {personalFeedback && <div className="mt-4 border-2 border-black bg-emerald-100 p-3"><p className="text-sm font-bold">{personalFeedback}</p><button type="button" onClick={() => setPersonalFeedback('')} className="mt-3 inline-flex items-center gap-2 text-xs font-black uppercase"><RotateCcw className="size-4"/>{t('reset')}</button></div>}
            </section>
          </aside>
        </div>
      </div>
    </main>
  );
}

function Breakdown({ title, items, tone, empty }: { title: string; items: Array<{ id: string; label: string; explanation: string }>; tone: string; empty: string }) {
  return <div className={`border-3 border-black p-5 ${tone}`}><h3 className="font-black uppercase">{title}</h3>{items.length ? <ul className="mt-3 space-y-3">{items.map(item => <li key={item.id}><p className="font-black">{item.label}</p><p className="text-sm font-semibold">{item.explanation}</p></li>)}</ul> : <p className="mt-2 text-sm font-semibold">{empty}</p>}</div>;
}
