'use client';

import { useEffect, useState } from 'react';
import { useForm } from 'react-hook-form';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { CheckCircle2, Languages, ShieldX, X } from 'lucide-react';
import { useTranslations } from 'next-intl';
import { adminFetch, AdminCategory, PendingQuestion } from '../../../../lib/admin';

interface ApprovalForm {
  translatedTitleEn: string;
  translatedTitlePt: string;
  translatedDescriptionEn: string;
  translatedDescriptionPt: string;
  translatedOptions: { en: string[]; pt: string[] };
  difficulty: number;
  categoryId: string;
}

export default function AdminQuestionsPage() {
  const t = useTranslations('adminStudio');
  const queryClient = useQueryClient();
  const [status, setStatus] = useState<'pending' | 'rejected'>('pending');
  const [selected, setSelected] = useState<PendingQuestion | null>(null);
  const questions = useQuery({ queryKey: ['admin','questions',status], queryFn: () => adminFetch<{questions:PendingQuestion[]}>(`/api/admin/questions?status=${status}`) });
  const categories = useQuery({ queryKey: ['admin','categories'], queryFn: () => adminFetch<{categories:AdminCategory[]}>('/api/admin/categories') });
  const form = useForm<ApprovalForm>();

  useEffect(() => {
    if (!selected) return;
    const count = selected.options.length;
    form.reset({
      translatedTitleEn: selected.submitted_language === 'en' ? selected.title : '',
      translatedTitlePt: selected.submitted_language === 'pt' ? selected.title : '',
      translatedDescriptionEn: selected.submitted_language === 'en' ? selected.description || '' : '',
      translatedDescriptionPt: selected.submitted_language === 'pt' ? selected.description || '' : '',
      translatedOptions: {
        en: selected.submitted_language === 'en' ? selected.options.map((option) => option.content) : Array(count).fill(''),
        pt: selected.submitted_language === 'pt' ? selected.options.map((option) => option.content) : Array(count).fill(''),
      }, difficulty: 1, categoryId: selected.assigned_category_id || '',
    });
  }, [form, selected]);

  const refresh = () => Promise.all([queryClient.invalidateQueries({queryKey:['admin','questions']}),queryClient.invalidateQueries({queryKey:['admin','overview']})]);
  const approve = useMutation({ mutationFn: (value: ApprovalForm) => adminFetch(`/api/admin/questions/${selected?.id}/approve`,{method:'POST',body:JSON.stringify(value)}), onSuccess:()=>{setSelected(null);void refresh();} });
  const reject = useMutation({ mutationFn:(id:string)=>adminFetch(`/api/admin/questions/${id}/reject`,{method:'POST'}),onSuccess:refresh });
  const input='w-full border-3 border-black bg-white px-3 py-2 font-semibold outline-none focus:shadow-[3px_3px_0_0_#000]';
  const error=questions.error||approve.error||reject.error;

  return <main className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
    <p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('eyebrow')}</p><h1 className="mt-2 text-4xl font-black uppercase">{t('questions.title')}</h1><p className="mt-3 font-semibold">{t('questions.description')}</p>
    <div className="mt-6 inline-flex border-3 border-black bg-white">{(['pending','rejected'] as const).map((value)=><button key={value} onClick={()=>setStatus(value)} className={`px-4 py-2 font-mono text-xs font-black uppercase ${status===value?'bg-black text-white':''}`}>{t(value)}</button>)}</div>
    {error&&<div role="alert" className="mt-5 border-3 border-black bg-red-200 p-4 font-bold">{error.message}</div>}
    <section className="mt-8 grid gap-5 lg:grid-cols-2">{questions.data?.questions.map((question)=><article key={question.id} className="border-4 border-black bg-white p-5 shadow-[6px_6px_0_0_#000]"><div className="flex justify-between gap-3"><span className="border-2 border-black bg-yellow-300 px-2 py-1 font-mono text-[10px] font-black uppercase">{question.submitted_language}</span><span className="font-mono text-[10px] font-black">{new Date(question.submitted_at).toLocaleDateString()}</span></div><h2 className="mt-4 text-xl font-black">{question.title}</h2><p className="mt-2 font-semibold">{question.description}</p><ul className="mt-4 space-y-2">{question.options.map((option,index)=><li key={index} className={`border-2 border-black p-2 text-sm font-bold ${option.is_correct?'bg-emerald-200':'bg-gray-50'}`}>{option.content}</li>)}</ul><div className="mt-4 font-mono text-[10px] font-black uppercase">{question.submitted_by_user.email||t('questions.anonymous')} · {question.assigned_category.name||t('questions.noCategory')}</div>{status==='pending'&&<div className="mt-5 flex gap-3"><button onClick={()=>setSelected(question)} className="inline-flex items-center gap-2 border-3 border-black bg-emerald-300 px-4 py-2 font-black uppercase shadow-[3px_3px_0_0_#000]"><Languages className="size-4"/>{t('questions.review')}</button><button onClick={()=>{if(confirm(t('questions.rejectWarning')))reject.mutate(question.id)}} className="inline-flex items-center gap-2 border-3 border-black bg-red-200 px-4 py-2 font-black uppercase"><ShieldX className="size-4"/>{t('questions.reject')}</button></div>}</article>)}{!questions.isLoading&&questions.data?.questions.length===0&&<div className="border-3 border-black bg-white p-8 font-bold">{t('empty')}</div>}</section>
    {selected&&<div className="fixed inset-0 z-50 overflow-y-auto bg-black/60 p-4"><form onSubmit={form.handleSubmit((value)=>approve.mutate(value))} className="mx-auto my-8 max-w-4xl border-4 border-black bg-[#f6f0df] p-6 shadow-[10px_10px_0_0_#facc15]"><div className="flex justify-between"><div><p className="font-mono text-xs font-black uppercase">{t('questions.review')}</p><h2 className="mt-1 text-2xl font-black">{selected.title}</h2></div><button type="button" onClick={()=>setSelected(null)} aria-label={t('cancel')}><X/></button></div><div className="mt-6 grid gap-5 md:grid-cols-2">{(['En','Pt'] as const).map((suffix)=><fieldset key={suffix} className="border-3 border-black bg-white p-4"><legend className="border-2 border-black bg-yellow-300 px-2 font-mono text-xs font-black">{suffix.toUpperCase()}</legend><input placeholder={t('content.titleLabel')} {...form.register(`translatedTitle${suffix}`,{required:true})} className={input}/><textarea rows={3} placeholder={t('content.descriptionLabel')} {...form.register(`translatedDescription${suffix}`)} className={`${input} mt-3`}/>{selected.options.map((_,index)=><input key={index} placeholder={`${t('content.option')} ${index+1}`} {...form.register(`translatedOptions.${suffix.toLowerCase() as 'en'|'pt'}.${index}`,{required:true})} className={`${input} mt-3`}/>)}</fieldset>)}</div><div className="mt-5 grid gap-4 sm:grid-cols-2"><label className="font-mono text-xs font-black uppercase">{t('content.category')}<select {...form.register('categoryId',{required:true})} className={`${input} mt-1`}><option value="">—</option>{categories.data?.categories.map((category)=><option value={category.id} key={category.id}>{category.name}</option>)}</select></label><label className="font-mono text-xs font-black uppercase">{t('content.difficulty')}<input type="number" min={1} max={5} {...form.register('difficulty',{valueAsNumber:true,min:1,max:5})} className={`${input} mt-1`}/></label></div><button disabled={approve.isPending} className="mt-6 inline-flex items-center gap-2 border-3 border-black bg-black px-5 py-3 font-black uppercase text-white shadow-[4px_4px_0_0_#22c55e]"><CheckCircle2/>{t('questions.approve')}</button></form></div>}
  </main>;
}
