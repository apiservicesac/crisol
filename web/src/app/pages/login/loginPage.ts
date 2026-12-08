import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { FieldLabel } from '../../design/fieldLabel/fieldLabel';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ApiError } from '../../core/api/apiError';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import type { SecondFactorChallenge } from '../../core/api/types/secondFactorChallenge';
import { SessionStore } from '../../core/session/sessionStore';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { Input } from '../../design/input/input';
import { SecondFactorForm } from './secondFactorForm';

@Component({
  selector: 'crisol-login-page',
  imports: [FieldLabel, Button, Icon, Input, RouterLink, SecondFactorForm, TranslocoPipe],
  templateUrl: './loginPage.html',
  host: { class: 'grid min-h-dvh bg-surface md:grid-cols-2' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LoginPage {
  private readonly sessionStore = inject(SessionStore);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  readonly redirect = input<string>();

  protected readonly decorativeTiles = Array.from({ length: 16 }, (_, index) => index);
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
