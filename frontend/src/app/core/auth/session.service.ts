import { HttpClient, HttpErrorResponse } from '@angular/common/http';
import { Injectable, computed, inject, signal } from '@angular/core';
import { firstValueFrom } from 'rxjs';

import type { components } from '../api/schema';

type LoginRequest = components['schemas']['LoginRequest'];
type SessionInfo = components['schemas']['SessionInfo'];

/** Session API paths (contract `/v1/sessions`). */
export const SESSIONS_URL = '/v1/sessions';
export const CURRENT_SESSION_URL = '/v1/sessions/current';

/**
 * Owner session state. The cookie is HttpOnly, so the client only knows it is
 * authenticated once `GET /v1/sessions/current` returns the CSRF token.
 */
@Injectable({ providedIn: 'root' })
export class SessionService {
  readonly #http = inject(HttpClient);
  readonly #csrfToken = signal<string | null>(null);

  /** CSRF token of the current session, or `null` when logged out. */
  readonly csrfToken = this.#csrfToken.asReadonly();
  /** Whether a session is known to be active. */
  readonly authenticated = computed(() => this.#csrfToken() !== null);

  /** Logs in and loads the CSRF token. Rejects with the HTTP error (401, 429…). */
  async login(password: string): Promise<void> {
    const body: LoginRequest = { password };
    await firstValueFrom(this.#http.post<void>(SESSIONS_URL, body));
    await this.refresh();
  }

  /** Asks the server for the current session; `false` when there is none (401). */
  async refresh(): Promise<boolean> {
    try {
      const info = await firstValueFrom(this.#http.get<SessionInfo>(CURRENT_SESSION_URL));
      this.#csrfToken.set(info.csrfToken);
      return true;
    } catch (error) {
      this.clear();
      if (error instanceof HttpErrorResponse && error.status === 401) {
        return false;
      }
      throw error;
    }
  }

  /** Closes the session on the server and forgets it locally. */
  async logout(): Promise<void> {
    try {
      await firstValueFrom(this.#http.delete<void>(CURRENT_SESSION_URL));
    } finally {
      this.clear();
    }
  }

  /** Forgets the session locally (e.g. after a 401). */
  clear(): void {
    this.#csrfToken.set(null);
  }
}
