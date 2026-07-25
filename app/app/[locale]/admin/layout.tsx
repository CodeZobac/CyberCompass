'use client';

import { useEffect } from 'react';
import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { useSession } from 'next-auth/react';
import { useQuery } from '@tanstack/react-query';
import { BookOpenCheck, LayoutDashboard, ScanFace, ShieldCheck, Users } from 'lucide-react';
import { useTranslations } from 'next-intl';
import Header from '../../components/Header';
import { adminFetch, AdminStatus, localizedAdminPath } from '../../../lib/admin';

export default function AdminLayout({ children }: { children: React.ReactNode }) {
  const t = useTranslations('adminStudio');
  const params = useParams();
  const locale = (params.locale as string) || 'en';
  const router = useRouter();
  const { status } = useSession();
  const admin = useQuery({
    queryKey: ['admin', 'status'],
    queryFn: () => adminFetch<AdminStatus>('/api/admin/check'),
    enabled: status === 'authenticated',
    retry: false,
  });

  useEffect(() => {
    if (status === 'unauthenticated') router.replace('/auth/signin');
    if (admin.isSuccess && !admin.data.isAdmin) router.replace(locale === 'en' ? '/' : `/${locale}`);
  }, [admin.data, admin.isSuccess, locale, router, status]);

  if (status === 'loading' || admin.isLoading || !admin.data?.isAdmin) {
    return <div className="grid min-h-screen place-items-center bg-[#f6f0df] font-mono font-black uppercase">{t('loading')}</div>;
  }

  const links = [
    [localizedAdminPath(locale), t('nav.dashboard'), LayoutDashboard],
    [localizedAdminPath(locale, '/challenges'), t('nav.challenges'), BookOpenCheck],
    [localizedAdminPath(locale, '/deepfakes'), t('nav.deepfakes'), ScanFace],
    [localizedAdminPath(locale, '/questions'), t('nav.questions'), ShieldCheck],
    ...(admin.data.isRootAdmin || admin.data.canManageAdmins
      ? [[localizedAdminPath(locale, '/users'), t('nav.users'), Users] as const]
      : []),
  ] as const;

  return (
    <>
      <Header />
      <div className="min-h-screen bg-[#f6f0df] text-black">
        <nav aria-label={t('nav.label')} className="border-b-4 border-black bg-yellow-300">
          <div className="mx-auto flex max-w-7xl flex-wrap gap-3 px-4 py-4 sm:px-6">
            {links.map(([href, label, Icon]) => (
              <Link key={href} href={href} className="inline-flex items-center gap-2 border-3 border-black bg-white px-4 py-2 font-mono text-xs font-black uppercase shadow-[3px_3px_0_0_#000] hover:translate-x-0.5 hover:translate-y-0.5 hover:shadow-[1px_1px_0_0_#000]">
                <Icon className="size-4" />{label}
              </Link>
            ))}
          </div>
        </nav>
        {children}
      </div>
    </>
  );
}
