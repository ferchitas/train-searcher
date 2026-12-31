import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { TestBed } from '@angular/core/testing';

import { CURRENT_SESSION_URL, SESSIONS_URL, SessionService } from './session.service';

describe('SessionService', () => {
  let service: SessionService;
  let http: HttpTestingController;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    service = TestBed.inject(SessionService);
    http = TestBed.inject(HttpTestingController);
  });

  afterEach(() => http.verify());

  /** Lets pending promise continuations issue their next request. */
  const flushMicrotasks = () => new Promise((resolve) => setTimeout(resolve));

  it('starts logged out', () => {
    expect(service.authenticated()).toBe(false);
    expect(service.csrfToken()).toBeNull();
  });

  it('logs in and loads the csrf token', async () => {
    const done = service.login('secret');

    const login = http.expectOne(SESSIONS_URL);
    expect(login.request.method).toBe('POST');
    expect(login.request.body).toEqual({ password: 'secret' });
    login.flush(null, { status: 204, statusText: 'No Content' });
    await flushMicrotasks();
    http.expectOne(CURRENT_SESSION_URL).flush({ csrfToken: 'token' });
    await done;

    expect(service.authenticated()).toBe(true);
    expect(service.csrfToken()).toBe('token');
  });

  it('propagates login errors without a session', async () => {
    const done = service.login('wrong');

    http
      .expectOne(SESSIONS_URL)
      .flush(
        { error: { code: 'IN_ACCESS_001', message: 'x' } },
        { status: 401, statusText: 'Unauthorized' },
      );

    await expect(done).rejects.toMatchObject({ status: 401 });
    expect(service.authenticated()).toBe(false);
  });

  it('refresh reports a missing session as false', async () => {
    const done = service.refresh();

    http.expectOne(CURRENT_SESSION_URL).flush(null, { status: 401, statusText: 'Unauthorized' });

    await expect(done).resolves.toBe(false);
    expect(service.authenticated()).toBe(false);
  });

  it('refresh rethrows unexpected errors', async () => {
    const done = service.refresh();

    http.expectOne(CURRENT_SESSION_URL).flush(null, { status: 500, statusText: 'Server Error' });

    await expect(done).rejects.toMatchObject({ status: 500 });
    expect(service.authenticated()).toBe(false);
  });

  it('logout closes the session even if the server fails', async () => {
    const refreshed = service.refresh();
    http.expectOne(CURRENT_SESSION_URL).flush({ csrfToken: 'token' });
    await refreshed;

    const done = service.logout();
    const logout = http.expectOne(CURRENT_SESSION_URL);
    expect(logout.request.method).toBe('DELETE');
    logout.flush(null, { status: 500, statusText: 'Server Error' });

    await expect(done).rejects.toBeDefined();
    expect(service.authenticated()).toBe(false);
  });

  it('logout succeeds with 204', async () => {
    const done = service.logout();

    http.expectOne(CURRENT_SESSION_URL).flush(null, { status: 204, statusText: 'No Content' });

    await expect(done).resolves.toBeUndefined();
  });
});
