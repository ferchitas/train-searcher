import { Injectable } from '@angular/core';

const PREFIX = 'ts:draft:';

/**
 * Keeps unsaved form values across a forced re-login: forms register a
 * snapshot function, the 401 handler saves them all to `sessionStorage`, and
 * the form takes its draft back once the user returns.
 */
@Injectable({ providedIn: 'root' })
export class FormDraftService {
  private readonly sources = new Map<string, () => unknown>();

  /** Registers the snapshot of form `key`; returns a function that unregisters it. */
  register(key: string, snapshot: () => unknown): () => void {
    this.sources.set(key, snapshot);
    return () => {
      if (this.sources.get(key) === snapshot) {
        this.sources.delete(key);
      }
    };
  }

  /** Saves every registered form to `sessionStorage` (best effort). */
  saveAll(): void {
    for (const [key, snapshot] of this.sources) {
      try {
        sessionStorage.setItem(PREFIX + key, JSON.stringify(snapshot()));
      } catch {
        // Storage full or disabled: the draft is simply lost.
      }
    }
  }

  /** Returns and removes the saved draft of form `key`, or `null`. */
  take<T>(key: string): T | null {
    try {
      const raw = sessionStorage.getItem(PREFIX + key);
      sessionStorage.removeItem(PREFIX + key);
      return raw === null ? null : (JSON.parse(raw) as T);
    } catch {
      return null;
    }
  }
}
