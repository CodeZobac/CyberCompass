import Header from '@/components/Header';
import Footer from '@/components/Footer';
import CyberbullyingSimulation from '@/components/simulation/CyberbullyingSimulation';

export default async function SimulationPage({ params }: { params: Promise<{ locale: string }> }) {
  const { locale } = await params;
  return <><Header /><CyberbullyingSimulation locale={locale} /><Footer /></>;
}
