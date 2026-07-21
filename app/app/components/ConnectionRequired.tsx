"use client";

import { useEffect, useState, type ReactNode } from "react";
import { useTranslations } from "next-intl";
import { RotateCw, WifiOff } from "lucide-react";

export default function ConnectionRequired({ children }: { children: ReactNode }) {
  const t = useTranslations("landing.connection");
  const [isOnline, setIsOnline] = useState(true);

  useEffect(() => {
    const updateConnection = () => setIsOnline(navigator.onLine);
    updateConnection();
    window.addEventListener("online", updateConnection);
    window.addEventListener("offline", updateConnection);
    return () => {
      window.removeEventListener("online", updateConnection);
      window.removeEventListener("offline", updateConnection);
    };
  }, []);

  if (isOnline) return children;

  return (
    <main className="grid min-h-screen place-items-center bg-[#f7f5ef] bg-[linear-gradient(to_right,#0000000a_1px,transparent_1px),linear-gradient(to_bottom,#0000000a_1px,transparent_1px)] bg-[size:24px_24px] p-5">
      <section role="alert" className="w-full max-w-2xl border-4 border-black bg-yellow-300 p-6 shadow-[10px_10px_0_0_#000] sm:p-10">
        <div className="grid size-16 place-items-center border-4 border-black bg-white shadow-[4px_4px_0_0_#000]">
          <WifiOff className="size-8" strokeWidth={2.5} aria-hidden="true" />
        </div>
        <p className="mt-8 font-mono text-xs font-black uppercase tracking-[0.2em]">{t("eyebrow")}</p>
        <h1 className="mt-3 text-4xl font-black uppercase leading-[0.95] sm:text-6xl">{t("title")}</h1>
        <p className="mt-6 max-w-xl text-lg font-semibold leading-relaxed">{t("description")}</p>
        <button
          type="button"
          onClick={() => window.location.reload()}
          className="mt-8 inline-flex items-center gap-2 border-3 border-black bg-black px-6 py-4 font-black uppercase text-white shadow-[5px_5px_0_0_#fff] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none"
        >
          <RotateCw className="size-5" aria-hidden="true" />
          {t("retry")}
        </button>
      </section>
    </main>
  );
}
