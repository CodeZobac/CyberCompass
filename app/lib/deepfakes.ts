export type MediaKind = 'audio' | 'video';

export interface DeepfakeIndicator {
  id: string;
  label: string;
  tooltip: string;
}

export interface DeepfakeChallenge {
  id: string;
  title: string;
  description?: string;
  difficulty: number;
  orderIndex: number;
  media: {
    kind: MediaKind;
    url: string;
    mimeType: string;
    durationMs: number;
    timeLimitSeconds: number;
    transcript?: string;
    captionsUrl?: string;
  };
  options: Array<{ id: string; label: string }>;
  indicators: DeepfakeIndicator[];
}

export interface DeepfakeChallengeSet {
  challenges: DeepfakeChallenge[];
  recommendedDifficulty: number;
  confidenceScore: number | null;
  attemptCount: number;
}

export interface IndicatorResult {
  id: string;
  label: string;
  explanation: string;
}

export interface DeepfakeVerdictResult {
  attemptId: string;
  isCorrect: boolean;
  score: number;
  correctOptionId: string;
  confidenceScore: number;
  attemptCount: number;
  nextDifficulty: number;
  indicatorBreakdown: {
    correctlyIdentified: IndicatorResult[];
    missed: IndicatorResult[];
    falsePositives: IndicatorResult[];
  };
  deterministicSummary: string;
}
