import { HttpErrorResponse, HttpHeaders } from '@angular/common/http';
import { ComponentFixture, TestBed } from '@angular/core/testing';
import { Router } from '@angular/router';

import { SessionService } from '../../core/auth/session.service';
import { LoginPage } from './login.page';

describe('LoginPage', () => {
  const login = vi.fn<(password: string) => Promise<void>>();
  let fixture: ComponentFixture<LoginPage>;
  let navigateByUrl: ReturnType<typeof vi.fn>;

  function element(): HTMLElement {
    return fixture.nativeElement as HTMLElement;
  }

  async function submit(password: string): Promise<void> {
    const input = element().querySelector('input') as HTMLInputElement;
    input.value = password;
    input.dispatchEvent(new Event('input'));
    await fixture.componentInstance.submit();
    fixture.detectChanges();
  }

  function httpError(status: number, retryAfter?: string): HttpErrorResponse {
    const headers = retryAfter ? new HttpHeaders({ 'Retry-After': retryAfter }) : undefined;
    return new HttpErrorResponse({ status, headers });
  }

  beforeEach(() => {
    login.mockReset().mockResolvedValue(undefined);
    navigateByUrl = vi.fn().mockResolvedValue(true);
    TestBed.configureTestingModule({
      imports: [LoginPage],
      providers: [
        { provide: SessionService, useValue: { login } },
        { provide: Router, useValue: { navigateByUrl } },
      ],
    });
    fixture = TestBed.createComponent(LoginPage);
    fixture.detectChanges();
  });

  it('logs in and goes home', async () => {
    await submit('correct horse');

    expect(login).toHaveBeenCalledWith('correct horse');
    expect(navigateByUrl).toHaveBeenCalledWith('/');
  });

  it('submits from the form', async () => {
    const input = element().querySelector('input') as HTMLInputElement;
    input.value = 'pw';
    input.dispatchEvent(new Event('input'));

    (element().querySelector('button') as HTMLButtonElement).click();
    await fixture.whenStable();

    expect(login).toHaveBeenCalledWith('pw');
  });

  it('returns to the requested page', async () => {
    fixture.componentRef.setInput('returnUrl', '/search?x=1');

    await submit('pw');

    expect(navigateByUrl).toHaveBeenCalledWith('/search?x=1');
  });

  it.each(['https://evil.example', '//evil.example', '/login'])(
    'ignores unsafe returnUrl %s',
    async (url) => {
      fixture.componentRef.setInput('returnUrl', url);

      await submit('pw');

      expect(navigateByUrl).toHaveBeenCalledWith('/');
    },
  );

  it('does not submit an empty password', async () => {
    await submit('');

    expect(login).not.toHaveBeenCalled();
  });

  it.each([
    [httpError(401), 'Contraseña incorrecta.'],
    [httpError(429, '900'), 'Demasiados intentos. Vuelve a probar en 15 min.'],
    [httpError(429, '61'), 'Demasiados intentos. Vuelve a probar en 2 min.'],
    [httpError(429), 'Demasiados intentos. Vuelve a probar en 15 min.'],
    [httpError(500), 'No se ha podido iniciar sesión. Inténtalo de nuevo.'],
    [new Error('offline'), 'No se ha podido iniciar sesión. Inténtalo de nuevo.'],
  ])('shows an error for %o', async (error, message) => {
    login.mockRejectedValue(error);

    await submit('wrong');

    expect(element().querySelector('[role=alert]')?.textContent?.trim()).toBe(message);
    expect((element().querySelector('input') as HTMLInputElement).value).toBe('');
    expect(navigateByUrl).not.toHaveBeenCalled();
  });

  it('disables the button while submitting', async () => {
    let resolve!: () => void;
    login.mockReturnValue(new Promise<void>((r) => (resolve = r)));
    const input = element().querySelector('input') as HTMLInputElement;
    input.value = 'pw';
    input.dispatchEvent(new Event('input'));

    const pending = fixture.componentInstance.submit();
    fixture.detectChanges();
    const button = element().querySelector('button') as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(button.textContent?.trim()).toBe('Entrando…');

    await fixture.componentInstance.submit();
    expect(login).toHaveBeenCalledOnce();

    resolve();
    await pending;
    fixture.detectChanges();
    expect(button.disabled).toBe(false);
  });
});
