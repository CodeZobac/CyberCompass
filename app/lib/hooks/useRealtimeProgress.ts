'use client';

/**
 * NOTE: Supabase realtime has been removed from this project.
 * Progress updates are now driven by React Query invalidation after mutations.
 * Cross-tab sync is preserved via the BroadcastChannel API.
 *
 * TODO: If server-sent real-time push is needed in the future, connect to the
 * Rust backend's WebSocket or SSE endpoint.
 */

import { useEffect, useCallback } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { progressQueryKeys } from '@lib/react-query';

// ---------------------------------------------------------------------------
// useRealtimeProgress
// Subscribes to cross-tab progress broadcasts.  No-op when BroadcastChannel
// is unavailable (SSR, older browsers).
// ---------------------------------------------------------------------------
export function useRealtimeProgress() {
  const queryClient = useQueryClient();

  useEffect(() => {
    if (typeof window === 'undefined' || !window.BroadcastChannel) return;

    const channel = new BroadcastChannel('cybercompass-realtime');

    channel.onmessage = (event) => {
      const { type, payload } = event.data ?? {};

      if (type === 'PROGRESS_UPDATE' && payload?.user_id) {
        queryClient.invalidateQueries({
          queryKey: progressQueryKeys.user(payload.user_id),
        });
        if (payload.challenge_id) {
          queryClient.invalidateQueries({
            queryKey: progressQueryKeys.challenge(payload.user_id, payload.challenge_id),
          });
        }
      }
    };

    return () => {
      channel.close();
    };
  }, [queryClient]);

  return {
    // Always report as "connected" — there is no persistent socket anymore.
    isConnected: true,
  };
}

// ---------------------------------------------------------------------------
// useCollaborativeProgress
// Placeholder — collaborative presence features require a WebSocket/SSE
// backend endpoint to replace Supabase realtime. Returns no-op helpers.
// ---------------------------------------------------------------------------
export function useCollaborativeProgress(_challengeId?: string) {
  const getActiveUsers = useCallback(async (_challenge_id: string) => {
    // TODO: fetch from Rust backend presence endpoint once implemented
    return [];
  }, []);

  const trackChallengeActivity = useCallback(async (_challenge_id: string) => {
    // TODO: send presence heartbeat to Rust backend once implemented
  }, []);

  return {
    getActiveUsers,
    trackChallengeActivity,
  };
}

// ---------------------------------------------------------------------------
// useRealtimeBroadcast
// Listens for cross-tab messages and invalidates React Query cache.
// ---------------------------------------------------------------------------
export function useRealtimeBroadcast() {
  const queryClient = useQueryClient();

  useEffect(() => {
    if (typeof window === 'undefined' || !window.BroadcastChannel) return;

    const channel = new BroadcastChannel('cybercompass-realtime');

    channel.onmessage = (event) => {
      const { type, payload } = event.data ?? {};

      switch (type) {
        case 'PROGRESS_UPDATE':
          queryClient.invalidateQueries({ queryKey: progressQueryKeys.all });
          break;

        case 'SYNC_STATUS_CHANGE':
          console.log('Sync status changed:', payload);
          break;
      }
    };

    return () => {
      channel.close();
    };
  }, [queryClient]);
}
