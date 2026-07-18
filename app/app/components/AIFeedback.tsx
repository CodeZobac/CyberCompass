'use client';

import { useEffect, useCallback } from 'react';
import { useParams } from 'next/navigation';
import { Challenge, ChallengeOption } from '@lib/types';
import { useAIFeedback } from '@lib/hooks/useAIFeedback';

interface AIFeedbackProps {
  challenge: Challenge | null;
  selectedOption: ChallengeOption | null;
  correctOption: ChallengeOption | null;
  isAnswered: boolean;
}

export function AIFeedback({
  challenge,
  selectedOption,
  correctOption,
  isAnswered,
}: AIFeedbackProps) {
  const params = useParams();
  const { feedback, isStreaming, error, evaluate, reset } = useAIFeedback();

  const generateFallbackFeedback = useCallback(() => {
    if (selectedOption?.is_correct) {
      return `Great job! You correctly selected "${selectedOption?.content}". This demonstrates your understanding of this cybersecurity concept.`;
    }
    return `The correct answer is "${correctOption?.content}". Understanding the difference between your selected answer and the correct one will help deepen your cybersecurity knowledge.`;
  }, [selectedOption, correctOption]);

  useEffect(() => {
    if (!isAnswered || !selectedOption || !correctOption || !challenge) {
      return;
    }

    evaluate({
      selectedOption: selectedOption.content,
      correctOption: correctOption.content,
      challengeTitle: challenge.title,
      challengeDescription: challenge.description,
      locale: params.locale as string,
    });
  }, [isAnswered, selectedOption, correctOption, challenge, params.locale, evaluate]);

  useEffect(() => {
    if (!isAnswered) {
      reset();
    }
  }, [isAnswered, reset]);

  const handleRetry = () => {
    if (selectedOption && correctOption && challenge) {
      evaluate({
        selectedOption: selectedOption.content,
        correctOption: correctOption.content,
        challengeTitle: challenge.title,
        challengeDescription: challenge.description,
        locale: params.locale as string,
      });
    }
  };

  if (!isAnswered) {
    return null;
  }

  const displayText = feedback || (error ? generateFallbackFeedback() : '');

  return (
    <div className="mt-6 p-5 border-2 border-black rounded-lg bg-white">
      <h3 className="text-lg font-bold mb-2 flex items-center">
        <span className="mr-2">🤖</span>
        AI Assistant Feedback
      </h3>

      {isStreaming && (
        <div className="flex items-center space-x-2">
          <div className="animate-pulse h-3 w-3 rounded-full bg-black"></div>
          <div className="animate-pulse h-3 w-3 rounded-full bg-black" style={{ animationDelay: '0.2s' }}></div>
          <div className="animate-pulse h-3 w-3 rounded-full bg-black" style={{ animationDelay: '0.4s' }}></div>
          <span className="ml-2">Generating feedback...</span>
        </div>
      )}

      {error && !isStreaming && (
        <div className="text-red-600 mb-3">
          {error}
          <button
            onClick={handleRetry}
            className="ml-3 px-3 py-1 text-sm bg-black text-white rounded-md hover:bg-gray-800"
          >
            Retry
          </button>
        </div>
      )}

      {!isStreaming && (
        <div className="prose max-w-none min-h-[60px]">
          {displayText || ' '}
        </div>
      )}
    </div>
  );
}
