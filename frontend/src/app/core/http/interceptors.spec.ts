import { HttpClient, provideHttpClient, withInterceptors } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';
import { signal } from '@angular/core';
import { TestBed } from '@angular/core/testing';
import { Router, provideRouter } from '@angular/router';
import { firstValueFrom } from 'rxjs';

import { SessionService } from '../auth/session.service';
import { FormDraftService } from '../forms/form-draft.service';
import { CSRF_HEADER, authErrorInterceptor, csrfInterceptor } from './interceptors';

describe('HTTP interceptors', () => {
  const csrfToken = signal<string | null>('token');
  const clear = vi.fn();
  const saveAll = vi.fn();
  let http: HttpClient;
  let backend: HttpTestingController;
  let navigate: ReturnType<typeof vi.spyOn>;

  beforeEach(() => {
    csrfToken.set('token');
    clear.mockReset();
    saveAll.mockReset();
    TestBed.configureTestingModule({
      providers: [
        provideRouter([]),
        provideHttpClient(withInterceptors([csrfInterceptor, authErrorInterceptor])),
        provideHttpClientTesting(),
        { provide: SessionService, useValue: { csrfToken, clear } },
        { provide: FormDraftService, useValue: { saveAll } },
      ],
    });
    http = TestBed.inject(HttpClient);
    backend = TestBed.inject(HttpTestingController);
    navigate = vi.spyOn(TestBed.inject(Router), 'navigate').mockResolvedValue(true);
  });

  afterEach(() => backend.verify());

  describe('csrfInterceptor', () => {
    it.each(['POST', 'PUT', 'PATCH', 'DELETE'])('adds the token to %s', (method) => {
      http.request(method, '/v1/abono-settings').subscribe();

      const request = backend.expectOne('/v1/abono-settings').request;
      expect(request.headers.get(CSRF_HEADER)).toBe('token');
    });

    it('leaves reads untouched', () => {
      http.get('/v1/cities').subscribe();

      expect(backend.expectOne('/v1/cities').request.headers.has(CSRF_HEADER)).toBe(false);
    });

    it('sends nothing without a session', () => {
      csrfToken.set(null);
      http.post('/v1/abono-settings', {}).subscribe();

      expect(backend.expectOne('/v1/abono-settings').request.headers.has(CSRF_HEADER)).toBe(false);
    });

    it.each(['https://evil.example/x', '//evil.example/x'])(
      'never leaks the token to %s',
      (url) => {
        http.post(url, {}).subscribe();

        expect(backend.expectOne(url).request.headers.has(CSRF_HEADER)).toBe(false);
      },
    );
  });

  describe('authErrorInterceptor', () => {
    it('saves drafts and redirects to login on 401', async () => {
      const response = firstValueFrom(http.get('/v1/trip-plans'));

      backend.expectOne('/v1/trip-plans').flush(null, { status: 401, statusText: 'Unauthorized' });

      await expect(response).rejects.toMatchObject({ status: 401 });
      expect(saveAll).toHaveBeenCalledOnce();
      expect(clear).toHaveBeenCalledOnce();
      expect(navigate).toHaveBeenCalledWith(['/login'], { queryParams: { returnUrl: '/' } });
    });

    it('lets session endpoints handle their own 401', async () => {
      const response = firstValueFrom(http.post('/v1/sessions', { password: 'x' }));

      backend.expectOne('/v1/sessions').flush(null, { status: 401, statusText: 'Unauthorized' });

      await expect(response).rejects.toMatchObject({ status: 401 });
      expect(navigate).not.toHaveBeenCalled();
      expect(clear).not.toHaveBeenCalled();
    });

    it('passes other errors through', async () => {
      const response = firstValueFrom(http.get('/v1/trip-plans'));

      backend.expectOne('/v1/trip-plans').flush(null, { status: 500, statusText: 'Server Error' });

      await expect(response).rejects.toMatchObject({ status: 500 });
      expect(navigate).not.toHaveBeenCalled();
    });
  });
});
