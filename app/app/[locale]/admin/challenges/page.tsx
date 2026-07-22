'use client';

import { useState } from 'react';
import { useFieldArray, useForm } from 'react-hook-form';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { Check, Eye, FilePlus2, Pencil, Plus, Save, Trash2, X } from 'lucide-react';
import { useTranslations } from 'next-intl';
import { adminFetch, AdminCategory, AdminChallenge } from '../../../../lib/admin';

interface CategoryForm { name: string; slug: string; description: string }
interface ChallengeForm {
  category_id: string;
  difficulty: number;
  order_index: number;
  is_published: boolean;
  en: { title: string; description: string };
  pt: { title: string; description: string };
  options: Array<{ is_correct: boolean; translations: { en: string; pt: string } }>;
}

const emptyChallenge: ChallengeForm = {
  category_id: '', difficulty: 1, order_index: 0, is_published: false,
  en: { title: '', description: '' }, pt: { title: '', description: '' },
  options: [
    { is_correct: true, translations: { en: '', pt: '' } },
    { is_correct: false, translations: { en: '', pt: '' } },
  ],
};

export default function AdminChallengesPage() {
  const t = useTranslations('adminStudio');
  const queryClient = useQueryClient();
  const [editingChallenge, setEditingChallenge] = useState<string | null>(null);
  const [editingCategory, setEditingCategory] = useState<string | null>(null);
  const [status, setStatus] = useState<'all' | 'draft' | 'published'>('all');
  const [previewLocale, setPreviewLocale] = useState<'en' | 'pt'>('en');
  const categories = useQuery({ queryKey: ['admin', 'categories'], queryFn: () => adminFetch<{ categories: AdminCategory[] }>('/api/admin/categories') });
  const challenges = useQuery({
    queryKey: ['admin', 'challenges', status],
    queryFn: () => adminFetch<{ challenges: AdminChallenge[] }>(`/api/admin/challenges${status === 'all' ? '' : `?status=${status}`}`),
  });
  const categoryForm = useForm<CategoryForm>({ defaultValues: { name: '', slug: '', description: '' } });
  const challengeForm = useForm<ChallengeForm>({ defaultValues: emptyChallenge });
  const options = useFieldArray({ control: challengeForm.control, name: 'options' });
  const watched = challengeForm.watch();

  const refreshContent = () => Promise.all([
    queryClient.invalidateQueries({ queryKey: ['admin', 'categories'] }),
    queryClient.invalidateQueries({ queryKey: ['admin', 'challenges'] }),
    queryClient.invalidateQueries({ queryKey: ['admin', 'overview'] }),
  ]);

  const saveCategory = useMutation({
    mutationFn: (value: CategoryForm) => adminFetch(editingCategory ? `/api/admin/categories/${editingCategory}` : '/api/admin/categories', { method: editingCategory ? 'PUT' : 'POST', body: JSON.stringify(value) }),
    onSuccess: () => { categoryForm.reset(); setEditingCategory(null); void refreshContent(); },
  });
  const deleteCategory = useMutation({ mutationFn: (id: string) => adminFetch(`/api/admin/categories/${id}`, { method: 'DELETE' }), onSuccess: refreshContent });
  const saveChallenge = useMutation({
    mutationFn: (value: ChallengeForm) => adminFetch(editingChallenge ? `/api/admin/challenges/${editingChallenge}` : '/api/admin/challenges', { method: editingChallenge ? 'PUT' : 'POST', body: JSON.stringify({ ...value, difficulty: Number(value.difficulty), order_index: Number(value.order_index) }) }),
    onSuccess: () => { challengeForm.reset(emptyChallenge); setEditingChallenge(null); void refreshContent(); },
  });
  const deleteChallenge = useMutation({ mutationFn: (id: string) => adminFetch(`/api/admin/challenges/${id}`, { method: 'DELETE' }), onSuccess: refreshContent });

  function editCategory(category: AdminCategory) {
    setEditingCategory(category.id);
    categoryForm.reset({ name: category.name, slug: category.slug, description: category.description || '' });
  }

  function editChallenge(challenge: AdminChallenge) {
    setEditingChallenge(challenge.id);
    challengeForm.reset({
      category_id: challenge.category_id, difficulty: challenge.difficulty, order_index: challenge.order_index,
      is_published: challenge.is_published,
      en: { title: challenge.translations.en?.title || '', description: challenge.translations.en?.description || '' },
      pt: { title: challenge.translations.pt?.title || '', description: challenge.translations.pt?.description || '' },
      options: challenge.options.map((option) => ({ is_correct: option.is_correct, translations: option.translations })),
    });
    window.scrollTo({ top: 0, behavior: 'smooth' });
  }

  const input = 'w-full border-3 border-black bg-white px-3 py-2 font-semibold outline-none focus:shadow-[3px_3px_0_0_#000]';
  const error = saveCategory.error || deleteCategory.error || saveChallenge.error || deleteChallenge.error || categories.error || challenges.error;

  return (
    <main className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
      <p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('eyebrow')}</p>
      <h1 className="mt-2 text-4xl font-black uppercase">{t('content.title')}</h1>
      <p className="mt-3 max-w-3xl font-semibold">{t('content.description')}</p>
      {error && <div role="alert" className="mt-6 border-3 border-black bg-red-200 p-4 font-bold">{error.message}</div>}

      <section className="mt-8 grid gap-8 xl:grid-cols-[1fr_1fr]">
        <form onSubmit={challengeForm.handleSubmit((value) => saveChallenge.mutate(value))} className="border-4 border-black bg-blue-200 p-5 shadow-[8px_8px_0_0_#000]">
          <div className="flex items-center justify-between"><h2 className="text-2xl font-black uppercase">{editingChallenge ? t('content.editChallenge') : t('content.newChallenge')}</h2>{editingChallenge && <button type="button" onClick={() => { setEditingChallenge(null); challengeForm.reset(emptyChallenge); }} aria-label={t('cancel')}><X /></button>}</div>
          <div className="mt-5 grid gap-4 sm:grid-cols-3">
            <label className="font-mono text-xs font-black uppercase">{t('content.category')}<select {...challengeForm.register('category_id', { required: true })} className={`${input} mt-1`}><option value="">—</option>{categories.data?.categories.map((category) => <option key={category.id} value={category.id}>{category.name}</option>)}</select></label>
            <label className="font-mono text-xs font-black uppercase">{t('content.difficulty')}<input type="number" min={1} max={5} {...challengeForm.register('difficulty', { valueAsNumber: true, min: 1, max: 5 })} className={`${input} mt-1`} /></label>
            <label className="font-mono text-xs font-black uppercase">{t('content.order')}<input type="number" min={0} {...challengeForm.register('order_index', { valueAsNumber: true, min: 0 })} className={`${input} mt-1`} /></label>
          </div>
          {(['en', 'pt'] as const).map((locale) => <fieldset key={locale} className="mt-5 border-3 border-black bg-white p-4"><legend className="border-2 border-black bg-yellow-300 px-2 font-mono text-xs font-black uppercase">{locale}</legend><label className="font-mono text-xs font-black uppercase">{t('content.titleLabel')}<input {...challengeForm.register(`${locale}.title`, { required: true })} className={`${input} mt-1`} /></label><label className="mt-3 block font-mono text-xs font-black uppercase">{t('content.descriptionLabel')}<textarea rows={3} {...challengeForm.register(`${locale}.description`)} className={`${input} mt-1`} /></label></fieldset>)}
          <div className="mt-5 flex items-center justify-between"><h3 className="font-black uppercase">{t('content.options')}</h3><button type="button" onClick={() => options.append({ is_correct: false, translations: { en: '', pt: '' } })} className="inline-flex items-center gap-1 border-2 border-black bg-white px-3 py-1 font-mono text-xs font-black uppercase"><Plus className="size-4"/>{t('add')}</button></div>
          <div className="mt-3 space-y-3">{options.fields.map((field, index) => <div key={field.id} className="grid gap-2 border-3 border-black bg-white p-3 sm:grid-cols-[auto_1fr_1fr_auto]"><label className="flex items-center gap-2 font-mono text-xs font-black uppercase"><input type="radio" checked={watched.options?.[index]?.is_correct || false} onChange={() => watched.options.forEach((_, optionIndex) => challengeForm.setValue(`options.${optionIndex}.is_correct`, optionIndex === index))}/><Check className="size-4"/></label><input placeholder="EN" {...challengeForm.register(`options.${index}.translations.en`, { required: true })} className={input}/><input placeholder="PT" {...challengeForm.register(`options.${index}.translations.pt`, { required: true })} className={input}/><button type="button" disabled={options.fields.length <= 2} onClick={() => options.remove(index)} aria-label={t('delete')} className="border-2 border-black bg-red-200 p-2 disabled:opacity-30"><Trash2 className="size-4"/></button></div>)}</div>
          <label className="mt-5 flex items-center gap-3 border-3 border-black bg-emerald-200 p-3 font-mono text-xs font-black uppercase"><input type="checkbox" {...challengeForm.register('is_published')} />{t('content.publish')}</label>
          <button disabled={saveChallenge.isPending} className="mt-5 inline-flex items-center gap-2 border-3 border-black bg-black px-5 py-3 font-black uppercase text-white shadow-[4px_4px_0_0_#facc15] disabled:opacity-50"><Save className="size-5"/>{t('save')}</button>
        </form>

        <aside className="border-4 border-black bg-white p-5 shadow-[8px_8px_0_0_#f59e0b]">
          <div className="flex items-center justify-between"><h2 className="inline-flex items-center gap-2 text-2xl font-black uppercase"><Eye/>{t('content.preview')}</h2><div className="flex border-2 border-black">{(['en','pt'] as const).map((locale) => <button key={locale} onClick={() => setPreviewLocale(locale)} className={`px-3 py-1 font-mono text-xs font-black uppercase ${previewLocale === locale ? 'bg-black text-white' : 'bg-white'}`}>{locale}</button>)}</div></div>
          <div className="mt-6 border-4 border-black bg-[#f6f0df] p-5 shadow-[5px_5px_0_0_#000]"><span className="border-2 border-black bg-yellow-300 px-2 py-1 font-mono text-[10px] font-black uppercase">{watched.is_published ? t('published') : t('draft')}</span><h3 className="mt-5 text-2xl font-black">{watched[previewLocale]?.title || t('content.previewPlaceholder')}</h3><p className="mt-2 font-semibold">{watched[previewLocale]?.description}</p><div className="mt-5 space-y-2">{watched.options?.map((option, index) => <div key={index} className={`border-3 border-black p-3 font-bold ${option.is_correct ? 'bg-emerald-200' : 'bg-white'}`}>{option.translations?.[previewLocale] || `${t('content.option')} ${index + 1}`}</div>)}</div></div>
        </aside>
      </section>

      <section className="mt-12 grid gap-8 xl:grid-cols-[360px_1fr]">
        <div><form onSubmit={categoryForm.handleSubmit((value) => saveCategory.mutate(value))} className="border-4 border-black bg-violet-200 p-5 shadow-[6px_6px_0_0_#000]"><div className="flex items-center justify-between"><h2 className="text-xl font-black uppercase">{editingCategory ? t('content.editCategory') : t('content.newCategory')}</h2>{editingCategory && <button type="button" onClick={() => { setEditingCategory(null); categoryForm.reset(); }}><X/></button>}</div><input placeholder={t('content.name')} {...categoryForm.register('name',{required:true})} className={`${input} mt-4`}/><input placeholder={t('content.slug')} {...categoryForm.register('slug',{required:true,pattern:/^[a-z0-9-]+$/})} className={`${input} mt-3`}/><textarea placeholder={t('content.descriptionLabel')} {...categoryForm.register('description')} className={`${input} mt-3`}/><button className="mt-3 inline-flex items-center gap-2 border-3 border-black bg-white px-4 py-2 font-black uppercase shadow-[3px_3px_0_0_#000]"><Save className="size-4"/>{t('save')}</button></form><div className="mt-5 space-y-3">{categories.data?.categories.map((category) => <article key={category.id} className="border-3 border-black bg-white p-3"><div className="flex justify-between gap-2"><div><div className="font-black uppercase">{category.name}</div><div className="font-mono text-xs">{category.slug}</div></div><div className="flex gap-2"><button onClick={() => editCategory(category)} aria-label={t('edit')}><Pencil className="size-4"/></button><button onClick={() => { if (confirm(t('content.deleteCategoryWarning'))) deleteCategory.mutate(category.id); }} aria-label={t('delete')}><Trash2 className="size-4"/></button></div></div></article>)}</div></div>
        <div><div className="flex flex-wrap items-end justify-between gap-4"><h2 className="text-2xl font-black uppercase">{t('content.library')}</h2><div className="flex border-3 border-black bg-white">{(['all','draft','published'] as const).map((value) => <button key={value} onClick={() => setStatus(value)} className={`px-3 py-2 font-mono text-xs font-black uppercase ${status===value?'bg-black text-white':''}`}>{t(value)}</button>)}</div></div><div className="mt-5 grid gap-4 md:grid-cols-2">{challenges.data?.challenges.map((challenge) => <article key={challenge.id} className="border-4 border-black bg-white p-5 shadow-[5px_5px_0_0_#000]"><div className="flex justify-between gap-3"><div><span className={`border-2 border-black px-2 py-1 font-mono text-[10px] font-black uppercase ${challenge.is_published?'bg-emerald-200':'bg-blue-200'}`}>{challenge.is_published?t('published'):t('draft')}</span><h3 className="mt-3 text-xl font-black">{challenge.translations.en?.title}</h3><p className="mt-1 text-sm font-semibold">{challenge.translations.pt?.title}</p></div><div className="flex gap-2"><button onClick={() => editChallenge(challenge)} aria-label={t('edit')}><Pencil/></button><button onClick={() => { if(confirm(t('content.deleteChallengeWarning'))) deleteChallenge.mutate(challenge.id); }} aria-label={t('delete')}><Trash2/></button></div></div><div className="mt-4 font-mono text-[10px] font-black uppercase">{t('content.difficulty')} {challenge.difficulty}/5 · {challenge.options.length} {t('content.options')}</div></article>)}{!challenges.isLoading && challenges.data?.challenges.length===0 && <div className="border-3 border-black bg-white p-6 font-bold">{t('empty')}</div>}</div></div>
      </section>
    </main>
  );
}
