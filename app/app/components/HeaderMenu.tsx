"use client";

import { Avatar } from "./ui/avatar";
import { Menu } from "./ui/menu";
import { ChevronDown, CircleHelp, LogIn, LogOut, Map, Send, ShieldCheck, UserRound } from "lucide-react";
import { signOut, useSession } from "next-auth/react";
import { useEffect, useState } from "react";
import { useLocale, useTranslations } from "next-intl";
import { usePathname, useRouter } from "next/navigation";

const localized = (locale: string, path: string) => locale === "en" ? path : `/${locale}${path === "/" ? "" : path}`;

const iconColors = {
  blue: "bg-blue-300",
  green: "bg-emerald-300",
  yellow: "bg-yellow-300",
  violet: "bg-violet-300",
} as const;

function ItemIcon({ icon: Icon, color }: { icon: typeof UserRound; color: keyof typeof iconColors }) {
  return <span className={`col-start-1 flex size-8 items-center justify-center border-2 border-black ${iconColors[color]}`}><Icon className="size-4 text-black" strokeWidth={2.5} /></span>;
}

export function HeaderMenu() {
  const { data: session } = useSession();
  const router = useRouter();
  const pathname = usePathname();
  const locale = useLocale();
  const t = useTranslations("header.account");
  const [adminStatus, setAdminStatus] = useState({ isAdmin: false, isRootAdmin: false });

  useEffect(() => {
    if (!session?.user?.id) return;
    fetch("/api/admin/check").then((response) => response.json()).then(setAdminStatus)
      .catch(() => setAdminStatus({ isAdmin:false, isRootAdmin:false }));
  }, [session?.user?.id]);

  const navigate = (path: string) => router.push(localized(locale, path));
  const openSignIn = () => {
    const callbackUrl = pathname || localized(locale, "/");
    const query = new URLSearchParams({ callbackUrl, locale });
    router.push(`/auth/signin?${query.toString()}`);
  };
  const trigger = (
    <Menu.Trigger aria-label={t("openMenu")} className="group flex items-center gap-1 border-2 border-black bg-white p-1 pr-2 shadow-[3px_3px_0_0_#000] transition-transform hover:translate-x-0.5 hover:translate-y-0.5 hover:shadow-none">
      <Avatar alt={session?.user?.name || t("guest")} size="large" src={session?.user?.image || "/icon.jpg"} />
      <ChevronDown className="size-4 transition-transform group-aria-expanded:rotate-180" />
    </Menu.Trigger>
  );

  if (!session) {
    return <Menu>{trigger}<Menu.Content placement="bottom end" className="min-w-72 rounded-none border-4 border-black bg-[#fffdf5] p-0 shadow-[7px_7px_0_0_#000] [clip-path:none]">
      <Menu.Header className="m-0 border-b-4 border-black bg-yellow-200 p-4"><span className="block font-black uppercase">{t("guest")}</span><span className="mt-1 block font-mono text-[10px] font-bold uppercase text-gray-700">{t("signedOut")}</span></Menu.Header>
      <Menu.Section className="p-2"><Menu.Item onAction={openSignIn} className="gap-3 rounded-none border-2 border-transparent px-2 py-2 font-black uppercase focus:border-black focus:bg-blue-200"><ItemIcon icon={LogIn} color="blue"/><Menu.Label>{t("signIn")}</Menu.Label></Menu.Item></Menu.Section>
    </Menu.Content></Menu>;
  }

  return <Menu>{trigger}<Menu.Content placement="bottom end" className="min-w-80 rounded-none border-4 border-black bg-[#fffdf5] p-0 shadow-[7px_7px_0_0_#000] [clip-path:none]">
    <Menu.Header className="m-0 border-b-4 border-black bg-yellow-200 p-4">
      <span className="block truncate text-base font-black uppercase">{session.user.name || t("user")}</span>
      <span className="mt-1 block truncate font-mono text-[10px] font-bold text-gray-700">{session.user.email || ""}</span>
    </Menu.Header>
    <Menu.Section className="space-y-1 p-2">
      <Menu.Item onAction={() => navigate("/profile")} className="gap-3 rounded-none border-2 border-transparent px-2 py-2 font-black uppercase focus:border-black focus:bg-blue-100"><ItemIcon icon={UserRound} color="blue"/><Menu.Label>{t("profile")}</Menu.Label></Menu.Item>
      <Menu.Item onAction={() => navigate("/")} className="gap-3 rounded-none border-2 border-transparent px-2 py-2 font-black uppercase focus:border-black focus:bg-emerald-100"><ItemIcon icon={Map} color="green"/><Menu.Label>{t("quests")}</Menu.Label></Menu.Item>
      <Menu.Item onAction={() => navigate("/submit-question")} className="gap-3 rounded-none border-2 border-transparent px-2 py-2 font-black uppercase focus:border-black focus:bg-yellow-100"><ItemIcon icon={Send} color="yellow"/><Menu.Label>{t("submit")}</Menu.Label></Menu.Item>
      {adminStatus.isAdmin && <Menu.Item onAction={() => navigate("/admin")} className="gap-3 rounded-none border-2 border-transparent px-2 py-2 font-black uppercase focus:border-black focus:bg-violet-100"><ItemIcon icon={ShieldCheck} color="violet"/><Menu.Label>{t("admin")}</Menu.Label></Menu.Item>}
    </Menu.Section>
    <Menu.Separator className="m-0 h-0 border-t-2 border-black bg-transparent" />
    <Menu.Section className="space-y-1 p-2">
      <Menu.Item onAction={() => window.location.href="mailto:contact@cybercompass.com"} className="gap-3 rounded-none border-2 border-transparent px-2 py-2 font-black uppercase focus:border-black focus:bg-gray-100"><ItemIcon icon={CircleHelp} color="yellow"/><Menu.Label>{t("support")}</Menu.Label></Menu.Item>
      <Menu.Item onAction={() => signOut()} className="gap-3 rounded-none border-2 border-transparent bg-red-100 px-2 py-2 font-black uppercase text-red-900 focus:border-black focus:bg-red-300"><span className="col-start-1 flex size-8 items-center justify-center border-2 border-black bg-red-300"><LogOut className="size-4" strokeWidth={2.5}/></span><Menu.Label>{t("signOut")}</Menu.Label></Menu.Item>
    </Menu.Section>
  </Menu.Content></Menu>;
}
