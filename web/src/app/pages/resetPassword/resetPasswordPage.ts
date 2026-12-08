import { ChangeDetectionStrategy, Component, effect, inject, input, signal } from '@angular/core';
import { FieldLabel } from '../../design/fieldLabel/fieldLabel';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { SignupApi, type SignupInfo } from '../../core/api/signupApi';
import type { SecondFactorChallenge } from '../../core/api/types/secondFactorChallenge';
import { SessionStore } from '../../core/session/sessionStore';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { Input } from '../../design/input/input';
import { Skeleton } from '../../design/skeleton/skeleton';
import { SecondFactorForm } from '../login/secondFactorForm';

/**
 * `/reset-password`, Odoo's `/web/reset_password` and `/web/signup`: with the `token` of an invitation or reset link,
 * whose account it opens and the new password twice, which logs the user in (through their second factor when they
 * have one); without one, a login or an email to send a reset link to.
 */
@Component({
  selector: 'crisol-reset-password-page',
  imports: [FieldLabel, Button, Icon, Input, RouterLink, SecondFactorForm, Skeleton, TranslocoPipe],
  templateUrl: './resetPasswordPage.html',
  host: { class: 'grid min-h-dvh place-items-center bg-canvas p-4' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ResetPasswordPage {
  static readonly minimumLength = 8;

  private readonly signupApi = inject(SignupApi);
  private readonly router = inject(Router);
  private readonly sessionStore = inject(SessionStore);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  /** The `token` query parameter of the link. */
  readonly token = input<string>();

  protected readonly info = signal<SignupInfo | null>(null);
  protected readonly checking = signal(false);
  protected readonly newPassword = signal('');
  protected readonly confirmedPassword = signal('');
  protected readonly loginValue = signal('');
  protected readonly submitting = signal(false);
  protected readonly requested = signal(false);
  protected readonly errorMessage = signal<string | null>(null);
  /** The second factor the new password still needs, until it is given. */
  protected readonly secondFactor = signal<SecondFactorChallenge | null>(null);

  constructor() {
    effect(() => {
      const token = this.token();
      if (token) {
        void this.check(token);
      }
    });
  }

  private async check(token: string): Promise<void> {
    this.checking.set(true);
    try {
      this.info.set(await this.signupApi.info(token));
    } catch {
      this.info.set(null);
    } finally {
      this.checking.set(false);
    }
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    this.errorMessage.set(null);
    const token = this.token();
    if (token && this.newPassword() !== this.confirmedPassword()) {
      this.errorMessage.set(this.transloco.translate('signup.mismatch'));
      return;
    }
    if (token && this.newPassword().length < ResetPasswordPage.minimumLength) {
      this.errorMessage.set(this.transloco.translate('signup.tooShort', { count: ResetPasswordPage.minimumLength }));
      return;
    }
    this.submitting.set(true);
    try {
      if (token) {
        const secondFactor = await this.sessionStore.signup(token, this.newPassword());
        if (secondFactor !== null) {
          this.secondFactor.set(secondFactor);
          return;
        }
        await this.enter();
      } else {
        await this.signupApi.requestReset(this.loginValue());
        this.requested.set(true);
      }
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
