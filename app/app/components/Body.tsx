"use client";

import Link from "next/link";
import { useLocale, useTranslations } from "next-intl";
import {
  ArrowDown,
  ArrowRight,
  Bot,
  Check,
  Fish,
  LogIn,
  Newspaper,
  ScanSearch,
  ShieldCheck,
  Sparkles,
  Target,
  type LucideIcon,
} from "lucide-react";

type CategorySlug = "deepfakes" | "disinformation" | "cyberbullying" | "catfishing";

interface CategoryCard {
  slug: CategorySlug;
  icon: LucideIcon;
  color: string;
  number: string;
}

const categories: CategoryCard[] = [
  { slug: "deepfakes", icon: Bot, color: "bg-blue-300", number: "01" },
  { slug: "disinformation", icon: Newspaper, color: "bg-amber-300", number: "02" },
  { slug: "cyberbullying", icon: ShieldCheck, color: "bg-red-300", number: "03" },
  { slug: "catfishing", icon: Fish, color: "bg-emerald-300", number: "04" },
];

const localized = (locale: string, path: string) =>
  locale === "en" ? path : `/${locale}${path}`;

export default function Body() {
  const locale = useLocale();
  const t = useTranslations("landing");

  return (
    <div className="min-h-screen bg-[#f7f5ef] text-black">
      <section className="relative overflow-hidden border-b-4 border-black px-4 py-8 sm:px-6 sm:py-12 lg:py-16">
        <div className="pointer-events-none absolute inset-0 bg-[linear-gradient(to_right,#0000000a_1px,transparent_1px),linear-gradient(to_bottom,#0000000a_1px,transparent_1px)] bg-[size:24px_24px]" />
        <div className="relative mx-auto grid max-w-7xl overflow-hidden border-4 border-black bg-white shadow-[10px_10px_0_0_#000] lg:grid-cols-[1.3fr_.7fr]">
          <div className="relative overflow-hidden border-b-4 border-black bg-blue-500 p-6 text-white sm:p-10 lg:border-b-0 lg:border-r-4 lg:p-14">
            <div className="absolute -right-20 -top-20 size-64 rounded-full border-[34px] border-white/15" />
            <div className="absolute -bottom-16 right-20 size-40 rotate-12 border-[22px] border-black/10" />

            <div className="relative">
              <div className="inline-flex items-center gap-2 border-2 border-black bg-yellow-300 px-3 py-2 font-mono text-xs font-black uppercase tracking-[0.18em] text-black shadow-[3px_3px_0_0_#000]">
                <Sparkles className="size-4" aria-hidden="true" />
                {t("hero.eyebrow")}
              </div>
              <h1 className="mt-7 max-w-4xl text-4xl font-black uppercase leading-[0.92] tracking-tight sm:text-6xl lg:text-7xl xl:text-8xl">
                {t("hero.title")}
              </h1>
              <p className="mt-6 max-w-2xl text-base font-bold leading-relaxed text-blue-50 sm:text-xl">
                {t("hero.description")}
              </p>
              <div className="mt-9 flex flex-col gap-3 sm:flex-row">
                <a
                  href="#missions"
                  className="inline-flex items-center justify-center gap-2 border-3 border-black bg-black px-6 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#fff] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white"
                >
                  {t("hero.primaryAction")}
                  <ArrowDown className="size-5" aria-hidden="true" />
                </a>
                <Link
                  href={`/auth/signin?callbackUrl=${encodeURIComponent(localized(locale, "/"))}&locale=${locale}`}
                  className="inline-flex items-center justify-center gap-2 border-3 border-black bg-white px-6 py-4 font-black uppercase text-black shadow-[5px_5px_0_0_#000] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-white"
                >
                  <LogIn className="size-5" aria-hidden="true" />
                  {t("hero.signIn")}
                </Link>
              </div>
            </div>
          </div>

          <aside className="flex flex-col justify-between bg-yellow-300 p-6 sm:p-10 lg:p-12">
            <div>
              <div className="relative mx-auto grid aspect-square max-w-72 place-items-center rounded-full border-4 border-black bg-white shadow-[8px_8px_0_0_#000]">
                <div className="absolute inset-5 rounded-full border-2 border-dashed border-black" />
                <div className="absolute h-full w-1 bg-black" />
                <div className="absolute h-1 w-full bg-black" />
                <div className="relative grid size-24 rotate-45 place-items-center border-4 border-black bg-red-400 shadow-[5px_5px_0_0_#000]">
                  <ScanSearch className="size-11 -rotate-45" strokeWidth={2.5} aria-hidden="true" />
                </div>
                <span className="absolute left-1/2 top-2 -translate-x-1/2 font-mono text-xs font-black">N</span>
                <span className="absolute bottom-2 left-1/2 -translate-x-1/2 font-mono text-xs font-black">S</span>
                <span className="absolute right-3 top-1/2 -translate-y-1/2 font-mono text-xs font-black">E</span>
                <span className="absolute left-3 top-1/2 -translate-y-1/2 font-mono text-xs font-black">W</span>
              </div>
            </div>
            <div className="mt-10 border-t-4 border-black pt-6">
              <p className="font-mono text-xs font-black uppercase tracking-[0.18em]">{t("brief.eyebrow")}</p>
              <h2 className="mt-2 text-2xl font-black uppercase leading-tight sm:text-3xl">{t("brief.title")}</h2>
              <p className="mt-4 font-semibold leading-relaxed">{t("brief.description")}</p>
            </div>
          </aside>
        </div>
      </section>

      <section className="border-b-4 border-black bg-black text-white" aria-label={t("principles.label")}>
        <div className="mx-auto grid max-w-7xl sm:grid-cols-3">
          {["practice", "feedback", "progress"].map((principle, index) => (
            <div key={principle} className="flex items-center gap-3 border-b-2 border-white/30 px-5 py-5 last:border-b-0 sm:border-b-0 sm:border-r-2 sm:last:border-r-0">
              <span className="grid size-8 shrink-0 place-items-center border-2 border-white bg-blue-500 font-mono text-xs font-black">
                {String(index + 1).padStart(2, "0")}
              </span>
              <span className="font-mono text-xs font-black uppercase tracking-[0.14em]">{t(`principles.${principle}`)}</span>
            </div>
          ))}
        </div>
      </section>

      <section id="missions" className="scroll-mt-24 px-4 py-14 sm:px-6 lg:py-20">
        <div className="mx-auto max-w-7xl">
          <div className="mb-9 flex flex-col justify-between gap-5 border-b-4 border-black pb-6 md:flex-row md:items-end">
            <div>
              <p className="font-mono text-xs font-black uppercase tracking-[0.2em] text-blue-600">{t("missions.eyebrow")}</p>
              <h2 className="mt-2 text-4xl font-black uppercase leading-none sm:text-6xl">{t("missions.title")}</h2>
            </div>
            <p className="max-w-xl font-semibold leading-relaxed text-zinc-700">{t("missions.description")}</p>
          </div>

          <div className="grid gap-6 md:grid-cols-2">
            {categories.map(({ slug, icon: Icon, color, number }) => (
              <Link
                key={slug}
                href={localized(locale, `/${slug}`)}
                className="group flex min-h-72 flex-col border-4 border-black bg-white shadow-[7px_7px_0_0_#000] transition hover:translate-x-1.5 hover:translate-y-1.5 hover:shadow-none"
              >
                <div className={`${color} flex items-center justify-between border-b-4 border-black px-5 py-4`}>
                  <span className="font-mono text-sm font-black uppercase tracking-[0.16em]">{t("missions.file", { number })}</span>
                  <Icon className="size-7" strokeWidth={2.5} aria-hidden="true" />
                </div>
                <div className="flex flex-1 flex-col p-6 sm:p-7">
                  <h3 className="text-3xl font-black uppercase leading-none sm:text-4xl">{t(`missions.categories.${slug}.title`)}</h3>
                  <p className="mt-4 max-w-xl font-semibold leading-relaxed text-zinc-700">{t(`missions.categories.${slug}.description`)}</p>
                  <div className="mt-auto flex items-end justify-between gap-5 border-t-2 border-black pt-6">
                    <span className="font-mono text-[11px] font-black uppercase tracking-[0.15em]">{t("missions.openFile")}</span>
                    <span className={`${color} grid size-11 place-items-center border-2 border-black transition group-hover:bg-black group-hover:text-white`}>
                      <ArrowRight className="size-5" aria-hidden="true" />
                    </span>
                  </div>
                </div>
              </Link>
            ))}
          </div>
        </div>
      </section>

      <section className="border-y-4 border-black bg-blue-100 px-4 py-14 sm:px-6 lg:py-20">
        <div className="mx-auto grid max-w-7xl gap-8 lg:grid-cols-[.72fr_1.28fr] lg:items-start">
          <div className="border-4 border-black bg-yellow-300 p-6 shadow-[8px_8px_0_0_#000] sm:p-8">
            <Target className="size-12" strokeWidth={2.5} aria-hidden="true" />
            <p className="mt-7 font-mono text-xs font-black uppercase tracking-[0.2em]">{t("method.eyebrow")}</p>
            <h2 className="mt-2 text-4xl font-black uppercase leading-none sm:text-5xl">{t("method.title")}</h2>
            <p className="mt-5 font-semibold leading-relaxed">{t("method.description")}</p>
          </div>

          <ol className="grid gap-5">
            {["choose", "respond", "learn"].map((step, index) => (
              <li key={step} className="grid gap-5 border-4 border-black bg-white p-5 shadow-[6px_6px_0_0_#000] sm:grid-cols-[72px_1fr] sm:items-center sm:p-6">
                <span className="grid size-16 place-items-center border-3 border-black bg-blue-500 text-2xl font-black text-white">{index + 1}</span>
                <div>
                  <h3 className="text-2xl font-black uppercase">{t(`method.steps.${step}.title`)}</h3>
                  <p className="mt-2 font-semibold leading-relaxed text-zinc-700">{t(`method.steps.${step}.description`)}</p>
                </div>
              </li>
            ))}
          </ol>
        </div>
      </section>

      <section className="px-4 py-14 sm:px-6 lg:py-20">
        <div className="mx-auto max-w-7xl border-4 border-black bg-red-400 p-6 shadow-[10px_10px_0_0_#000] sm:p-10 lg:p-12">
          <div className="grid gap-8 lg:grid-cols-[1fr_auto] lg:items-end">
            <div>
              <div className="inline-flex items-center gap-2 border-2 border-black bg-white px-3 py-2 font-mono text-xs font-black uppercase tracking-[0.16em] shadow-[3px_3px_0_0_#000]">
                <Check className="size-4" strokeWidth={3} aria-hidden="true" />
                {t("cta.eyebrow")}
              </div>
              <h2 className="mt-6 max-w-4xl text-4xl font-black uppercase leading-[0.95] sm:text-6xl">{t("cta.title")}</h2>
              <p className="mt-5 max-w-2xl text-lg font-bold leading-relaxed">{t("cta.description")}</p>
            </div>
            <a href="#missions" className="inline-flex items-center justify-center gap-2 border-3 border-black bg-black px-7 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#fff] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none">
              {t("cta.action")}
              <ArrowRight className="size-5" aria-hidden="true" />
            </a>
          </div>
        </div>
      </section>
    </div>
  );
}
