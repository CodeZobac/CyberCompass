/**
 * DEPRECATED: These functions previously queried Supabase directly.
 * All challenge and progress data is now served by the Rust backend service.
 * Use the API routes under /app/api/challenges/ and /app/api/progress/ instead,
 * or the lib/services/ hooks that call them.
 *
 * TODO: Remove this file once all call-sites have been confirmed gone.
 */

import { Challenge, ChallengeCategory, UserChallengeProgress } from './types';

export async function getAllChallengeCategories(): Promise<ChallengeCategory[]> {
  console.warn('getAllChallengeCategories: deprecated, use backend API');
  return [];
}

export async function getChallengeCategory(_slug: string): Promise<ChallengeCategory | null> {
  console.warn('getChallengeCategory: deprecated, use backend API');
  return null;
}

export async function getChallengesByCategorySlug(
  _slug: string,
  _locale: string = 'en',
): Promise<Challenge[]> {
  console.warn('getChallengesByCategorySlug: deprecated, use backend API');
  return [];
}

export async function getChallenge(
  _id: string,
  _locale: string = 'en',
): Promise<Challenge | null> {
  console.warn('getChallenge: deprecated, use backend API');
  return null;
}

export async function recordChallengeProgress(
  _userId: string,
  _challengeId: string,
  _selectedOptionId: string,
): Promise<{ isCorrect: boolean; correctOptionId?: string }> {
  console.warn('recordChallengeProgress: deprecated, use backend API');
  return { isCorrect: false };
}

export async function getUserChallengeProgress(
  _userId: string,
): Promise<UserChallengeProgress[]> {
  console.warn('getUserChallengeProgress: deprecated, use backend API');
  return [];
}

export async function getUserProgressForChallenge(
  _userId: string,
  _challengeId: string,
): Promise<UserChallengeProgress | null> {
  console.warn('getUserProgressForChallenge: deprecated, use backend API');
  return null;
}
