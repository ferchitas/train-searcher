import { signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import {
  ActivatedRouteSnapshot,
  Router,
  RouterStateSnapshot,
  UrlTree,
  provideRouter,
} from '@angular/router';

import { authGuard } from './auth.guard';
import { SessionService } from './session.service';

describe('authGuard', () => {
  const authenticated = signal(false);
  const refresh = vi.fn<() => Promise<boolean>>();

  beforeEach(() => {
    authenticated.set(false);
    refresh.mockReset();
    TestBed.configureTestingModule({
      providers: [
        provideRouter([]),
        { provide: SessionService, useValue: { authenticated, refresh } },
      ],
    });
  });

  const run = () =>
    TestBed.runInInjectionContext(() =>
      authGuard({} as ActivatedRouteSnapshot, { url: '/search?x=1' } as RouterStateSnapshot),
    );

  const serialize = (result: unknown) => TestBed.inject(Router).serializeUrl(result as UrlTree);

  it('passes when the session is already known', async () => {
    authenticated.set(true);

    await expect(run()).resolves.toBe(true);
    expect(refresh).not.toHaveBeenCalled();
  });

  it('passes when the server confirms the session', async () => {
    refresh.mockResolvedValue(true);

    await expect(run()).resolves.toBe(true);
  });

  it('redirects to login with the requested url', async () => {
    refresh.mockResolvedValue(false);

    expect(serialize(await run())).toBe('/login?returnUrl=%2Fsearch%3Fx%3D1');
  });

  it('redirects to login when the check fails', async () => {
    refresh.mockRejectedValue(new Error('offline'));

    expect(serialize(await run())).toBe('/login?returnUrl=%2Fsearch%3Fx%3D1');
  });
});
