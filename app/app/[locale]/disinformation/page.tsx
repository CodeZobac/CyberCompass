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

async function DisinformationChallenges({ locale }: { locale: string }) {
  const session = await getServerSession(authOptions);

  return (
    <main>
      <Header />
      <ListChallenges 
        userId={session?.user?.id}
        categorySlug="disinformation"
      />
      <Footer />
    </main>
  );
}

export default async function DisinformationPage({ params }: PageProps) {
  const { locale } = await params;
  
  return (
    <Suspense fallback={<div className="p-8 text-center">Loading challenges...</div>}>
      <DisinformationChallenges locale={locale} />
    </Suspense>
  );
}
