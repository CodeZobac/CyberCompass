import { getTranslations } from 'next-intl/server';
import { CheckCircle2, Languages, SearchCheck, Send } from 'lucide-react';
import SubmitQuestionForm from '../../components/SubmitQuestionForm';
import Header from '../../components/Header';
import Footer from '../../components/Footer';

export default async function SubmitQuestionPage({
  params,
}: {
  params: Promise<{ locale: string }>;
}) {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: 'submitQuestion' });

  const steps = [
    { icon: Send, title: t('steps.submit.title'), description: t('steps.submit.description'), color: 'bg-yellow-300' },
    { icon: SearchCheck, title: t('steps.review.title'), description: t('steps.review.description'), color: 'bg-blue-300' },
    { icon: CheckCircle2, title: t('steps.publish.title'), description: t('steps.publish.description'), color: 'bg-emerald-300' },
  ];

  return (
    <div className="min-h-screen bg-[#f6f0df] text-black">
      <Header />
      <main>
        <section className="border-b-4 border-black bg-yellow-300">
          <div className="mx-auto grid max-w-7xl gap-8 px-4 py-12 sm:px-6 lg:grid-cols-[1.35fr_.65fr] lg:items-end lg:py-16">
            <div>
              <div className="inline-flex items-center gap-2 border-3 border-black bg-white px-3 py-2 font-mono text-xs font-black uppercase shadow-[3px_3px_0_0_#000]">
                <Languages className="size-4" /> {t('eyebrow')}
              </div>
              <h1 className="mt-7 max-w-4xl text-5xl font-black uppercase leading-[.9] tracking-tight sm:text-7xl">
                {t('title')}
              </h1>
              <p className="mt-6 max-w-2xl text-lg font-semibold leading-relaxed sm:text-xl">
                {t('intro')}
              </p>
            </div>
            <aside className="border-4 border-black bg-white p-5 shadow-[7px_7px_0_0_#000]">
              <p className="font-mono text-xs font-black uppercase tracking-[.16em]">{t('reviewNote.label')}</p>
              <p className="mt-3 font-bold leading-relaxed">{t('reviewNote.description')}</p>
            </aside>
          </div>
        </section>

        <section className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
          <div className="grid gap-4 md:grid-cols-3">
            {steps.map(({ icon: Icon, title, description, color }, index) => (
              <article key={title} className={`border-4 border-black p-5 shadow-[5px_5px_0_0_#000] ${color}`}>
                <div className="flex items-start justify-between gap-4">
                  <Icon className="size-7 stroke-[2.5]" />
                  <span className="font-mono text-3xl font-black">0{index + 1}</span>
                </div>
                <h2 className="mt-6 text-xl font-black uppercase">{title}</h2>
                <p className="mt-2 text-sm font-semibold leading-relaxed">{description}</p>
              </article>
            ))}
          </div>
          <div className="mt-12">
            <SubmitQuestionForm />
          </div>
        </section>
      </main>
      <Footer />
    </div>
  );
}
