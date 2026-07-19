'use client';

import { useRef, useCallback, useState } from 'react';

export interface UseAIFeedbackOptions {
  wsUrl?: string;
  onChunk?: (text: string) => void;
  onFinished?: (fullText: string) => void;
  onError?: (error: string) => void;
}

export interface UseAIFeedbackResult {
  feedback: string;
  isStreaming: boolean;
  error: string | null;
  evaluate: (data: {
    selectedOption: string;
    correctOption: string;
    challengeTitle: string;
    challengeDescription?: string;
    locale: string;
  }) => void;
  reset: () => void;
}

export function useAIFeedback(options: UseAIFeedbackOptions = {}): UseAIFeedbackResult {
  const wsUrl = options.wsUrl || process.env.NEXT_PUBLIC_ZCLAW_WS_URL || 'ws://localhost:8081';
  const wsRef = useRef<WebSocket | null>(null);
  const [feedback, setFeedback] = useState('');
  const [isStreaming, setIsStreaming] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const accumulatedRef = useRef('');

  const reset = useCallback(() => {
    setFeedback('');
    setIsStreaming(false);
    setError(null);
    accumulatedRef.current = '';
  }, []);

  const evaluate = useCallback(
    (data: {
      selectedOption: string;
      correctOption: string;
      challengeTitle: string;
      challengeDescription?: string;
      locale: string;
    }) => {
      reset();

      if (wsRef.current) {
        wsRef.current.close();
      }

      setIsStreaming(true);

      const endpoint = new URL(wsUrl);
      if (endpoint.pathname === '/' || endpoint.pathname === '') endpoint.pathname = '/ws';
      const ws = new WebSocket(endpoint.toString());
      wsRef.current = ws;

      ws.onopen = () => {
        ws.send(
          JSON.stringify({
            event: 'evaluate_response',
            data,
          })
        );
      };

      ws.onmessage = (event) => {
        try {
          const msg = JSON.parse(event.data);

          if (msg.event === 'error') {
            setError(msg.data.text);
            setIsStreaming(false);
            options.onError?.(msg.data.text);
            ws.close();
            return;
          }

          if (msg.event === 'feedback_chunk') {
            if (msg.data.isFinished) {
              setIsStreaming(false);
              options.onFinished?.(accumulatedRef.current);
              ws.close();
              return;
            }

            accumulatedRef.current += (accumulatedRef.current ? ' ' : '') + msg.data.text;
            setFeedback(accumulatedRef.current);
            options.onChunk?.(msg.data.text);
          }
        } catch {
          setError('Failed to parse server message');
          setIsStreaming(false);
        }
      };

      ws.onerror = () => {
        setError('WebSocket connection error');
        setIsStreaming(false);
        options.onError?.('WebSocket connection error');
      };

      ws.onclose = () => {
        setIsStreaming(false);
        wsRef.current = null;
      };
    },
    [wsUrl, reset, options]
  );

  return { feedback, isStreaming, error, evaluate, reset };
}
