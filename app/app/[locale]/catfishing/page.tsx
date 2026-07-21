import { Suspense } from 'react';
import { getServerSession } from 'next-auth';
import { authOptions } from '@lib/auth';
import ListChallenges from '@/components/ListChallenges';
import Header from '@/components/Header';
import Footer from '@/components/Footer';

// Force dynamic rendering to avoid build-time execution
export const dynamic = 'force-dynamic';

interface PageProps {
  params: Promise<{
    locale: string;
  }>;
}

async function CatfishingChallenges({ locale }: { locale: string }) {
  const session = await getServerSession(authOptions);

  return (
    <main>
      <Header />
      <ListChallenges 
        userId={session?.user?.id}
        categorySlug="catfishing"
      />
      <Footer />
    </main>
  );
}

export default async function CatfishingPage({ params }: PageProps) {
  const { locale } = await params;
  
  return (
    <Suspense fallback={<div className="p-8 text-center">Loading challenges...</div>}>
      <CatfishingChallenges locale={locale} />
    </Suspense>
  );
}
