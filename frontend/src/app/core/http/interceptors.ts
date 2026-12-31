import { HttpErrorResponse, HttpInterceptorFn, HttpRequest } from '@angular/common/http';
import { inject } from '@angular/core';
import { Router } from '@angular/router';
import { catchError, throwError } from 'rxjs';

import { SessionService, SESSIONS_URL } from '../auth/session.service';
import { FormDraftService } from '../forms/form-draft.service';

/** Header carrying the session CSRF token (contract `CsrfHeader`). */
export const CSRF_HEADER = 'X-CSRF-Token';

const SAFE_METHODS = new Set(['GET', 'HEAD', 'OPTIONS']);

/** Only same-origin relative URLs may receive the token. */
function isSameOrigin(url: string): boolean {
  return url.startsWith('/') && !url.startsWith('//');
}

/** Adds `X-CSRF-Token` to every same-origin non-GET request when a session exists. */
export const csrfInterceptor: HttpInterceptorFn = (request, next) => {
  const token = inject(SessionService).csrfToken();
  if (token === null || SAFE_METHODS.has(request.method) || !isSameOrigin(request.url)) {
    return next(request);
  }
  return next(request.clone({ setHeaders: { [CSRF_HEADER]: token } }));
};

/** Session endpoints report their own 401s (wrong password, no session yet). */
function isSessionRequest(request: HttpRequest<unknown>): boolean {
  return request.url.startsWith(SESSIONS_URL);
}

/**
 * On a `401` from the API (expired session), saves the form drafts, forgets
 * the session and sends the user to `/login`, keeping the current URL.
 */
export const authErrorInterceptor: HttpInterceptorFn = (request, next) => {
  const session = inject(SessionService);
  const drafts = inject(FormDraftService);
  const router = inject(Router);
  return next(request).pipe(
    catchError((error: unknown) => {
      if (
        error instanceof HttpErrorResponse &&
        error.status === 401 &&
        !isSessionRequest(request)
      ) {
        drafts.saveAll();
        session.clear();
        void router.navigate(['/login'], { queryParams: { returnUrl: router.url } });
      }
      return throwError(() => error);
    }),
  );
};
