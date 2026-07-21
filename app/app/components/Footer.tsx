"use client";

import Image from "next/image";
import Link from "next/link";
import { useLocale, useTranslations } from "next-intl";
import { ArrowUpRight, Compass, Mail, ShieldCheck } from "lucide-react";

const localized = (locale: string, path: string) => locale === "en" ? path : `/${locale}${path === "/" ? "" : path}`;

const Footer = () => {
  const locale = useLocale();
  const t = useTranslations("footer");
  const challenges = ["deepfakes", "disinformation", "cyberbullying", "catfishing"] as const;

  return (
    <footer className="mt-20 border-t-4 border-black bg-[#f6f0df] text-black">
      <div className="mx-auto max-w-7xl px-4 py-10 sm:px-6 sm:py-14">
        <div className="grid gap-6 lg:grid-cols-[1.35fr_.8fr_.8fr]">
          <section className="border-4 border-black bg-white p-6 shadow-[7px_7px_0_0_#000]">
            <div className="flex items-center gap-3">
              <span className="flex size-12 items-center justify-center border-2 border-black bg-yellow-300"><Compass className="size-7" strokeWidth={2.5}/></span>
              <Image src="/cyber-compass-black.svg" alt="CyberCompass" width={190} height={72} className="w-44" />
            </div>
            <p className="mt-5 max-w-xl text-lg font-black leading-snug">{t("brand.tagline")}</p>
            <p className="mt-3 max-w-xl text-sm font-medium leading-relaxed text-gray-700">{t("brand.description")}</p>
            <div className="mt-6 inline-flex items-center gap-2 border-2 border-black bg-blue-200 px-3 py-2 font-mono text-[10px] font-black uppercase shadow-[3px_3px_0_0_#000]"><ShieldCheck className="size-4"/>{t("fieldGuide.badge")}</div>
          </section>

          <nav aria-label={t("navigation.challenges")} className="border-4 border-black bg-yellow-200 p-5 shadow-[6px_6px_0_0_#000]">
            <p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t("navigation.challenges")}</p>
            <ul className="mt-5 space-y-2">
              {challenges.map((challenge) => <li key={challenge}><Link href={localized(locale, `/${challenge}`)} className="group flex items-center justify-between border-b-2 border-black py-2 font-black uppercase hover:bg-white hover:px-2"><span>{t(`navigation.${challenge}`)}</span><ArrowUpRight className="size-4 transition-transform group-hover:-translate-y-0.5 group-hover:translate-x-0.5"/></Link></li>)}
            </ul>
          </nav>

          <section className="border-4 border-black bg-blue-200 p-5 shadow-[6px_6px_0_0_#000]">
            <p className="font-mono text-xs font-black uppercase tracking-[.18em]">{t("fieldGuide.title")}</p>
            <p className="mt-5 text-sm font-semibold leading-relaxed">{t("fieldGuide.description")}</p>
            <a href={`mailto:${t("contact.email")}`} className="mt-6 flex items-center gap-2 border-2 border-black bg-white px-3 py-3 font-black shadow-[3px_3px_0_0_#000] transition-transform hover:translate-x-0.5 hover:translate-y-0.5 hover:shadow-none"><Mail className="size-4"/>{t("navigation.contact")}</a>
          </section>
        </div>

        <div className="mt-10 flex flex-col gap-4 border-t-4 border-black pt-5 font-mono text-[10px] font-black uppercase sm:flex-row sm:items-center sm:justify-between">
          <p>{t("legal.copyright")}</p>
          <div className="flex flex-wrap gap-x-5 gap-y-2"><Link href={localized(locale,"/")} className="hover:underline">{t("navigation.challenges")}</Link><Link href={localized(locale,"/submit-question")} className="hover:underline">{t("fieldGuide.contribute")}</Link><a href={`mailto:${t("contact.email")}`} className="hover:underline">{t("contact.email")}</a></div>
        </div>
      </div>
    </footer>
  );
};

export default Footer;
