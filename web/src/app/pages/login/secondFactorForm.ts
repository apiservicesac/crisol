import { ChangeDetectionStrategy, Component, inject, input, linkedSignal, output, signal } from '@angular/core';
import { FieldLabel } from '../../design/fieldLabel/fieldLabel';
import { TranslocoPipe } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { SessionApi } from '../../core/api/sessionApi';
import type { SecondFactorKind } from '../../core/api/types/secondFactorChallenge';
import { SessionStore } from '../../core/session/sessionStore';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { Input } from '../../design/input/input';

/**
 * The login's second step (Odoo's `auth_totp_form`): the six-digit code of the authenticator app, or of the email
 * `totp_mail` sent (which can be sent again), and "Don't ask again on this device". Cancel logs the pending session
 * out.
 */
@Component({
  selector: 'crisol-second-factor-form',
  imports: [FieldLabel, Button, Icon, Input, TranslocoPipe],
  templateUrl: './secondFactorForm.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SecondFactorForm {
  private readonly sessionStore = inject(SessionStore);
  private readonly sessionApi = inject(SessionApi);
  private readonly errorReporter = inject(ErrorReporter);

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

  protected codeTyped(event: Event): void {
    this.code.set(event.target instanceof HTMLInputElement ? event.target.value : '');
  }

  protected rememberToggled(event: Event): void {
    this.remember.set(event.target instanceof HTMLInputElement && event.target.checked);
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    this.submitting.set(true);
    this.errorMessage.set(null);
    try {
      await this.sessionStore.verifySecondFactor(this.code().trim(), this.remember());
      this.verified.emit();
    } catch (error) {
      this.errorMessage.set(this.errorReporter.describe(error));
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
