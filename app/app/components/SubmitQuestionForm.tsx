'use client';

import { useState } from 'react';
import { useTranslations } from 'next-intl';
import { AlertTriangle, Check, CheckCircle2, Languages, Send, ShieldCheck } from 'lucide-react';

interface SubmitQuestionFormProps {
  onSuccess?: () => void;
}

interface QuestionFormData {
  language: 'en' | 'pt';
  title: string;
  description: string;
  category: string;
  options: string[];
  correctAnswer: number;
}

const initialForm: QuestionFormData = {
  language: 'en',
  title: '',
  description: '',
  category: '',
  options: ['', '', '', ''],
  correctAnswer: -1,
};

export default function SubmitQuestionForm({ onSuccess }: SubmitQuestionFormProps) {
  const t = useTranslations('submitQuestion');
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [messageType, setMessageType] = useState<'success' | 'error'>('success');
  const [formData, setFormData] = useState<QuestionFormData>(initialForm);

  const categories = ['catfishing', 'cyberbullying', 'deepfakes', 'disinformation'] as const;
  const inputClass = 'mt-2 w-full border-3 border-black bg-white px-4 py-3 font-semibold outline-none transition-shadow placeholder:text-zinc-500 focus:shadow-[4px_4px_0_0_#000]';

  const handleOptionChange = (index: number, value: string) => {
    const options = [...formData.options];
    options[index] = value;
    setFormData({ ...formData, options });
  };

  const handleSubmit = async (event: React.FormEvent) => {
    event.preventDefault();
    setIsSubmitting(true);
    setMessage(null);

    if (!formData.title.trim() || !formData.description.trim() || !formData.category || formData.options.some((option) => !option.trim())) {
      setMessage(t('form.validation.required'));
      setMessageType('error');
      setIsSubmitting(false);
      return;
    }
    if (formData.correctAnswer === -1) {
      setMessage(t('form.validation.selectCorrect'));
      setMessageType('error');
      setIsSubmitting(false);
      return;
    }

    try {
      const response = await fetch('/api/questions', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(formData),
      });
      if (!response.ok) throw new Error('Question submission failed');
      setMessage(t('success'));
      setMessageType('success');
      setFormData(initialForm);
      onSuccess?.();
    } catch (error) {
      console.error('Error submitting question:', error);
      setMessage(t('error'));
      setMessageType('error');
    } finally {
      setIsSubmitting(false);
    }
  };

  return (
    <section className="grid gap-8 lg:grid-cols-[minmax(0,1fr)_300px] lg:items-start">
      <form onSubmit={handleSubmit} className="border-4 border-black bg-white p-5 shadow-[9px_9px_0_0_#000] sm:p-8">
        <div className="flex flex-col gap-4 border-b-4 border-black pb-6 sm:flex-row sm:items-end sm:justify-between">
          <div>
            <p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t('form.eyebrow')}</p>
            <h2 className="mt-2 text-3xl font-black uppercase">{t('form.heading')}</h2>
          </div>
          <span className="self-start border-2 border-black bg-blue-200 px-3 py-2 font-mono text-[10px] font-black uppercase sm:self-auto">{t('form.requiredNote')}</span>
        </div>

        {message && (
          <div role="status" aria-live="polite" className={`mt-6 flex items-start gap-3 border-3 border-black p-4 font-bold ${messageType === 'success' ? 'bg-emerald-200' : 'bg-red-200'}`}>
            {messageType === 'success' ? <CheckCircle2 className="size-6 shrink-0" /> : <AlertTriangle className="size-6 shrink-0" />}
            <span>{message}</span>
          </div>
        )}

        <fieldset className="mt-7">
          <legend className="font-mono text-xs font-black uppercase">01 · {t('language')}</legend>
          <p className="mt-1 text-sm font-semibold text-zinc-700">{t('languageHelp')}</p>
          <div className="mt-3 grid grid-cols-2 gap-3">
            {(['en', 'pt'] as const).map((language) => (
              <label key={language} className={`flex cursor-pointer items-center justify-between border-3 border-black px-4 py-3 font-black uppercase shadow-[3px_3px_0_0_#000] ${formData.language === language ? 'bg-yellow-300' : 'bg-white'}`}>
                <span className="flex items-center gap-2"><Languages className="size-4" />{language === 'en' ? t('languages.en') : t('languages.pt')}</span>
                <input type="radio" name="language" value={language} checked={formData.language === language} onChange={() => setFormData({ ...formData, language })} className="size-4 accent-black" />
              </label>
            ))}
          </div>
        </fieldset>

        <div className="mt-8 grid gap-6">
          <label className="font-mono text-xs font-black uppercase">02 · {t('form.title')}
            <input type="text" maxLength={140} value={formData.title} onChange={(event) => setFormData({ ...formData, title: event.target.value })} placeholder={t('form.titlePlaceholder')} className={inputClass} required />
            <span className="mt-1 block text-right text-[10px] text-zinc-600">{formData.title.length}/140</span>
          </label>
          <label className="font-mono text-xs font-black uppercase">03 · {t('form.description')}
            <textarea value={formData.description} maxLength={800} onChange={(event) => setFormData({ ...formData, description: event.target.value })} rows={5} placeholder={t('form.descriptionPlaceholder')} className={inputClass} required />
            <span className="mt-1 block text-right text-[10px] text-zinc-600">{formData.description.length}/800</span>
          </label>
          <label className="font-mono text-xs font-black uppercase">04 · {t('form.category')}
            <select value={formData.category} onChange={(event) => setFormData({ ...formData, category: event.target.value })} className={inputClass} required>
              <option value="">{t('form.categoryPlaceholder')}</option>
              {categories.map((category) => <option key={category} value={category}>{t(`form.categories.${category}`)}</option>)}
            </select>
          </label>
        </div>

        <fieldset className="mt-8 border-4 border-black bg-blue-100 p-4 sm:p-5">
          <legend className="border-2 border-black bg-black px-3 py-2 font-mono text-xs font-black uppercase text-white">05 · {t('form.options')}</legend>
          <p className="mt-1 text-sm font-semibold">{t('form.correctAnswerHelp')}</p>
          <div className="mt-5 grid gap-3">
            {formData.options.map((option, index) => {
              const isCorrect = formData.correctAnswer === index;
              return (
                <label key={index} className={`grid cursor-pointer grid-cols-[44px_1fr] border-3 border-black ${isCorrect ? 'bg-emerald-200 shadow-[4px_4px_0_0_#000]' : 'bg-white'}`}>
                  <span className={`grid place-items-center border-r-3 border-black ${isCorrect ? 'bg-emerald-400' : 'bg-yellow-200'}`}>
                    <input type="radio" name="correctAnswer" checked={isCorrect} onChange={() => setFormData({ ...formData, correctAnswer: index })} className="sr-only" />
                    {isCorrect ? <Check className="size-6 stroke-[4]" /> : <span className="font-mono text-sm font-black">{String.fromCharCode(65 + index)}</span>}
                  </span>
                  <span className="p-3">
                    <span className="font-mono text-[10px] font-black uppercase">{t('form.option')} {index + 1}{isCorrect ? ` · ${t('form.correctAnswer')}` : ''}</span>
                    <input type="text" value={option} maxLength={240} onChange={(event) => handleOptionChange(index, event.target.value)} placeholder={t('form.optionPlaceholder', { number: index + 1 })} className="mt-1 w-full border-0 bg-transparent py-1 font-semibold outline-none placeholder:text-zinc-500" required />
                  </span>
                </label>
              );
            })}
          </div>
        </fieldset>

        <button type="submit" disabled={isSubmitting} className="mt-7 inline-flex w-full items-center justify-center gap-3 border-4 border-black bg-black px-6 py-4 text-lg font-black uppercase text-white shadow-[6px_6px_0_0_#facc15] transition-transform hover:translate-x-1 hover:translate-y-1 hover:shadow-[3px_3px_0_0_#facc15] disabled:cursor-not-allowed disabled:opacity-50">
          <Send className="size-5" />{isSubmitting ? t('form.submitting') : t('form.submit')}
        </button>
      </form>

      <aside className="border-4 border-black bg-emerald-300 p-5 shadow-[7px_7px_0_0_#000] lg:sticky lg:top-28">
        <ShieldCheck className="size-9" />
        <h2 className="mt-5 text-xl font-black uppercase">{t('tips.title')}</h2>
        <ul className="mt-4 space-y-4 text-sm font-semibold">
          {[1, 2, 3].map((number) => <li key={number} className="flex gap-3"><span className="font-mono font-black">0{number}</span><span>{t(`tips.item${number}`)}</span></li>)}
        </ul>
      </aside>
    </section>
  );
}
