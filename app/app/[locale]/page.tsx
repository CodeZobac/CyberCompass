import { getServerSession } from 'next-auth';
import { authOptions } from '@lib/auth';
import Header from '../components/Header';
import Body from '../components/Body';
import Dashboard from '../components/Dashboard';
import Footer from '../components/Footer';

interface PageProps {
  params: Promise<{
    locale: string;
  }>;
}

export default async function IndexPage({ params }: PageProps) {
  const [{ locale }, session] = await Promise.all([
    params,
    getServerSession(authOptions),
  ]);
  const firstName = session?.user?.name?.trim().split(/\s+/)[0] || '';

  return (
    <main>
      <Header />
      {session?.user?.id ? (
        <Dashboard
          userId={session.user.id}
          firstName={firstName}
          locale={locale}
        />
      ) : (
        <Body />
      )}
      <Footer />
    </main>
  );
}
