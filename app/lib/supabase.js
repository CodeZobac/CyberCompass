/**
 * DEPRECATED: Supabase has been removed from this project.
 * All data access now goes through the Rust backend service via backendProxy.ts.
 * This file is kept only to avoid breaking legacy imports during migration.
 * TODO: Remove this file once lib/challenges.ts is fully migrated.
 */

// Export a null client — callers that still use this should be migrated.
export const supabase = null;
