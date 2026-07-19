"use client";

import Image from "next/image";
import Link from "next/link";
import { useLocale, useTranslations } from "next-intl";
import { HeaderMenu } from "./HeaderMenu";
import LanguageSwitcher from "./LanguageSwitcher";
import { CompactSyncStatus } from "./GlobalSyncStatus";

const localized = (locale: string, path: string) => locale === "en" ? path : `/${locale}${path === "/" ? "" : path}`;

const Header = () => {
  const locale = useLocale();
  const t = useTranslations("header");
  const links = [
    { href: "/", label: t("navigation.challenges") },
    { href: "/disinformation", label: t("navigation.disinformation") },
    { href: "/cyberbullying", label: t("navigation.cyberbullying") },
    { href: "/submit-question", label: t("navigation.contribute") },
  ];

  return (
    <header className="sticky top-0 z-40 border-b-4 border-black bg-[#fffdf5] text-black">
      <div className="mx-auto flex min-h-20 w-full max-w-7xl items-center justify-between gap-4 px-4 py-2 sm:px-6">
        <Link href={localized(locale, "/")} className="flex shrink-0 items-center gap-2" aria-label="CyberCompass home">
          <Image src="/logo-animated.gif" alt="" width={56} height={56} className="size-12 border-2 border-black bg-white sm:size-14" />
          <Image src="/cyber-compass-black.svg" alt="CyberCompass" width={190} height={72} className="hidden w-36 sm:block xl:w-44" />
        </Link>

        <nav aria-label={t("navigation.primaryLabel")} className="hidden items-center gap-1 lg:flex">
          {links.map((link) => (
            <Link key={link.href} href={localized(locale, link.href)} className="border-2 border-transparent px-3 py-2 font-mono text-[11px] font-black uppercase tracking-wide transition-all hover:border-black hover:bg-yellow-200 hover:shadow-[3px_3px_0_0_#000] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-black">
              {link.label}
            </Link>
          ))}
        </nav>

        <div className="flex min-w-0 items-center gap-2">
          <CompactSyncStatus />
          <LanguageSwitcher />
          <HeaderMenu />
        </div>
      </div>
    </header>
  );
};

export default Header;
