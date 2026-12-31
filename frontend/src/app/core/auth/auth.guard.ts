import { inject } from '@angular/core';
import { CanActivateFn, Router } from '@angular/router';

import { SessionService } from './session.service';

/**
 * Lets the route through only with an active session; otherwise redirects to
 * `/login`, remembering the requested URL in `returnUrl`.
 */
export const authGuard: CanActivateFn = async (_route, state) => {
  const session = inject(SessionService);
  const router = inject(Router);
  if (session.authenticated()) {
    return true;
  }
  const active = await session.refresh().catch(() => false);
  return active || router.createUrlTree(['/login'], { queryParams: { returnUrl: state.url } });
};
