"use client";

import { HeaderMenu } from "./HeaderMenu";
import { useTheme } from "next-themes";
import Image from "next/image";
import Link from "next/link";
import LanguageSwitcher from "./LanguageSwitcher";
import { CompactSyncStatus } from "./GlobalSyncStatus";

const Header = () => {
    const { theme } = useTheme();

    return (
        <header className="border-b border-gray-700/30 bg-bg p-3 text-white shadow-md sm:p-4">
            <div className="mx-auto flex w-full max-w-7xl items-center justify-between gap-3">
                <Link href="/" className="min-w-0 shrink-0">
            <div className="flex items-center">
                 <Image
                     src="/logo-animated.gif"
                     alt="Cyber Compass"
                     width={80}
                     height={80}
                     className="size-14 sm:mr-4 sm:size-20"
                 />
                 {theme === "dark" ? (
                     <Image
                         src="/cyber-compass-white.svg"
                         alt="Cyber Compass"
                         width={250}
                         height={125}
                         className="hidden w-40 sm:block lg:w-[250px]"
                     />
                 ) : (
                     <Image
                         src="/cyber-compass-black.svg"
                         alt="Cyber Compass"
                         width={250}
                         height={125}
                         className="hidden w-40 sm:block lg:w-[250px]"
                     />
                 )}
             </div>
                </Link>
                <div className="flex min-w-0 items-center gap-2 sm:gap-4">
                    <CompactSyncStatus />
                    <HeaderMenu />
                    <LanguageSwitcher />
                </div>
            </div>
        </header>
    );
}; 

export default Header;
