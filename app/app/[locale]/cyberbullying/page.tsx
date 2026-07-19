import { Suspense } from 'react';
import { getChallengesByCategorySlug } from '@lib/challenges';
import { getServerSession } from 'next-auth';
import { authOptions } from '@lib/auth';
import ListChallenges from '@/components/ListChallenges';
import Header from '@/components/Header';
import Footer from '@/components/Footer';
import Link from 'next/link';
import { MessageSquareMore } from 'lucide-react';

// Force dynamic rendering to avoid build-time execution
export const dynamic = 'force-dynamic';

interface PageProps {
  params: Promise<{
    locale: string;
  }>;
}

async function CyberbullyingChallenges({ locale }: { locale: string }) {
  const session = await getServerSession(authOptions);
  const challenges = await getChallengesByCategorySlug('cyberbullying', locale);

  return (
    <main>
      <Header />
      <section className="bg-[#f7f5ef] px-4 pt-8 sm:px-6">
        <div className="mx-auto flex max-w-3xl flex-col justify-between gap-5 border-4 border-black bg-red-300 p-5 shadow-[8px_8px_0_0_#000] sm:flex-row sm:items-center sm:p-6">
          <div><p className="font-mono text-xs font-black uppercase tracking-[.18em]">New · AI practice lab</p><h2 className="mt-2 text-2xl font-black uppercase">Practice stepping in, not standing by.</h2><p className="mt-1 text-sm font-semibold">Enter a live, adaptive cyberbullying scenario and get intervention coaching.</p></div>
          <Link href={locale === 'en' ? '/cyberbullying/simulation' : `/${locale}/cyberbullying/simulation`} className="inline-flex shrink-0 items-center justify-center gap-2 border-2 border-black bg-black px-5 py-3 font-black uppercase text-white shadow-[4px_4px_0_0_#fff] transition-all hover:translate-x-1 hover:translate-y-1 hover:shadow-none"><MessageSquareMore className="size-5" /> Start simulation</Link>
        </div>
      </section>
      <ListChallenges 
        challenges={challenges} 
        userId={session?.user?.id}
        categoryName="Cyberbullying" 
      />
      <Footer />
    </main>
  );
}

export default async function CyberbullyingPage({ params }: PageProps) {
  const { locale } = await params;
  
  return (
    <Suspense fallback={<div className="p-8 text-center">Loading challenges...</div>}>
      <CyberbullyingChallenges locale={locale} />
    </Suspense>
  );
}
