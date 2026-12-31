import { HttpErrorResponse } from '@angular/common/http';
import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { NonNullableFormBuilder, ReactiveFormsModule, Validators } from '@angular/forms';
import { Router } from '@angular/router';

import { SessionService } from '../../core/auth/session.service';

/** Fallback block length when `Retry-After` is missing (backend blocks for 15 min). */
const DEFAULT_RETRY_MINUTES = 15;

/** Login screen: a single password field for the owner. */
@Component({
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ReactiveFormsModule],
  selector: 'app-login-page',
  styleUrl: './login.page.scss',
  templateUrl: './login.page.html',
})
export class LoginPage {
  readonly #session = inject(SessionService);
  readonly #router = inject(Router);

  /** Page to return to after logging in (query param bound by the router). */
  readonly returnUrl = input<string | undefined>();

  readonly form = inject(NonNullableFormBuilder).group({
    password: ['', [Validators.required, Validators.maxLength(256)]],
  });
  /** Whether a login request is in flight. */
  readonly submitting = signal(false);
  /** Error shown under the form, or `null`. */
  readonly error = signal<string | null>(null);

  /** Sends the password; on success navigates to `returnUrl` or home. */
  async submit(): Promise<void> {
    if (this.form.invalid || this.submitting()) {
      this.form.markAllAsTouched();
      return;
    }
    this.submitting.set(true);
    this.error.set(null);
    try {
      await this.#session.login(this.form.getRawValue().password);
      await this.#router.navigateByUrl(this.#safeReturnUrl());
    } catch (error: unknown) {
      this.form.controls.password.reset();
      this.error.set(errorMessage(error));
    } finally {
      this.submitting.set(false);
    }
  }

  /** Accepts only in-app paths to avoid open redirects. */
  #safeReturnUrl(): string {
    const url = this.returnUrl();
    return url?.startsWith('/') && !url.startsWith('//') && !url.startsWith('/login') ? url : '/';
  }
}

/**
 * Maps a login failure to the message shown to the user.
 *
 * @param error rejection from {@link SessionService.login}
 * @returns user-facing message in Spanish
 */
function errorMessage(error: unknown): string {
  if (error instanceof HttpErrorResponse) {
    if (error.status === 401) {
      return 'Contraseña incorrecta.';
    }
    if (error.status === 429) {
      const seconds = Number(error.headers.get('Retry-After'));
      const minutes = seconds > 0 ? Math.ceil(seconds / 60) : DEFAULT_RETRY_MINUTES;
      return `Demasiados intentos. Vuelve a probar en ${minutes} min.`;
    }
  }
  return 'No se ha podido iniciar sesión. Inténtalo de nuevo.';
}
