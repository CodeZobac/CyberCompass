import { Suspense } from 'react';
import { getServerSession } from 'next-auth';
import { authOptions } from '@lib/auth';
import DeepfakeDetectionChallenge from '@/components/deepfakes/DeepfakeDetectionChallenge';
import Header from '@/components/Header';
import Footer from '@/components/Footer';
import { getTranslations } from 'next-intl/server';

// Force dynamic rendering to avoid build-time execution
export const dynamic = 'force-dynamic';

interface PageProps {
  params: Promise<{
    locale: string;
  }>;
}

async function DeepfakesChallenges({ locale }: { locale: string }) {
  const session = await getServerSession(authOptions);
  const t = await getTranslations({ locale, namespace: 'deepfakeChallenge' });

  return (
    <main>
      <Header />
      {session?.user?.id
        ? <DeepfakeDetectionChallenge locale={locale} />
        : <div className="min-h-[60vh] bg-[#f7f5ef] px-6 py-16">
            <div className="mx-auto max-w-3xl border-4 border-black bg-blue-200 p-8 shadow-[8px_8px_0_0_#000]">
              <h1 className="text-4xl font-black uppercase">{t('signInTitle')}</h1>
              <a href={`/auth/signin?callbackUrl=/${locale}/deepfakes`} className="mt-6 inline-block border-3 border-black bg-black px-6 py-4 font-black uppercase text-white">{t('signInAction')}</a>
            </div>
          </div>}
      <Footer />
    </main>
  );
}

export default async function DeepfakesPage({ params }: PageProps) {
  const { locale } = await params;
  
  return (
    <Suspense fallback={<div className="p-8 text-center">Loading challenges...</div>}>
      <DeepfakesChallenges locale={locale} />
    </Suspense>
  );
}
