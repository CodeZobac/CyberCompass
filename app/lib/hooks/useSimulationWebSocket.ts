'use client';

import { useCallback, useEffect, useRef, useState } from 'react';

export type SimulationRole = 'victim' | 'attacker' | 'mediator';
export type FeedAction = 'scroll_past' | 'report' | 'like' | 'share';
export interface FeedPost {
  id: string;
  sequence: number;
  total: number;
  author: string;
  handle: string;
  body: string;
  topic: string;
}
export interface CalibrationReport {
  overall_score: number;
  outcome_effectiveness: number;
  deescalation_and_proportionality: number;
  support_for_affected_person: number;
  situational_accuracy: number;
  consent_and_boundaries: number;
  safe_resolution: boolean;
  user_contributed_harm: boolean;
  has_constructive_moment: boolean;
  strongest_moment: string;
  strongest_reason: string;
  missed_opportunity: string;
  missed_reason: string;
  improved_rewrites: string[];
  strategy: string;
  terminal_state: string;
}
export type SimulationEvent =
  | { event: 'role_changed'; data: { role: SimulationRole } }
  | { event: 'text_delta'; data: { role: SimulationRole; text: string; messageId: string } }
  | { event: 'intervention_required'; data: { prompt: string; intensity: number } }
  | { event: 'evaluation'; data: { score: number; sentiment: string; feedback: string; difficulty: number; intensity: number } }
  | { event: 'turn_state'; data: { turn: number; difficulty: number; intensity: number } }
  | { event: 'safety_pause'; data: { category: string; level: 'conduct' | 'critical'; guidance: string } }
  | { event: 'simulation_complete'; data: { reason: string; interventionCount: number; report: CalibrationReport } }
  | { event: 'turn_complete'; data: Record<string, never> }
  | { event: 'feed_post'; data: FeedPost }
  | { event: 'comment_delta'; data: { postId: string; commentId: string; author: string; text: string } }
  | { event: 'post_ready'; data: { postId: string; sequence: number } }
  | { event: 'impact_update'; data: { postId: string; sequence: number; credibility: 'misleading' | 'credible' | 'ambiguous'; action: FeedAction; baseScore: number; streak: number; streakBonus: number; itemScore: number; amplificationDelta: number; elapsedMs: number; feedback: string; explanation: string; cues: string[] } }
  | { event: 'disinformation_complete'; data: { postCount: number; overallScore: number; longestStreak: number; harmfulAmplification: number } }
  | { event: 'text_delta'; data: { channel: 'deepfake_feedback' | 'personal_media_analysis'; attemptId: string; text: string; isFinished: boolean } }
  | { event: 'error'; data: { text: string; recoverable?: boolean } };

interface Options {
  sessionId: string | null;
  onEvent: (message: SimulationEvent) => void;
}

export function useSimulationWebSocket({ sessionId, onEvent }: Options) {
  const socketRef = useRef<WebSocket | null>(null);
  const callbackRef = useRef(onEvent);
  const [status, setStatus] = useState<'connecting' | 'connected' | 'offline'>('connecting');

  useEffect(() => { callbackRef.current = onEvent; }, [onEvent]);

  useEffect(() => {
    if (!sessionId) return;
    setStatus('connecting');
    const defaultUrl = `${window.location.protocol === 'https:' ? 'wss' : 'ws'}://${window.location.hostname}:8081/ws`;
    const configuredUrl = process.env.NEXT_PUBLIC_ZEROCLAW_WS_URL || process.env.NEXT_PUBLIC_ZCLAW_WS_URL || defaultUrl;
    const endpoint = new URL(configuredUrl);
    if (endpoint.pathname === '/' || endpoint.pathname === '') endpoint.pathname = '/ws';
    endpoint.searchParams.set('session_id', sessionId);
    const socket = new WebSocket(endpoint.toString());
    socketRef.current = socket;
    socket.onopen = () => setStatus('connected');
    socket.onmessage = (event) => {
      try { callbackRef.current(JSON.parse(event.data) as SimulationEvent); } catch { /* ignore malformed frames */ }
    };
    socket.onerror = () => {
      if (socketRef.current === socket) setStatus('offline');
    };
    socket.onclose = () => {
      if (socketRef.current === socket) setStatus('offline');
    };
    return () => { socket.close(); socketRef.current = null; };
  }, [sessionId]);

  const send = useCallback((event: string, data: Record<string, unknown>) => {
    if (socketRef.current?.readyState !== WebSocket.OPEN) return false;
    socketRef.current.send(JSON.stringify({ event, data: { ...data, sessionId } }));
    return true;
  }, [sessionId]);

  return { status, send };
}
