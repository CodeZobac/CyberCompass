"use client";

import { useEffect, useState } from "react";
import { signIn } from "next-auth/react";

function getSafeCallbackUrl(): string {
  const requestedCallback = new URLSearchParams(window.location.search).get("callbackUrl");
  return requestedCallback?.startsWith("/") && !requestedCallback.startsWith("//")
    ? requestedCallback
    : "/";
}

type AuthLocale = "en" | "pt";

const copy = {
  en: {
    secureLabel: "Secure access",
    secureDescription: "Authentication is handled securely through your Google account.",
    eyebrow: "Explorer sign-in",
    title: "Continue your field training.",
    description: "Sign in with Google to open case files, save your progress online, and continue your CyberCompass missions.",
    error: "Google sign-in could not be started. Please try again.",
    loading: "Opening Google…",
    action: "Continue with Google",
  },
  pt: {
    secureLabel: "Acesso seguro",
    secureDescription: "A autenticação é processada em segurança através da sua conta Google.",
    eyebrow: "Início de sessão do explorador",
    title: "Continue o seu treino de campo.",
    description: "Inicie sessão com o Google para abrir casos, guardar o seu progresso online e continuar as suas missões CyberCompass.",
    error: "Não foi possível iniciar a sessão com o Google. Tente novamente.",
    loading: "A abrir o Google…",
    action: "Continuar com o Google",
  },
} as const;

function getRequestedLocale(): AuthLocale {
  const params = new URLSearchParams(window.location.search);
  if (params.get("locale") === "pt") return "pt";
  return params.get("callbackUrl")?.startsWith("/pt") ? "pt" : "en";
}

export default function SignInPage() {
  const [isLoading, setIsLoading] = useState(false);
  const [hasError, setHasError] = useState(false);
  const [locale, setLocale] = useState<AuthLocale>("en");
  const t = copy[locale];

  useEffect(() => {
    const requestedLocale = getRequestedLocale();
    setLocale(requestedLocale);
    document.documentElement.lang = requestedLocale;
  }, []);

  const handleGoogleSignIn = async () => {
    if (isLoading) return;
    setIsLoading(true);
    setHasError(false);
    try {
      await signIn("google", { callbackUrl: getSafeCallbackUrl() });
    } catch (error) {
      console.error("Google authentication error:", error);
      setHasError(true);
      setIsLoading(false);
    }
  };

  return (
    <main lang={locale} className="relative grid min-h-screen place-items-center overflow-hidden bg-[#f7f5ef] bg-[linear-gradient(to_right,#0000000a_1px,transparent_1px),linear-gradient(to_bottom,#0000000a_1px,transparent_1px)] bg-[size:24px_24px] p-5 sm:p-8">
      <div className="absolute -left-20 -top-20 size-64 rounded-full border-[34px] border-blue-500/20" />
      <div className="absolute -bottom-20 -right-16 size-72 rotate-12 border-[34px] border-yellow-300/40" />

      <section className="relative grid w-full max-w-5xl overflow-hidden border-4 border-black bg-white shadow-[10px_10px_0_0_#000] lg:grid-cols-[0.85fr_1.15fr]">
        <div className="flex flex-col justify-between border-b-4 border-black bg-yellow-300 p-6 sm:p-9 lg:border-b-0 lg:border-r-4 lg:p-10">
          <div>
            {/* Native images keep this standalone auth route free from client component interop. */}
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              src="/logo-animated.gif"
              alt=""
              width={72}
              height={72}
              className="size-16 border-3 border-black bg-white shadow-[4px_4px_0_0_#000]"
            />
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img
              src="/cyber-compass-black.svg"
              alt="CyberCompass"
              width={230}
              height={88}
              className="mt-7 w-52"
            />
          </div>

          <div className="mt-12 border-t-4 border-black pt-6">
            <div className="flex items-start gap-3">
              <span className="grid size-11 shrink-0 place-items-center border-2 border-black bg-white">
                <svg viewBox="0 0 24 24" className="size-6" fill="none" stroke="currentColor" strokeWidth="2.5" aria-hidden="true">
                  <path d="M20 13c0 5-3.5 7.5-8 9-4.5-1.5-8-4-8-9V5l8-3 8 3v8Z" />
                  <path d="m9 12 2 2 4-4" />
                </svg>
              </span>
              <div>
                <p className="font-mono text-xs font-black uppercase tracking-[0.16em]">{t.secureLabel}</p>
                <p className="mt-2 text-sm font-semibold leading-relaxed">
                  {t.secureDescription}
                </p>
              </div>
            </div>
          </div>
        </div>

        <div className="flex flex-col justify-center bg-blue-500 p-6 text-white sm:p-10 lg:p-14">
          <div className="inline-flex w-fit border-2 border-black bg-white px-3 py-2 font-mono text-xs font-black uppercase tracking-[0.18em] text-black shadow-[3px_3px_0_0_#000]">
            {t.eyebrow}
          </div>
          <h1 className="mt-7 text-4xl font-black uppercase leading-[0.95] sm:text-6xl">
            {t.title}
          </h1>
          <p className="mt-6 max-w-xl text-lg font-semibold leading-relaxed text-blue-50">
            {t.description}
          </p>

          {hasError && (
            <p role="alert" className="mt-6 border-3 border-black bg-red-200 p-4 font-bold text-black shadow-[4px_4px_0_0_#000]">
              {t.error}
            </p>
          )}

          <button
            type="button"
            onClick={handleGoogleSignIn}
            disabled={isLoading}
            className="mt-9 inline-flex w-full items-center justify-center gap-3 border-3 border-black bg-white px-6 py-4 font-black uppercase text-black shadow-[5px_5px_0_0_#000] transition hover:translate-x-1 hover:translate-y-1 hover:shadow-none disabled:cursor-wait disabled:opacity-70 sm:w-fit"
          >
            {isLoading ? (
              <span className="size-5 animate-spin rounded-full border-2 border-black border-t-transparent" aria-hidden="true" />
            ) : (
              <span aria-hidden="true" className="grid size-7 place-items-center border-2 border-black bg-white font-sans text-base font-black normal-case text-blue-600">G</span>
            )}
            {isLoading ? t.loading : t.action}
            {!isLoading && <span className="text-xl leading-none" aria-hidden="true">→</span>}
          </button>
        </div>
      </section>
    </main>
  );
}
