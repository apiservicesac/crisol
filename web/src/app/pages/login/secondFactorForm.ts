import {
  ChangeDetectionStrategy,
  Component,
  inject,
  input,
  linkedSignal,
  output,
  signal,
  viewChild,
} from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { SessionApi } from '../../core/api/sessionApi';
import type { SecondFactorKind } from '../../core/api/types/secondFactorChallenge';
import { SessionStore } from '../../core/session/sessionStore';
import { Button } from '../../design/button/button';
import { AuthAlert } from '../../design/authAlert/authAlert';
import { Checkbox } from '../../design/checkbox/checkbox';
import { CodeInput } from '../../design/codeInput/codeInput';

/**
 * The login's second step (Odoo's `auth_totp_form`): the six-digit code of the authenticator app, or of the email
 * `totp_mail` sent (which can be sent again), in six boxes that verify once full, and "Trust this device". Cancel
 * logs the pending session out.
 */
@Component({
  selector: 'crisol-second-factor-form',
  imports: [AuthAlert, Button, Checkbox, CodeInput, TranslocoPipe],
  templateUrl: './secondFactorForm.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SecondFactorForm {
  private readonly sessionStore = inject(SessionStore);
  private readonly sessionApi = inject(SessionApi);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly transloco = inject(TranslocoService);

  readonly kind = input.required<SecondFactorKind>();
  /** Why the code could not be sent when the password step asked for it. */
  readonly initialError = input<string | null>(null);
  readonly verified = output();
  readonly cancelled = output();

  protected readonly code = signal('');
  protected readonly remember = signal(false);
  protected readonly submitting = signal(false);
  protected readonly resent = signal(false);
  protected readonly errorMessage = linkedSignal(() => this.initialError());

  private readonly codeInput = viewChild.required(CodeInput);

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    await this.verify();
  }

  protected async verify(): Promise<void> {
    if (this.submitting()) {
      return;
    }
    if (this.code().length !== CodeInput.digitCount) {
      this.errorMessage.set(this.transloco.translate('login.secondFactor.incomplete'));
      return;
    }
    this.submitting.set(true);
    this.errorMessage.set(null);
    try {
      await this.sessionStore.verifySecondFactor(this.code().trim(), this.remember());
      this.verified.emit();
    } catch (error) {
      this.errorMessage.set(this.errorReporter.describe(error));
      this.codeInput().clear();
    } finally {
      this.submitting.set(false);
    }
  }

  protected async resend(): Promise<void> {
    this.errorMessage.set(null);
    try {
      await this.sessionApi.resendSecondFactor();
      this.resent.set(true);
    } catch (error) {
      this.errorMessage.set(this.errorReporter.describe(error));
    }
  }

  protected async cancel(): Promise<void> {
    await this.sessionApi.logout().catch(() => undefined);
    this.cancelled.emit();
  }
}
