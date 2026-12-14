import { ChangeDetectionStrategy, Component, inject, signal } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { BrandApi } from '../../core/api/brandApi';
import type { SecondFactorChallenge } from '../../core/api/types/secondFactorChallenge';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { SessionStore } from '../../core/session/sessionStore';
import { AuthAlert } from '../../design/authAlert/authAlert';
import { AuthCard } from '../../design/authCard/authCard';
import { Button } from '../../design/button/button';
import { AuthInput } from '../../design/input/authInput';
import { PasswordInput } from '../../design/passwordInput/passwordInput';
import { PasswordStrength } from '../../design/passwordStrength/passwordStrength';
import { SecondFactorForm } from '../login/secondFactorForm';

@Component({
  selector: 'crisol-signup-page',
  imports: [
    AuthAlert,
    AuthCard,
    AuthInput,
    Button,
    PasswordInput,
    PasswordStrength,
    RouterLink,
    SecondFactorForm,
    TranslocoPipe,
  ],
  templateUrl: './signupPage.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SignupPage {
  private readonly sessionStore = inject(SessionStore);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly brandApi = inject(BrandApi);
  protected readonly brand = injectQuery(() => this.brandApi.brandQuery());
  protected readonly name = signal('');
  protected readonly email = signal('');
  protected readonly password = signal('');
  protected readonly submitting = signal(false);
  protected readonly errorMessage = signal<string | null>(null);
  protected readonly secondFactor = signal<SecondFactorChallenge | null>(null);

  protected inputValue(event: Event): string {
    return event.target instanceof HTMLInputElement ? event.target.value : '';
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    if (this.password().length < PasswordStrength.minimumLength) {
      this.errorMessage.set(this.transloco.translate('signup.tooShort', { count: PasswordStrength.minimumLength }));
      return;
    }
    this.submitting.set(true);
    this.errorMessage.set(null);
    try {
      const secondFactor = await this.sessionStore.signupFree(this.name(), this.email(), this.password());
      if (secondFactor !== null) {
        this.secondFactor.set(secondFactor);
        return;
      }
      await this.enter();
    } catch (error) {
      this.errorMessage.set(this.errorReporter.describe(error));
    } finally {
      this.submitting.set(false);
    }
  }

  protected async enter(): Promise<void> {
    await this.router.navigateByUrl('/crisol');
  }
}
