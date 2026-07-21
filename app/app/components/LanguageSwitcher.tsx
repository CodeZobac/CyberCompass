'use client';

import * as React from 'react';
import { usePathname, useRouter } from 'next/navigation';
import { useLocale } from 'next-intl';
import { Button } from './ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from './ui/retrodropdown';

export default function LanguageSwitcher() {
  const locale = useLocale();
  const router = useRouter();
  const pathname = usePathname();

  const switchLocale = (newLocale: string) => {
    // Handle path switching logic
    if (locale === newLocale) return;

    let newPath = pathname || '/';

    // Rewrite path for the new locale
    if (pathname.startsWith(`/${locale}/`)) {
      newPath = pathname.replace(`/${locale}/`, `/${newLocale}/`);
    } else if (pathname === `/${locale}`) { // Handle root path for the locale
        newPath = `/${newLocale}`;
    } else if (locale === 'en' && pathname === '/') { // Handle switching from root default locale
        newPath = `/${newLocale}`;
    } else if (locale === 'en') {
      // If we're on default locale (en) and not prefixed root
      newPath = `/${newLocale}${pathname}`;
    } else if (newLocale === 'en' && pathname === `/${locale}`) { // Handle switching to root default locale
        newPath = '/';
    } else if (newLocale === 'en') {
      // If we're switching to default locale (en)
      newPath = pathname.replace(`/${locale}`, '');
    } else {
        // Fallback or other cases if necessary - ensure leading slash
        const basePath = pathname.startsWith('/') ? pathname : `/${pathname}`;
        // Ensure we don't double-prefix if the basePath already includes the old locale
        const pathWithoutOldLocale = basePath.startsWith(`/${locale}`) ? basePath.substring(locale.length + 1) : basePath;
        newPath = `/${newLocale}${pathWithoutOldLocale}`;
    }


    router.push(newPath);
  };

  return (
    <div>
      <DropdownMenu>
        <DropdownMenuTrigger asChild>
          <Button size="sm" className="rounded-none border-2 border-black bg-white font-mono font-black text-black shadow-[3px_3px_0_0_#000] hover:translate-x-0.5 hover:translate-y-0.5 hover:bg-yellow-200 hover:shadow-none">
            {locale.toUpperCase()}
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent className="w-24 rounded-none border-4 border-black bg-[#fffdf5] shadow-[5px_5px_0_0_#000]">
          <DropdownMenuLabel>Select your language</DropdownMenuLabel>
          <DropdownMenuSeparator />
          <DropdownMenuRadioGroup value={locale} onValueChange={switchLocale}>
            <DropdownMenuRadioItem value="en">EN</DropdownMenuRadioItem>
            <DropdownMenuSeparator />
            <DropdownMenuRadioItem value="pt">PT</DropdownMenuRadioItem>
          </DropdownMenuRadioGroup>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
