import { getServerSession } from 'next-auth';
import { redirect } from 'next/navigation';
import Header from '@/components/Header';
import Footer from '@/components/Footer';
import DisinformationSimulation from '@/components/simulation/DisinformationSimulation';
import { authOptions } from '@lib/auth';

export default async function DisinformationSimulationPage({ params }: { params: Promise<{locale:string}> }) {
  const [{locale},session]=await Promise.all([params,getServerSession(authOptions)]);
  if (!session) redirect('/auth/signin');
  return <><Header/><DisinformationSimulation locale={locale}/><Footer/></>;
}
