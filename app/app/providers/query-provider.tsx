'use client';

import React, { useState } from 'react';
import { ReactQueryDevtools } from '@tanstack/react-query-devtools';
import { PersistQueryClientProvider } from '@tanstack/react-query-persist-client';
import type { Persister, PersistedClient } from '@tanstack/react-query-persist-client';
import { del, get, set } from 'idb-keyval';
import { createQueryClient } from '@lib/react-query';

const CACHE_KEY = 'cybercompass-react-query-v2';
const indexedDbPersister: Persister = {
  persistClient: (client: PersistedClient) => set(CACHE_KEY, client),
  restoreClient: () => get<PersistedClient>(CACHE_KEY),
  removeClient: () => del(CACHE_KEY),
};

export function QueryProvider({ children }: { children: React.ReactNode }) {
  const [queryClient] = useState(() => createQueryClient());
  return (
    <PersistQueryClientProvider
      client={queryClient}
      persistOptions={{ persister: indexedDbPersister, maxAge: 7 * 24 * 60 * 60 * 1000, buster: 'progress-v2' }}
      onSuccess={() => queryClient.resumePausedMutations()}
    >
      {children}
      {process.env.NODE_ENV === 'development' && <ReactQueryDevtools initialIsOpen={false} buttonPosition="bottom-left" />}
    </PersistQueryClientProvider>
  );
}
