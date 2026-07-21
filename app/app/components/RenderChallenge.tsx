'use client';

import React from 'react';
import { useParams } from 'next/navigation';
import { useSession } from 'next-auth/react';
import { useTranslations } from 'next-intl';
import { ArrowRight, Check, Lightbulb, X } from 'lucide-react';
import { Challenge } from '@lib/types';
import { useChallenges } from '@lib/hooks/useChallenges';
import { AIFeedback } from './AIFeedback';
import { useProgressPersistence, useProgressBroadcast } from '@lib/hooks/useProgressPersistence';
import { useRealtimeProgress, useRealtimeBroadcast } from '@lib/hooks/useRealtimeProgress';
import { useAutoMigration } from '@lib/hooks/useProgressMigration';

interface ChallengeListProps {
  challenges: Challenge[];
  userId?: string;
  categorySlug: 'deepfakes' | 'disinformation' | 'cyberbullying' | 'catfishing';
  onComplete?: () => void;
}

const accents = {
  deepfakes: 'bg-blue-300',
  disinformation: 'bg-amber-300',
  cyberbullying: 'bg-red-300',
  catfishing: 'bg-emerald-300',
};

export const RenderChallenge: React.FC<ChallengeListProps> = ({ challenges, userId, categorySlug, onComplete }) => {
  const params = useParams();
  const locale = (params?.locale as string) || 'en';
  const { data: session } = useSession();
  const t = useTranslations('challengeHub');
  const accent = accents[categorySlug];
  const { submitProgress, isAuthenticated } = useProgressPersistence();
  useRealtimeProgress();
  useRealtimeBroadcast();
  useProgressBroadcast();
  const { triggerAutoMigration } = useAutoMigration();
  const [submissionFailed, setSubmissionFailed] = React.useState(false);

  React.useEffect(() => {
    if (session?.user?.id && !isAuthenticated) triggerAutoMigration(session.user.id);
  }, [session?.user?.id, isAuthenticated, triggerAutoMigration]);

  const {
    currentChallenge, progress, selectedOption, isAnswered, isCorrect, loading,
    isLastChallenge, handleOptionSelect, handleSubmit: originalHandleSubmit, handleNext,
  } = useChallenges({ challenges, userId, onComplete });

  const handleSubmit = async () => {
    if (!selectedOption || !currentChallenge) return;
    setSubmissionFailed(false);
    try {
      await submitProgress.mutateAsync({ challengeId: currentChallenge.id, optionId: selectedOption, isCompleted: true });
      await originalHandleSubmit();
    } catch (error) {
      console.error('Online progress submission failed:', error);
      setSubmissionFailed(true);
    }
  };

  const selectedOptionObject = currentChallenge?.options?.find(option => option.id === selectedOption) || null;
  const correctOptionObject = currentChallenge?.options?.find(option => option.is_correct) || null;

  if (!currentChallenge) return <div className="border-3 border-black bg-white p-8 font-bold shadow-[6px_6px_0_0_#000]">{t('emptyDescription')}</div>;

  return (
    <div className="grid gap-7 lg:grid-cols-[minmax(0,1fr)_300px]">
      <main>
        <div className="overflow-hidden border-4 border-black bg-white shadow-[9px_9px_0_0_#000]">
          <div className={`${accent} flex items-center justify-between border-b-4 border-black px-5 py-4 sm:px-7`}>
            <span className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('activeCase')}</span>
            <span className="border-2 border-black bg-white px-3 py-1 font-mono text-xs font-black">{String(progress.current).padStart(2, '0')} / {String(progress.total).padStart(2, '0')}</span>
          </div>
          <div className="p-5 sm:p-8">
            <h1 className="text-3xl font-black uppercase leading-tight sm:text-4xl">{currentChallenge.i18n?.[locale]?.title || currentChallenge.title}</h1>
            {(currentChallenge.i18n?.[locale]?.description || currentChallenge.description) && <p className="mt-4 max-w-3xl text-lg font-semibold leading-relaxed text-zinc-700">{currentChallenge.i18n?.[locale]?.description || currentChallenge.description}</p>}

            <fieldset className="mt-8 space-y-3" disabled={isAnswered}>
              <legend className="mb-4 font-mono text-xs font-black uppercase tracking-[.18em]">{t('chooseResponse')}</legend>
              {currentChallenge.options?.map((option, index) => {
                const selected = selectedOption === option.id;
                const correct = isAnswered && option.is_correct;
                const incorrectSelection = isAnswered && selected && !option.is_correct;
                return <button type="button" key={option.id} onClick={() => handleOptionSelect(option.id)} className={`flex w-full items-start gap-4 border-3 border-black p-4 text-left font-bold transition sm:p-5 ${correct ? 'bg-emerald-200 shadow-[4px_4px_0_0_#000]' : incorrectSelection ? 'bg-red-200 shadow-[4px_4px_0_0_#000]' : selected ? `${accent} shadow-[4px_4px_0_0_#000]` : 'bg-white hover:bg-zinc-100'}`}>
                  <span className={`grid size-9 shrink-0 place-items-center border-2 border-black font-mono font-black ${selected || correct ? 'bg-black text-white' : 'bg-[#f7f5ef]'}`}>{correct ? <Check className="size-5" /> : incorrectSelection ? <X className="size-5" /> : String.fromCharCode(65 + index)}</span>
                  <span className="pt-1 leading-relaxed">{option.i18n?.[locale]?.content || option.content}</span>
                </button>;
              })}
            </fieldset>

            {isAnswered && <div className={`mt-7 border-3 border-black p-5 ${isCorrect ? 'bg-emerald-200' : 'bg-red-200'}`}><div className="flex items-center gap-3"><span className="grid size-9 place-items-center border-2 border-black bg-white">{isCorrect ? <Check /> : <X />}</span><p className="text-xl font-black uppercase">{isCorrect ? t('correctTitle') : t('incorrectTitle')}</p></div><p className="mt-3 font-semibold">{isCorrect ? t('correctDescription') : t('incorrectDescription')}</p></div>}

            {submissionFailed && <p role="alert" className="mt-7 border-3 border-black bg-red-200 p-4 font-bold">{t('submissionFailed')}</p>}

            <div className="mt-8 flex justify-end">
              {!isAnswered ? <button onClick={handleSubmit} disabled={!selectedOption || loading} className={`inline-flex items-center gap-2 border-3 border-black px-6 py-4 font-black uppercase shadow-[5px_5px_0_0_#000] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none disabled:cursor-not-allowed disabled:bg-zinc-300 disabled:text-zinc-500 ${selectedOption ? accent : 'bg-zinc-300'}`}>{loading ? t('submitting') : t('submitAnswer')} <ArrowRight className="size-5" /></button> : <button onClick={handleNext} className="inline-flex items-center gap-2 border-3 border-black bg-black px-6 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#999] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none">{isLastChallenge ? t('returnToCases') : t('nextCase')} <ArrowRight className="size-5" /></button>}
            </div>
          </div>
        </div>

        {isAnswered && selectedOptionObject && correctOptionObject && <div className="mt-8"><AIFeedback challenge={currentChallenge} selectedOption={selectedOptionObject} correctOption={correctOptionObject} isAnswered={isAnswered} /></div>}
      </main>

      <aside className="space-y-5">
        <div className="border-3 border-black bg-white p-5 shadow-[6px_6px_0_0_#000]">
          <p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('caseProgress')}</p>
          <div className="mt-4 h-5 border-2 border-black bg-[#f7f5ef]"><div className={`${accent} h-full border-r-2 border-black`} style={{ width: `${progress.percentage}%` }} /></div>
          <p className="mt-3 text-sm font-black uppercase">{t('caseOf', { current: progress.current, total: progress.total })}</p>
        </div>
        <div className={`${accent} border-3 border-black p-5 shadow-[6px_6px_0_0_#000]`}>
          <Lightbulb className="size-7" />
          <h2 className="mt-4 text-xl font-black uppercase">{t('fieldNote')}</h2>
          <p className="mt-2 font-semibold leading-relaxed">{t(`categories.${categorySlug}.tip`)}</p>
        </div>
      </aside>
    </div>
  );
};
