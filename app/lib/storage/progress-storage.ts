'use client';

import { openDB, DBSchema, IDBPDatabase } from 'idb';

// Define the database schema
interface ProgressDB extends DBSchema {
  progress: {
    key: string;
    value: {
      challengeId: string;
      selectedOptionId?: string;
      isCompleted: boolean;
      completedAt?: string;
      createdAt: string;
      updatedAt: string;
      sessionId: string;
      clientEventId?: string;
      deviceId?: string;
    };
  };
  metadata: {
    key: string;
    value: any;
  };
}

class ProgressStorage {
  private db: IDBPDatabase<ProgressDB> | null = null;
  private dbName = 'cybercompass-progress';
  private dbVersion = 3;

  async init(): Promise<void> {
    try {
      this.db = await openDB<ProgressDB>(this.dbName, this.dbVersion, {
        upgrade(db) {
          // Create progress store
          if (!db.objectStoreNames.contains('progress')) {
            db.createObjectStore('progress', { keyPath: 'challengeId' });
          }

          // Offline mutations are no longer supported; remove the legacy queue.
          const legacyDb = db as unknown as { objectStoreNames: DOMStringList; deleteObjectStore(name: string): void };
          if (legacyDb.objectStoreNames.contains('syncQueue')) {
            legacyDb.deleteObjectStore('syncQueue');
          }

          // Create metadata store
          if (!db.objectStoreNames.contains('metadata')) {
            db.createObjectStore('metadata', { keyPath: 'key' });
          }
        },
      });
      localStorage.removeItem('sync_queue');
    } catch (error) {
      console.warn('IndexedDB not available, falling back to localStorage:', error);
    }
  }

  // Save progress with IndexedDB + localStorage fallback
  async saveProgress(challengeId: string, progressData: {
    selectedOptionId?: string;
    isCompleted: boolean;
    completedAt?: string;
    sessionId: string;
    clientEventId?: string;
    deviceId?: string;
  }): Promise<void> {
    const progress = {
      challengeId,
      ...progressData,
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    };

    try {
      if (this.db) {
        await this.db.put('progress', progress);
      } else {
        throw new Error('IndexedDB not available');
      }
    } catch (error) {
      // Fallback to localStorage
      console.warn('IndexedDB failed, using localStorage:', error);
      localStorage.setItem(
        `progress_${challengeId}`,
        JSON.stringify(progress)
      );
    }
  }

  // Get progress for a specific challenge
  async getProgress(challengeId: string): Promise<any | null> {
    try {
      if (this.db) {
        return await this.db.get('progress', challengeId) || null;
      } else {
        throw new Error('IndexedDB not available');
      }
    } catch (error) {
      // Fallback to localStorage
      const stored = localStorage.getItem(`progress_${challengeId}`);
      return stored ? JSON.parse(stored) : null;
    }
  }

  // Get all progress for current session
  async getAllProgress(sessionId: string): Promise<any[]> {
    try {
      if (this.db) {
        const allProgress = await this.db.getAll('progress');
        return allProgress.filter(p => p.sessionId === sessionId);
      } else {
        throw new Error('IndexedDB not available');
      }
    } catch (error) {
      // Fallback to localStorage
      const progressItems: any[] = [];
      for (let i = 0; i < localStorage.length; i++) {
        const key = localStorage.key(i);
        if (key?.startsWith('progress_')) {
          const stored = localStorage.getItem(key);
          if (stored) {
            const progress = JSON.parse(stored);
            if (progress.sessionId === sessionId) {
              progressItems.push(progress);
            }
          }
        }
      }
      return progressItems;
    }
  }

  // Clear all progress for current session
  async clearProgress(sessionId: string): Promise<void> {
    try {
      if (this.db) {
        const allProgress = await this.db.getAll('progress');
        const sessionProgress = allProgress.filter(p => p.sessionId === sessionId);
        
        for (const progress of sessionProgress) {
          await this.db.delete('progress', progress.challengeId);
        }
      } else {
        throw new Error('IndexedDB not available');
      }
    } catch (error) {
      // Fallback to localStorage
      const keysToRemove: string[] = [];
      for (let i = 0; i < localStorage.length; i++) {
        const key = localStorage.key(i);
        if (key?.startsWith('progress_')) {
          const stored = localStorage.getItem(key);
          if (stored) {
            const progress = JSON.parse(stored);
            if (progress.sessionId === sessionId) {
              keysToRemove.push(key);
            }
          }
        }
      }
      
      keysToRemove.forEach(key => localStorage.removeItem(key));
    }
  }

  // Save metadata
  async saveMetadata(key: string, value: any): Promise<void> {
    try {
      if (this.db) {
        await this.db.put('metadata', { key, value });
      } else {
        throw new Error('IndexedDB not available');
      }
    } catch (error) {
      localStorage.setItem(`metadata_${key}`, JSON.stringify(value));
    }
  }

  // Get metadata
  async getMetadata(key: string): Promise<any | null> {
    try {
      if (this.db) {
        const result = await this.db.get('metadata', key);
        return result?.value || null;
      } else {
        throw new Error('IndexedDB not available');
      }
    } catch (error) {
      const stored = localStorage.getItem(`metadata_${key}`);
      return stored ? JSON.parse(stored) : null;
    }
  }
}

// Singleton instance
export const progressStorage = new ProgressStorage();
