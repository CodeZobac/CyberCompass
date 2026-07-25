'use client';

import { FormEvent, useState } from 'react';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { CloudUpload, FileCheck2, Plus, Send } from 'lucide-react';
import { useTranslations } from 'next-intl';
import { adminFetch } from '../../../../lib/admin';

type Pack = {
  id: string;
  name: string;
  status: string;
  caseCount: number;
  readyVariantCount: number;
};

type CreatedCase = { challengeId: string };
type UploadTicket = { assetId: string; uploadUrl: string; contentType: string };

const input = 'mt-1 w-full border-3 border-black bg-white px-3 py-2 font-semibold outline-none focus:shadow-[3px_3px_0_0_#000]';

async function uploadVariant(challengeId: string, locale: 'en' | 'pt', file: File) {
  const ticket = await adminFetch<UploadTicket>('/api/admin/deepfake-packs/uploads', {
    method: 'POST',
    body: JSON.stringify({
      challengeId,
      locale,
      originalFilename: file.name,
      mimeType: file.type,
      sizeBytes: file.size,
    }),
  });
  const upload = await fetch(ticket.uploadUrl, {
    method: 'PUT',
    headers: { 'Content-Type': ticket.contentType },
    body: file,
  });
  if (!upload.ok) throw new Error(`Cloud upload failed (${upload.status})`);
  await adminFetch('/api/admin/deepfake-packs/uploads/finalize', {
    method: 'POST',
    body: JSON.stringify({ assetId: ticket.assetId, challengeId, locale }),
  });
}

export default function AdminDeepfakePacksPage() {
  const t = useTranslations('adminStudio.deepfakes');
  const queryClient = useQueryClient();
  const packs = useQuery({
    queryKey: ['admin', 'deepfake-packs'],
    queryFn: () => adminFetch<Pack[]>('/api/admin/deepfake-packs'),
  });
  const [packName, setPackName] = useState('');
  const [activePackId, setActivePackId] = useState('');
  const [createdCase, setCreatedCase] = useState<CreatedCase | null>(null);
  const [mediaKind, setMediaKind] = useState<'audio' | 'video'>('audio');
  const [sourceKind, setSourceKind] = useState<'authentic' | 'externally_generated'>('authentic');
  const [uploading, setUploading] = useState(false);
  const [uploadError, setUploadError] = useState('');

  const refresh = () => queryClient.invalidateQueries({ queryKey: ['admin', 'deepfake-packs'] });
  const createPack = useMutation({
    mutationFn: () => adminFetch<Pack>('/api/admin/deepfake-packs', {
      method: 'POST',
      body: JSON.stringify({ name: packName }),
    }),
    onSuccess: pack => {
      setPackName('');
      setActivePackId(pack.id);
      void refresh();
    },
  });
  const createCase = useMutation({
    mutationFn: (body: unknown) => adminFetch<CreatedCase>('/api/admin/deepfake-packs/cases', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
    onSuccess: value => {
      setCreatedCase(value);
      void refresh();
    },
  });
  const publish = useMutation({
    mutationFn: (packId: string) => adminFetch(`/api/admin/deepfake-packs/${packId}/publish`, { method: 'POST' }),
    onSuccess: refresh,
  });

  function submitCase(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const localized = (locale: 'en' | 'pt') => ({
      title: String(data.get(`${locale}Title`) || ''),
      description: String(data.get(`${locale}Description`) || ''),
      transcript: String(data.get(`${locale}Transcript`) || ''),
    });
    const indicator = (number: number) => ({
      supportsVerdict: String(data.get('correctVerdict')),
      isPresent: true,
      en: {
        label: String(data.get(`indicator${number}En`) || ''),
        tooltip: String(data.get(`indicator${number}En`) || ''),
        explanation: String(data.get(`indicator${number}En`) || ''),
      },
      pt: {
        label: String(data.get(`indicator${number}Pt`) || ''),
        tooltip: String(data.get(`indicator${number}Pt`) || ''),
        explanation: String(data.get(`indicator${number}Pt`) || ''),
      },
    });
    createCase.mutate({
      packId: activePackId,
      difficulty: Number(data.get('difficulty')),
      orderIndex: Number(data.get('orderIndex')),
      mediaKind,
      correctVerdict: data.get('correctVerdict'),
      creationMethod: data.get('creationMethod'),
      en: localized('en'),
      pt: localized('pt'),
      indicators: [indicator(1), indicator(2), indicator(3)],
      provenance: {
        contributorAlias: data.get('contributorAlias'),
        consentDate: data.get('consentDate'),
        consentReference: data.get('consentReference'),
        allowedUses: data.get('allowedUses'),
        adminAttested: data.get('adminAttested') === 'on',
        sourceKind,
        generationTool: sourceKind === 'externally_generated' ? data.get('generationTool') : null,
        generationModel: sourceKind === 'externally_generated' ? data.get('generationModel') : null,
      },
    });
  }

  async function submitFiles(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!createdCase) return;
    const data = new FormData(event.currentTarget);
    const en = data.get('enMedia');
    const pt = data.get('ptMedia');
    if (!(en instanceof File) || !(pt instanceof File) || !en.size || !pt.size) return;
    setUploading(true);
    setUploadError('');
    try {
      await uploadVariant(createdCase.challengeId, 'en', en);
      await uploadVariant(createdCase.challengeId, 'pt', pt);
      setCreatedCase(null);
      event.currentTarget.reset();
      await refresh();
    } catch (error) {
      setUploadError(error instanceof Error ? error.message : t('uploadFailed'));
    } finally {
      setUploading(false);
    }
  }

  const error = packs.error || createPack.error || createCase.error || publish.error;
  return (
    <main className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
      <p className="font-mono text-xs font-black uppercase tracking-[.2em]">{t('eyebrow')}</p>
      <h1 className="mt-2 text-4xl font-black uppercase">{t('title')}</h1>
      <p className="mt-3 max-w-3xl font-semibold">{t('description')}</p>
      {error && <div role="alert" className="mt-6 border-3 border-black bg-red-200 p-4 font-bold">{error.message}</div>}

      <section className="mt-8 grid gap-7 lg:grid-cols-[340px_1fr]">
        <aside className="space-y-5">
          <form onSubmit={event => { event.preventDefault(); createPack.mutate(); }} className="border-4 border-black bg-yellow-300 p-5 shadow-[7px_7px_0_0_#000]">
            <h2 className="text-xl font-black uppercase">{t('newPack')}</h2>
            <input required minLength={3} value={packName} onChange={event => setPackName(event.target.value)} className={input} placeholder={t('packName')} />
            <button disabled={createPack.isPending} className="mt-4 inline-flex items-center gap-2 border-3 border-black bg-white px-4 py-2 font-black uppercase shadow-[3px_3px_0_0_#000]"><Plus className="size-4"/>{t('create')}</button>
          </form>
          <div className="space-y-3">
            {packs.data?.map(pack => (
              <article key={pack.id} className={`border-4 border-black p-4 ${activePackId === pack.id ? 'bg-blue-200' : 'bg-white'}`}>
                <button className="w-full text-left" onClick={() => setActivePackId(pack.id)}>
                  <span className="font-mono text-xs font-black uppercase">{pack.status}</span>
                  <h3 className="mt-1 text-lg font-black">{pack.name}</h3>
                  <p className="mt-2 text-sm font-bold">{t('progress', { cases: pack.caseCount, assets: pack.readyVariantCount })}</p>
                </button>
                {pack.status === 'draft' && <button onClick={() => publish.mutate(pack.id)} className="mt-3 inline-flex items-center gap-2 border-2 border-black bg-emerald-200 px-3 py-2 text-xs font-black uppercase"><Send className="size-4"/>{t('publish')}</button>}
              </article>
            ))}
          </div>
        </aside>

        <div>
          {!activePackId ? <div className="border-4 border-black bg-white p-8 font-black">{t('selectPack')}</div> : (
            <form onSubmit={submitCase} className="border-4 border-black bg-blue-200 p-5 shadow-[8px_8px_0_0_#000]">
              <h2 className="text-2xl font-black uppercase">{t('newCase')}</h2>
              <div className="mt-4 grid gap-4 sm:grid-cols-4">
                <label className="font-mono text-xs font-black uppercase">{t('difficulty')}<input name="difficulty" type="number" min="1" max="5" required className={input}/></label>
                <label className="font-mono text-xs font-black uppercase">{t('order')}<input name="orderIndex" type="number" min="1" max="10" required className={input}/></label>
                <label className="font-mono text-xs font-black uppercase">{t('mediaKind')}<select value={mediaKind} onChange={event => setMediaKind(event.target.value as 'audio' | 'video')} className={input}><option value="audio">Audio (MP3)</option><option value="video">Video (MP4)</option></select></label>
                <label className="font-mono text-xs font-black uppercase">{t('truth')}<select name="correctVerdict" className={input}><option value="real">Real</option><option value="deepfake">Deepfake</option></select></label>
              </div>
              <label className="mt-4 block font-mono text-xs font-black uppercase">{t('method')}<input name="creationMethod" required className={input}/></label>
              <div className="mt-5 grid gap-4 md:grid-cols-2">
                {(['en', 'pt'] as const).map(locale => <fieldset key={locale} className="border-3 border-black bg-white p-4"><legend className="border-2 border-black bg-yellow-300 px-2 font-black uppercase">{locale}</legend><input name={`${locale}Title`} required placeholder={t('caseTitle')} className={input}/><textarea name={`${locale}Description`} required placeholder={t('caseDescription')} className={input}/><textarea name={`${locale}Transcript`} required placeholder={t('transcript')} className={input}/>{[1,2,3].map(number => <input key={number} name={`indicator${number}${locale === 'en' ? 'En' : 'Pt'}`} required placeholder={`${t('indicator')} ${number}`} className={input}/>)}</fieldset>)}
              </div>
              <fieldset className="mt-5 border-3 border-black bg-violet-200 p-4">
                <legend className="border-2 border-black bg-white px-2 font-black uppercase">{t('provenance')}</legend>
                <div className="grid gap-3 sm:grid-cols-2"><input name="contributorAlias" required placeholder={t('contributor')} className={input}/><input name="consentReference" required placeholder={t('consentReference')} className={input}/><input name="consentDate" type="date" required className={input}/><input name="allowedUses" required placeholder={t('allowedUses')} className={input}/></div>
                <select value={sourceKind} onChange={event => setSourceKind(event.target.value as typeof sourceKind)} className={input}><option value="authentic">{t('authentic')}</option><option value="externally_generated">{t('generated')}</option></select>
                {sourceKind === 'externally_generated' && <div className="grid gap-3 sm:grid-cols-2"><input name="generationTool" required placeholder={t('generationTool')} className={input}/><input name="generationModel" required placeholder={t('generationModel')} className={input}/></div>}
                <label className="mt-4 flex items-start gap-3 font-bold"><input name="adminAttested" type="checkbox" required className="mt-1 size-5"/>{t('attestation')}</label>
              </fieldset>
              <button disabled={createCase.isPending} className="mt-5 inline-flex items-center gap-2 border-3 border-black bg-black px-5 py-3 font-black uppercase text-white shadow-[4px_4px_0_0_#facc15]"><FileCheck2 className="size-5"/>{t('saveCase')}</button>
            </form>
          )}
        </div>
      </section>

      {createdCase && <form onSubmit={submitFiles} className="mt-10 border-4 border-black bg-emerald-200 p-6 shadow-[8px_8px_0_0_#000]">
        <h2 className="text-2xl font-black uppercase">{t('uploadTitle')}</h2>
        <p className="mt-2 font-bold">{t('uploadHelp', { format: mediaKind === 'audio' ? 'MP3' : 'MP4' })}</p>
        <div className="mt-5 grid gap-4 sm:grid-cols-2">{(['en','pt'] as const).map(locale => <label key={locale} className="border-3 border-black bg-white p-4 font-mono text-xs font-black uppercase">{locale}<input name={`${locale}Media`} type="file" accept={mediaKind === 'audio' ? 'audio/mpeg' : 'video/mp4'} required className="mt-3 block w-full"/></label>)}</div>
        {uploadError && <p role="alert" className="mt-4 border-3 border-black bg-red-200 p-3 font-bold">{uploadError}</p>}
        <button disabled={uploading} className="mt-5 inline-flex items-center gap-2 border-3 border-black bg-black px-5 py-3 font-black uppercase text-white"><CloudUpload className="size-5"/>{uploading ? t('uploading') : t('upload')}</button>
      </form>}
    </main>
  );
}
