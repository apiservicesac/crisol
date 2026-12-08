import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ApiError } from '../../core/api/apiError';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import type { SecondFactorChallenge } from '../../core/api/types/secondFactorChallenge';
import { SessionStore } from '../../core/session/sessionStore';
import { Button } from '../../design/button/button';
import { injectQuery } from '@tanstack/angular-query';
import { BrandApi } from '../../core/api/brandApi';
import { AuthAlert } from '../../design/authAlert/authAlert';
import { AuthCard } from '../../design/authCard/authCard';
import { AuthInput } from '../../design/input/authInput';
import { PasswordInput } from '../../design/passwordInput/passwordInput';
import { SecondFactorForm } from './secondFactorForm';

/**
 * `/login`: the company's card on the dot grid with the login and the password (shown on demand, Caps Lock
 * warned), then the second factor when one is due.
 */
@Component({
  selector: 'crisol-login-page',
  imports: [AuthAlert, AuthCard, AuthInput, Button, PasswordInput, RouterLink, SecondFactorForm, TranslocoPipe],
  templateUrl: './loginPage.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LoginPage {
  private readonly sessionStore = inject(SessionStore);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  readonly redirect = input<string>();

  private readonly brandApi = inject(BrandApi);
  protected readonly brand = injectQuery(() => this.brandApi.brandQuery());
  protected readonly login = signal('');
  protected readonly password = signal('');
  protected readonly submitting = signal(false);
  protected readonly errorMessage = signal<string | null>(null);
  /** The second factor the password step asked for, until it is given. */
  protected readonly secondFactor = signal<SecondFactorChallenge | null>(null);

  protected inputValue(event: Event): string {
    return event.target instanceof HTMLInputElement ? event.target.value : '';
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    this.submitting.set(true);
    this.errorMessage.set(null);
    try {
      const secondFactor = await this.sessionStore.login(this.login(), this.password());
      if (secondFactor !== null) {
        this.password.set('');
        this.secondFactor.set(secondFactor);
        return;
      }
      await this.enter();
    } catch (error) {
      this.errorMessage.set(
        error instanceof ApiError && error.isUnauthorized
          ? this.transloco.translate('login.wrongCredentials')
          : this.errorReporter.describe(error),
      );
    } finally {
      this.submitting.set(false);
    }
  }

  protected async enter(): Promise<void> {
    const target = this.redirect();
    await this.router.navigateByUrl(target?.startsWith('/') && !target.startsWith('/login') ? target : '/crisol');
  }
}
