import { Suspense } from 'react';
import { getTranslations } from 'next-intl/server';
import { redirect } from 'next/navigation';
import { getServerSession } from 'next-auth';
import { authOptions } from '../../../lib/auth';
import { ProfileDashboard } from './components/ProfileDashboard';
import Header from '@/components/Header';
import Footer from '@/components/Footer';

export default async function ProfilePage() {
  const session = await getServerSession(authOptions);
  const t = await getTranslations('profile');

  if (!session?.user) {
    redirect('/auth/signin');
  }

  return (
    <div className="min-h-screen bg-[#f7f5ef]">
      <Header />
      <main className="mx-auto max-w-7xl px-4 py-8 sm:px-6 lg:py-12">
        <Suspense fallback={
          <div className="space-y-7" aria-label={t('subtitle')}>
            <div className="h-72 animate-pulse border-4 border-black bg-white shadow-[8px_8px_0_0_#000]" />
            <div className="grid gap-5 md:grid-cols-3">{[0, 1, 2].map(item => <div key={item} className="h-32 animate-pulse border-3 border-black bg-white" />)}</div>
          </div>
        }>
          <ProfileDashboard userId={session.user.id} />
        </Suspense>
      </main>
      <Footer />
    </div>
  );
}
